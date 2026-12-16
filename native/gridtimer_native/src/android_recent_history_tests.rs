use super::*;
use crate::{android_history_sqlite::read_history, android_snapshot_codec, app_data::*};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::{fs, path::Path};

#[path = "sourcegen/android_history_chunk_schema.rs"]
#[allow(dead_code)]
mod ddl;

const MARKER: &str = "!gridtimer-history-chunks-v1";
const BEGIN: i64 = 1_797_422_712_123;
const SCHEMA: &str = "
    CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY AUTOINCREMENT,
        workspace_key TEXT NOT NULL, schema_version INTEGER NOT NULL,
        revision INTEGER NOT NULL, item_count INTEGER NOT NULL,
        app_data_json TEXT NOT NULL, sha256 TEXT NOT NULL,
        envelope_sha256 TEXT NOT NULL, created_at_epoch_millis INTEGER NOT NULL,
        storage_encoding INTEGER NOT NULL DEFAULT 0);
    CREATE INDEX history_encoding_queue ON snapshot_history(workspace_key,storage_encoding,id);
    CREATE INDEX snapshot_history_workspace_time ON snapshot_history(workspace_key,created_at_epoch_millis DESC,id DESC);
    CREATE INDEX snapshot_history_header_guard ON snapshot_history(workspace_key,
        (CASE WHEN sha256 IS NULL OR sha256 = '' THEN 1 ELSE 0 END +
        CASE WHEN envelope_sha256 IS NULL OR (envelope_sha256 = '' AND storage_encoding != 1) THEN 2 ELSE 0 END), schema_version);
    CREATE INDEX snapshot_history_schema_v9 ON snapshot_history(workspace_key,schema_version)
        WHERE schema_version IS NULL OR schema_version > 15;";

fn database(path: &Path, existing: bool) -> Connection {
    let db = Connection::open(path).unwrap();
    db.execute_batch("PRAGMA page_size=4096; PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;")
        .unwrap();
    db.execute_batch(SCHEMA).unwrap();
    // Exercise the actual Android installer (up to its optional legacy backfill).
    if existing {
        db.execute_batch(&ddl::legacy_payload_schema()).unwrap();
        // Precisely the original v11 reference order, secondary index and
        // release trigger. New generation must leave them in place.
        db.execute_batch("CREATE TABLE history_chunk_reference (
            workspace_key TEXT NOT NULL, history_id INTEGER NOT NULL,
            digest BLOB NOT NULL CHECK(length(digest)=32),
            PRIMARY KEY(workspace_key,history_id,digest)) WITHOUT ROWID;
            CREATE INDEX history_chunk_reference_digest ON history_chunk_reference(workspace_key,digest);").unwrap();
    }
    let generated = ddl::android_installer();
    for stmt in generated
        .split("if (!indexed)")
        .next()
        .unwrap()
        .split("database.execSQL(\"\"\"")
        .skip(1)
    {
        if existing && stmt.starts_with("CREATE TRIGGER IF NOT EXISTS history_manifest_release") {
            db.execute_batch("CREATE TRIGGER history_manifest_release AFTER DELETE ON history_chunk_manifest BEGIN
                DELETE FROM history_chunk_reference WHERE workspace_key=OLD.workspace_key AND history_id=OLD.history_id; END;").unwrap();
        }
        db.execute_batch(stmt.split_once("\"\"\")").unwrap().0)
            .unwrap();
    }
    db
}

fn proof(id: i64, owner: &str, raw: &[u8]) -> (String, String, String) {
    let t = BEGIN + id;
    let prefix = format!(
        "gridtimer-snapshot-envelope-v1\0snapshot_history\0{id}\0{owner}\x0015\0{id}\x002\0{t}\0"
    );
    let hex = |x: ChunkId| x.iter().map(|v| format!("{v:02x}")).collect::<String>();
    let digest = hex(sha256(raw));
    let envelope = hex(sha256(&[prefix.as_bytes(), raw].concat()));
    (prefix, digest, envelope)
}

#[test]
fn rejection_retry_isolation_and_utf8_do_not_weaken_exact_recovery() {
    let mut state = Recent::default();
    for i in 1..12 {
        let raw = format!(
            r#"{{"schemaVersion":15,"text":"{}{}","updatedAtEpochMillis":{i}}}"#,
            i,
            "知识😃".repeat(650)
        );
        let (prefix, expected, envelope) = proof(i, "g", raw.as_bytes());
        assert!(state
            .plan(raw.as_bytes(), &prefix, sha256(raw.as_bytes()))
            .is_none());
        assert!(recent_plan(raw.as_bytes(), &prefix, &expected, &"0".repeat(64), 15).is_none());
        assert!(recent_plan(raw.as_bytes(), &prefix, &expected, &envelope, 14).is_none());
    }
    let raw = format!(
        r#"{{"schemaVersion":15,"text":"{}","updatedAtEpochMillis":1234567890000}}"#,
        "知识😃".repeat(650)
    );
    let mut plan = |id, owner| {
        state.plan(
            raw.as_bytes(),
            &proof(id, owner, raw.as_bytes()).0,
            sha256(raw.as_bytes()),
        )
    };
    for _ in 0..10 {
        assert!(plan(13, "a").is_none())
    }
    assert!(plan(14, "a").is_none());
    assert!(plan(15, "b").is_none());
    assert!(plan(16, "b").is_none());
    let p = plan(17, "b").unwrap();
    let mut offset = 0;
    for rec in p[40..].chunks_exact(34) {
        let len = u16::from_le_bytes(rec[..2].try_into().unwrap()) as usize;
        assert_eq!(&rec[2..], &sha256(&raw.as_bytes()[offset..offset + len]));
        offset += len;
    }
    assert_eq!(offset, raw.len());
}

#[test]
fn revision_rollover_is_bounded_and_never_supplies_recovery_bytes() {
    let mut state = Recent::default();
    let mut observe = |id, revision, tail| {
        let stamp = BEGIN + revision;
        let live = BEGIN + id;
        let raw = format!(
            r#"{{"schemaVersion":15,"text":"{}","revisions":[{{"id":"revision-{stamp}","capturedAtEpochMillis":{stamp},"updatedAtEpochMillis":{stamp}}}],"versions":[{{"text":"{}","updatedAtEpochMillis":{live}}}],"updatedAtEpochMillis":{live},"tail":{tail}}}"#,
            "甲".repeat(1430),
            "乙".repeat(250)
        );
        let raw = raw.as_bytes();
        let (prefix, expected, envelope) = proof(id, "guest", raw);
        let Some(plan) = state.plan(raw, &prefix, sha256(raw)) else {
            return false;
        };
        let mut payloads = std::collections::HashMap::new();
        let mut ids = Vec::new();
        let mut offset = 0;
        for part in plan[40..].chunks_exact(34) {
            let size = u16::from_le_bytes(part[..2].try_into().unwrap()) as usize;
            let digest: ChunkId = part[2..].try_into().unwrap();
            ids.extend_from_slice(&digest);
            payloads.insert(digest, raw[offset..offset + size].to_vec());
            offset += size;
        }
        assert_eq!(offset, raw.len());
        let manifest =
            crate::android_history_chunks::manifest_from_storage(raw.len(), &plan[4..36], &ids)
                .unwrap();
        let read = |store: &std::collections::HashMap<ChunkId, Vec<u8>>| {
            crate::android_history_chunks::restore_authenticated_history(
                &manifest,
                &prefix,
                &expected,
                &envelope,
                15,
                |_, digest| Ok(store.get(digest).cloned()),
            )
        };
        assert_eq!(read(&payloads).unwrap(), raw);
        // The revision bytes remain independently authenticated even if the
        // planner has seen the same body many times.
        let block = payloads
            .values_mut()
            .find(|bytes| bytes.windows(9).any(|v| v == b"revision-"))
            .unwrap();
        block[0] ^= 1;
        assert!(read(&payloads).is_err());
        true
    };
    assert!(!observe(1, 1, 0));
    assert!(!observe(2, 1, 0));
    assert!(observe(3, 3, 0)); // Same clock on revision and live version.
    assert!(observe(4, 3, 0));
    assert!(observe(5, 3, 0));
    assert!(!observe(6, 3, 1)); // Different bytes outside the allowed span.
    for id in 7..24 {
        assert!(!observe(id, id, 0));
    }
}

// The real editor serializes with explicitNulls=false. Use the native
// mutation path, including version and periodic revision capture, and omit
// null fields without sorting its JSON keys.
fn android_json(raw: &str) -> String {
    let mut out = raw.to_owned();
    for name in [
        "categoryId",
        "runningSinceEpochMillis",
        "attachmentId",
        "callOccurredAtEpochMillis",
        "callDurationMillis",
        "deletedAtEpochMillis",
        "folderId",
        "parentId",
        "database",
        "encryption",
        "selectedFolderId",
    ] {
        out = out.replace(&format!(",\"{name}\":null"), "");
    }
    out
}

fn rotate(db: &mut Connection, id: i64, raw: &[u8], compact: bool, state: &mut Recent) -> bool {
    let (prefix, digest, envelope) = proof(id, "guest", raw);
    let packed =
        android_snapshot_codec::seal(raw, &prefix, &digest, &envelope, 15, &[7; 32]).unwrap();
    let plan = if compact && packed.len() >= 2048 {
        {
            let (checked, d) = crate::android_snapshot_verifier::check_snapshot(
                raw, &prefix, &digest, &envelope, 15,
            )
            .unwrap()
            .into_parts();
            state.plan(checked, &prefix, d)
        }
    } else {
        None
    };
    let tx = db.transaction().unwrap();
    tx.execute(
        "INSERT INTO snapshot_history VALUES(?1,'guest',15,?1,2,'',?2,'',?3,0)",
        params![id, digest, BEGIN + id],
    )
    .unwrap();
    tx.execute(
        "UPDATE snapshot_history SET envelope_sha256=? WHERE id=?",
        params![envelope, id],
    )
    .unwrap();
    if let Some(ref plan) = plan {
        assert_eq!(&plan[4..36], &sha256(raw));
        let mut offset = 0;
        let mut ids = Vec::new();
        for rec in plan[40..].chunks_exact(34) {
            let len = u16::from_le_bytes(rec[..2].try_into().unwrap()) as usize;
            let part = &raw[offset..offset + len];
            assert_eq!(&rec[2..], &sha256(part));
            tx.execute(
                "INSERT OR IGNORE INTO history_chunk_payload VALUES('guest',?1,?2)",
                params![&rec[2..], part],
            )
            .unwrap();
            let found:Vec<u8>=tx.query_row("SELECT payload FROM history_chunk_payload WHERE workspace_key='guest' AND digest=?", [&rec[2..]],|r|r.get(0)).unwrap();
            assert_eq!(found, part);
            ids.extend_from_slice(&rec[2..]);
            offset += len;
        }
        assert_eq!(offset, raw.len());
        tx.execute(
            "INSERT INTO history_chunk_manifest VALUES('guest',?1,?2,?3,?4)",
            params![id, raw.len() as i64, &plan[4..36], ids],
        )
        .unwrap();
        assert_eq!(tx.execute("UPDATE snapshot_history SET app_data_json=?,storage_encoding=2 WHERE id=? AND app_data_json=''",params![MARKER,id]).unwrap(),1);
        assert_eq!(read_history(&tx, "guest", id, 15).unwrap(), raw);
    } else {
        tx.execute(
            "UPDATE snapshot_history SET app_data_json=?,storage_encoding=1 WHERE id=?",
            params![packed, id],
        )
        .unwrap();
    }
    tx.commit().unwrap();
    plan.is_some()
}

#[test]
fn repeated_editor_saves_reopen_with_every_version_and_under_half_the_disk() {
    repeated_editor_saves(false);
}

#[test]
fn android_paced_revision_rollovers_preserve_every_save_with_sidecar_headroom() {
    repeated_editor_saves(true);
}

fn repeated_editor_saves(android_paced: bool) {
    let root = std::env::temp_dir().join(format!(
        "small-rotation-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let old = root.join("old.db");
    let new = root.join("new.db");
    let upgraded = root.join("upgraded.db");
    let mut before = database(&old, true);
    let mut after = database(&new, false);
    let mut legacy = database(&upgraded, true);
    let page_bytes = |db: &Connection| {
        db.query_row(
            "SELECT page_count*page_size FROM pragma_page_count,pragma_page_size",
            [],
            |r| r.get::<_, i64>(0),
        )
        .unwrap()
    };
    println!(
        "initial_old_bytes={} initial_new_bytes={} initial_upgraded_bytes={}",
        page_bytes(&before),
        page_bytes(&after),
        page_bytes(&legacy)
    );
    let mut latencies: [Vec<u128>; 3] = Default::default();
    let folder = "40d72a42-8fe7-48e0-82f8-ba838754c066";
    let page = "a48fda70-8050-4795-b9cf-268df7dbecc0";
    let parent = knowledge_container_action_app_data_json(
        &default_app_data_json(BEGIN),
        "create_folder",
        folder,
        "",
        "7391804025006001",
        BEGIN + 200,
    )
    .unwrap();
    let mut prev = knowledge_container_action_app_data_json(
        &parent,
        "create_page",
        page,
        folder,
        "7391804025006002",
        BEGIN + 300,
    )
    .unwrap();
    let mut note = serde_json::from_str::<Value>(&prev).unwrap()["notes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["id"] == page)
        .unwrap()
        .clone();
    note["document"]["blocks"] = json!([{"id":"ff1eef8d-c26c-4024-938f-c580a38155f6","type":"TEXT","text":"7391804025006010"}]);
    let mut chunks = 0;
    let mut stores: [Recent; 3] = Default::default();
    let mut now = BEGIN;
    for i in 1i64..=3000 {
        // A 45-second capture lands after 22 or 21 alternating edits at
        // Android speeds. Exercise both parities and preserve the 961 ms run.
        now += match (android_paced, (i / 300) % 2) {
            (false, _) => 961,
            (true, 0) => 2117,
            (true, _) => 2160,
        };
        note["document"]["blocks"][0]["text"] = json!(format!("739180402500601{}", i % 2));
        let next = upsert_note_app_data_json(&prev, &note.to_string(), now).unwrap();
        let raw = android_json(&prev);
        for (n, db) in [&mut before, &mut after, &mut legacy]
            .into_iter()
            .enumerate()
        {
            let stamp = std::time::Instant::now();
            let compact = rotate(db, i, raw.as_bytes(), n != 0, &mut stores[n]);
            latencies[n].push(stamp.elapsed().as_micros());
            if n == 1 {
                chunks += usize::from(compact);
            }
        }
        prev = next;
    }
    drop(before);
    drop(after);
    drop(legacy);
    for (n, d) in latencies.iter_mut().enumerate() {
        d.sort_unstable();
        println!(
            "host_rotation_debug_us mode={n} p50={} p95={} p99={}",
            d[1499], d[2849], d[2969]
        );
    }
    let size = |path: &Path| fs::metadata(path).unwrap().len();
    println!(
        "history_rows=3000 chunked={chunks} old_bytes={} new_bytes={} final_raw_bytes={}",
        size(&old),
        size(&new),
        android_json(&prev).len()
    );
    let before = Connection::open(&old).unwrap();
    println!("upgraded_bytes={}", size(&upgraded));
    for (path, has_legacy_index) in [(&new, 0), (&upgraded, 1)] {
        let after = Connection::open(path).unwrap();
        assert_eq!(after.query_row("SELECT count(*) FROM sqlite_master WHERE name='history_chunk_reference_digest'",[],|r|r.get::<_,i64>(0)).unwrap(),has_legacy_index);
        let payload_layout: String = after.query_row(
            "SELECT sql FROM sqlite_master WHERE name='history_chunk_payload'",
            [],
            |r| r.get(0),
        ).unwrap();
        assert_eq!(payload_layout.ends_with("WITHOUT ROWID"), has_legacy_index == 1);
        for id in 1..=3000 {
            assert_eq!(
                read_history(&after, "guest", id, 15).unwrap(),
                read_history(&before, "guest", id, 15).unwrap()
            );
        }
        assert_eq!(
            after
                .query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))
                .unwrap(),
            "ok"
        );
        after
            .execute_batch("BEGIN;DELETE FROM snapshot_history;")
            .unwrap();
        for table in [
            "history_chunk_payload",
            "history_chunk_reference",
            "history_chunk_manifest",
        ] {
            assert_eq!(
                after
                    .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r
                        .get::<_, i64>(0))
                    .unwrap(),
                0
            );
        }
        after.execute_batch("ROLLBACK").unwrap();
        assert_eq!(
            read_history(&after, "guest", 3000, 15).unwrap(),
            read_history(&before, "guest", 3000, 15).unwrap()
        );
        drop(after);
    }
    drop(before);
    assert!(chunks > 2000);
    assert!(size(&new) * 2 < size(&old));
    if android_paced {
        // Host main-file budgets only. Keep room for the real Android
        // database, WAL and SHM, which have their own unchanged device gate.
        // A pre-existing v11 store retains its duplicate digest index.
        assert!(chunks >= 2900, "only {chunks} recurring rows");
        assert!(size(&new) <= 1350 * 4096, "new main file: {}", size(&new));
        // The legacy layout is intentionally unchanged. Pin its own
        // measured .113 result (1,551 pages for this deterministic fixture)
        // rather than letting the improved fresh layout lower its ceiling.
        // Android's independent absolute threshold remains unchanged.
        assert!(
            size(&upgraded) <= 1551 * 4096,
            "legacy main file grew relative to .113: {}",
            size(&upgraded)
        );
    }
    fs::remove_dir_all(root).unwrap();
}

// Force a real SQLITE_FULL *after* staged payloads are accepted and inject
// failures on either side of manifest publication. A failed writer may only
// report failure. Successful retry is a distinct, explicitly new transaction.
#[test]
fn full_disk_and_partial_publication_preserve_current_until_retry_commits() {
    let root = std::env::temp_dir().join(format!(
        "history-fault-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let text = (0..3000).map(|n| format!("{n:04}")).collect::<String>();
    let old = format!(r#"{{"schemaVersion":15,"text":"{text}","updatedAtEpochMillis":{BEGIN}}}"#);
    let next = old.replace("00000001", "00010000");
    assert_ne!(old, next);
    let raw = old.as_bytes();
    let (prefix, digest, envelope) = proof(3, "guest", raw);
    let mut state = Recent::default();
    for i in 1..3 {
        assert!(state
            .plan(raw, &proof(i, "guest", raw).0, sha256(raw))
            .is_none());
    }
    let plan = state.plan(raw, &prefix, sha256(raw)).unwrap();
    let attempt = |db: &mut Connection, written: &mut usize| -> rusqlite::Result<()> {
        let tx = db.transaction()?;
        tx.execute(
            "INSERT INTO snapshot_history VALUES(3,'guest',15,3,2,'',?1,?2,?3,0)",
            params![digest, envelope, BEGIN + 3],
        )?;
        let mut ids = Vec::new();
        let mut offset = 0;
        for rec in plan[40..].chunks_exact(34) {
            let len = u16::from_le_bytes(rec[..2].try_into().unwrap()) as usize;
            tx.execute(
                "INSERT INTO history_chunk_payload VALUES('guest',?,?)",
                params![&rec[2..], &raw[offset..offset + len]],
            )?;
            *written += 1;
            offset += len;
            ids.extend_from_slice(&rec[2..]);
        }
        tx.execute(
            "INSERT INTO history_chunk_manifest VALUES('guest',3,?1,?2,?3)",
            params![raw.len() as i64, sha256(raw), ids],
        )?;
        let restored = crate::android_history_chunks::restore_authenticated_history(
            &crate::android_history_chunks::manifest_from_storage(raw.len(), &sha256(raw), &ids)
                .unwrap(),
            &prefix,
            &digest,
            &envelope,
            15,
            |owner, id| {
                Ok(Some(tx.query_row(
                "SELECT payload FROM history_chunk_payload WHERE workspace_key=? AND digest=?",
                params![owner,id],|r|r.get(0)).unwrap()))
            },
        )
        .unwrap();
        assert_eq!(restored, raw);
        assert_eq!(tx.execute("UPDATE snapshot_history SET app_data_json=?,storage_encoding=2 WHERE id=3 AND app_data_json=''",[MARKER])?,1);
        assert_eq!(
            tx.execute(
                "UPDATE current_snapshot SET app_data_json=? WHERE workspace_key='guest'",
                [&next]
            )?,
            1
        );
        tx.commit()
    };
    let current = |db: &Connection| {
        db.query_row(
            "SELECT app_data_json FROM current_snapshot WHERE workspace_key='guest'",
            [],
            |row| row.get::<_, String>(0),
        )
        .unwrap()
    };
    for (tag, event) in [
        ("full", ""),
        ("manifest", "AFTER INSERT ON history_chunk_manifest"),
        (
            "marker",
            "AFTER UPDATE OF app_data_json ON snapshot_history",
        ),
    ] {
        let path = root.join(tag);
        let mut db = database(&path, false);
        db.execute_batch("CREATE TABLE current_snapshot(workspace_key TEXT PRIMARY KEY, app_data_json TEXT NOT NULL);").unwrap();
        db.execute("INSERT INTO current_snapshot VALUES('guest',?)", [&old])
            .unwrap();
        if event.is_empty() {
            let pages = db
                .query_row("PRAGMA page_count", [], |r| r.get::<_, i64>(0))
                .unwrap();
            let budget = pages + 2;
            assert_eq!(
                db.query_row(&format!("PRAGMA max_page_count={budget}"), [], |r| r
                    .get::<_, i64>(0))
                    .unwrap(),
                budget
            );
        } else {
            db.execute_batch(&format!("CREATE TRIGGER fail_publication {event} BEGIN SELECT RAISE(ABORT,'interrupted'); END;")).unwrap();
        }
        let mut written = 0;
        let failure = attempt(&mut db, &mut written).unwrap_err();
        assert!(written > 0);
        let expected = if event.is_empty() {
            rusqlite::ErrorCode::DiskFull
        } else {
            rusqlite::ErrorCode::ConstraintViolation
        };
        assert_eq!(failure.sqlite_error_code(), Some(expected));
        println!("phase={tag} error={expected:?} chunks_before_failure={written}");
        drop(db);
        let mut db = Connection::open(&path).unwrap();
        assert_eq!(current(&db), old);
        for table in [
            "snapshot_history",
            "history_chunk_manifest",
            "history_chunk_reference",
            "history_chunk_payload",
        ] {
            assert_eq!(
                db.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r
                    .get::<_, i64>(0))
                    .unwrap(),
                0
            );
        }
        db.execute_batch("DROP TRIGGER IF EXISTS fail_publication; PRAGMA max_page_count=10000;")
            .unwrap();
        attempt(&mut db, &mut written).unwrap();
        drop(db);
        let db = Connection::open(&path).unwrap();
        assert_eq!(current(&db), next);
        assert_eq!(read_history(&db, "guest", 3, 15).unwrap(), raw);
        assert_eq!(
            db.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))
                .unwrap(),
            "ok"
        );
    }
    fs::remove_dir_all(root).unwrap();
}
