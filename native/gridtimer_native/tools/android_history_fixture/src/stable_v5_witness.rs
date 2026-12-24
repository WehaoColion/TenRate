//! Test-only: compare two frozen copies of a dedicated guest AVD after official stable upgrade.
//! No seeding, DB writes, process control, or migration. Source must be the pinned v3.0.2.14 APK's unmodified v7 store.
use super::{
    android_snapshot_codec, envelope, header, hex, media_root, readonly, recovered, Connection,
    HashMap, Path, Result, Value, APP_DATA_SCHEMA_VERSION, OWNER, SELECT_ROWS,
};
use rusqlite::{params, OptionalExtension};
use std::{collections::BTreeSet, fs, path::Component};
fn current(db: &Connection) -> Result<(Vec<u8>, String)> {
    if db.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))? != "ok"
        || db.query_row("SELECT count(*) FROM snapshot_quarantine", [], |r| {
            r.get::<_, i64>(0)
        })? != 0
        || db.query_row("SELECT count(*) FROM current_snapshot", [], |r| {
            r.get::<_, i64>(0)
        })? != 1
    {
        return Err("Fixture health/cardinality mismatch".into());
    }
    let (body,schema,rev,items,time,digest,proof): (Vec<u8>,i32,i64,i64,i64,String,String) =
        db.query_row("SELECT CAST(app_data_json AS BLOB),schema_version,revision,item_count,updated_at_epoch_millis,sha256,envelope_sha256 FROM current_snapshot WHERE workspace_key='guest'", [],
        |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?)))?;
    let prefix=format!("gridtimer-snapshot-envelope-v1\0current_snapshot\0{OWNER}\0{OWNER}\0{schema}\0{rev}\0{items}\0{time}\0");
    if digest != hex(&body) || proof != envelope(&prefix, &body) {
        return Err("Invalid current bytes or envelope".into());
    }
    Ok((body, proof))
}

fn rows_bytes(
    db: &Connection,
    r: &rusqlite::Row<'_>,
    cache: &mut HashMap<Vec<u8>, Vec<u8>>,
) -> Result<Vec<u8>> {
    let id: i64 = r.get(0)?;
    let enc: i32 = r.get(8)?;
    if r.get_ref(1)?.as_str()? != OWNER || id <= 0 {
        return Err("Dedicated guest fixture required".into());
    }
    let prefix = header(id, OWNER, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?);
    let raw = recovered(db, r, cache)?;
    let digest = hex(&raw);
    let proof = envelope(&prefix, &raw);
    if r.get_ref(6)?.as_str()? != digest
        || r.get_ref(7)?.as_str()? != proof
        || (enc == 1
            && !android_snapshot_codec::verify(
                r.get_ref(9)?.as_blob()?,
                &prefix,
                &digest,
                &proof,
                APP_DATA_SCHEMA_VERSION,
                &[],
            ))
    {
        return Err(format!("Row {id}: stored identity or payload mismatch").into());
    }
    if enc == 2 {
        let ids: Vec<u8> = db.query_row(
            "SELECT ordered_ids FROM history_chunk_manifest WHERE workspace_key=? AND history_id=?",
            params![OWNER, id],
            |r| r.get(0),
        )?;
        let plan: BTreeSet<Vec<u8>> = ids.chunks_exact(32).map(<[u8]>::to_vec).collect();
        let mut q = db.prepare(
            "SELECT digest FROM history_chunk_reference WHERE workspace_key=? AND history_id=?",
        )?;
        let refs: BTreeSet<Vec<u8>> = q
            .query_map(params![OWNER, id], |r| r.get::<_, Vec<u8>>(0))?
            .collect::<std::result::Result<_, _>>()?;
        if ids.len() % 32 != 0 || plan.is_empty() || plan != refs {
            return Err(format!("Row {id}: chunk ownership mismatch").into());
        }
    }
    Ok(raw)
}

fn attachment_hits(v: &Value, target: &str, out: &mut BTreeSet<(String, u64)>) -> Result<()> {
    match v {
        Value::Object(o) => {
            if let Some(Value::Array(all)) = o.get("attachments") {
                for a in all {
                    if a.get("sha256").and_then(Value::as_str) == Some(target) {
                        let name = a["fileName"].as_str().ok_or("Incomplete attachment")?;
                        let mut c = Path::new(name).components();
                        if !matches!(c.next(), Some(Component::Normal(_)))
                            || c.next().is_some()
                            || name.contains(['\\', '/'])
                            || name.starts_with('.')
                            || name.is_empty()
                        {
                            return Err("Unsafe media basename".into());
                        }
                        out.insert((
                            name.into(),
                            a["sizeBytes"].as_u64().ok_or("Missing length")?,
                        ));
                    }
                }
            }
            for x in o.values() {
                attachment_hits(x, target, out)?;
            }
        }
        Value::Array(a) => {
            for x in a {
                attachment_hits(x, target, out)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn mentions(v: &Value, token: &str) -> bool {
    match v {
        Value::String(s) => s.contains(token),
        Value::Object(o) => o
            .iter()
            .any(|(k, v)| k.contains(token) || mentions(v, token)),
        Value::Array(a) => a.iter().any(|v| mentions(v, token)),
        _ => false,
    }
}

fn file_bytes(db: &Path, name: &str, size: u64, target: &str) -> Result<Vec<u8>> {
    let base = media_root(db)?;
    let p = base.join(name);
    if p.canonicalize()? != p
        || !fs::symlink_metadata(&p)?.is_file()
        || size == 0
        || size > 32 * 1024 * 1024
        || fs::metadata(&p)?.len() != size
    {
        return Err("Missing, nonregular or unexpected witness media".into());
    }
    let b = fs::read(&p)?;
    if b.len() as u64 != size || hex(&b) != target {
        return Err("Historical attachment bytes changed".into());
    }
    Ok(b)
}

fn digest_ok(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

// For the exact, independently hash-pinned v3.0.2.14 artifact, classes2.dex
// declares AppStateDatabase.DATABASE_VERSION = 7. History codec itself arrived
// in v5; release source 1d218a49 adds these guard indexes before shipping.
// Keep the legacy workflow/receipt name for compatibility; never accept v5
// or an arbitrary user_version instead of identifying the actual old schema.
const OFFICIAL_VERSION: i64 = 7;
const OLD_INDEXES: [(&str, &str); 4] = [
    ("history_encoding_queue", "(workspace_key,storage_encoding,id)"),
    ("snapshot_history_schema_guard", "(workspace_key,schema_version)"),
    ("snapshot_history_digest_guard", "(workspace_key)wheresha256isnullorsha256=''"),
    ("snapshot_history_envelope_guard", "(workspace_key)whereenvelope_sha256isnullor(envelope_sha256=''andstorage_encoding!=1)"),
];

fn official_schema(db: &Connection) -> Result<()> {
    let version: i64 = db.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    let chunks: i64 = db.query_row(
        "SELECT count(*) FROM sqlite_schema WHERE name GLOB 'history_chunk_*'",
        [], |row| row.get(0),
    )?;
    if version != OFFICIAL_VERSION || chunks != 0 {
        return Err(format!("Expected official v3.0.2.14 v7 pre-chunk store; user_version={version} chunk_objects={chunks}").into());
    }
    for (name, suffix) in OLD_INDEXES {
        let sql: Option<String> = db.query_row(
            "SELECT sql FROM sqlite_schema WHERE name=? AND type='index' AND tbl_name='snapshot_history'",
            [name], |row| row.get(0),
        ).optional()?;
        // sqlite_schema omits IF NOT EXISTS. These pinned definitions use no
        // literals with whitespace; the qualified partial predicates matter.
        let normalized: String = sql.unwrap_or_default().split_ascii_whitespace()
            .collect::<String>().to_ascii_lowercase();
        if normalized != format!("createindex{name}onsnapshot_history{suffix}") {
            return Err(format!("Official v7 history index missing or mismatched: {name}").into());
        }
    }
    Ok(())
}

pub fn compare(
    before: &Path,
    after: &Path,
    live: &str,
    historical: &str,
    stage: &str,
) -> Result<()> {
    if !digest_ok(live)
        || !digest_ok(historical)
        || live == historical
        || !matches!(stage, "before" | "installed" | "opened")
    {
        return Err("Require distinct independent SHA256s and named checkpoint".into());
    }
    let a = before.canonicalize()?;
    let b = after.canonicalize()?;
    if a == b || a.parent() == b.parent() {
        return Err("Separate frozen copies required".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let x = fs::metadata(&a)?;
        let y = fs::metadata(&b)?;
        if x.dev() == y.dev() && x.ino() == y.ino() {
            return Err("Database alias".into());
        }
    }
    let old = readonly(&a)?;
    let new = readonly(&b)?;
    let version = |c: &Connection| c.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0));
    official_schema(&old)?;
    let new_version = version(&new)?;
    if stage != "opened" {
        // Both independent copies and the just-replaced, not-yet-launched
        // install must still have the complete old fingerprint, not just v7.
        official_schema(&new)?;
    } else if new_version != 11 {
        return Err(format!("Expected candidate v11 after launch; user_version={new_version}").into());
    }
    if stage == "opened" {
        let count: i64 = new.query_row("SELECT count(*) FROM sqlite_schema WHERE type='table' AND name IN ('history_chunk_manifest','history_chunk_reference','history_chunk_payload')",[],|r|r.get(0))?;
        let pk: String = new.query_row("SELECT coalesce(group_concat(name,','),'') FROM (SELECT name FROM pragma_table_info('history_chunk_reference') WHERE pk>0 ORDER BY pk)",[],|r|r.get(0))?;
        let rowid: i64 = new.query_row("SELECT count(*) FROM sqlite_schema WHERE type='table' AND name='history_chunk_payload' AND upper(sql) NOT LIKE '%WITHOUT ROWID%'",[],|r|r.get(0))?;
        if count != 3 || pk != "workspace_key,digest,history_id" || rowid != 1 {
            return Err("Incomplete candidate schema after official stable upgrade".into());
        }
    }
    let (raw, proof) = current(&old)?;
    if current(&new)? != (raw.clone(), proof) {
        return Err("Current state/envelope changed".into());
    }
    let json: Value = serde_json::from_slice(&raw)?;
    if mentions(&json, historical) {
        return Err("Historical file still reachable from current state".into());
    }
    let mut active = BTreeSet::new();
    for note in json["notes"].as_array().ok_or("Missing current notes")? {
        // Current top-level note attachments only; a version or recycle bin ref is not an active witness.
        if !note["deleted"].as_bool().unwrap_or(false)
            && !note
                .get("deletedAtEpochMillis")
                .is_some_and(|v| !v.is_null())
        {
            if let Some(atts) = note.get("attachments") {
                attachment_hits(&serde_json::json!({"attachments":atts}), live, &mut active)?;
            }
        }
    }
    if active.is_empty() {
        return Err("Missing independent live attachment in active note".into());
    }
    let mut qa = old.prepare(SELECT_ROWS)?;
    let mut qb = new.prepare(SELECT_ROWS)?;
    let mut la = qa.query([])?;
    let mut lb = qb.query([])?;
    let mut ca = HashMap::new();
    let mut cb = HashMap::new();
    let mut past = BTreeSet::new();
    let mut count = 0u64;
    while let Some(x) = la.next()? {
        let y = lb.next()?.ok_or("Dropped history")?;
        if !matches!(x.get::<_, i32>(8)?, 0 | 1) {
            return Err("Unexpected official v7 history encoding".into());
        }
        for i in 0..8 {
            if x.get_ref(i)? != y.get_ref(i)? {
                return Err("Row identity/metadata differs".into());
            }
        }
        let left = rows_bytes(&old, x, &mut ca)?;
        if left != rows_bytes(&new, y, &mut cb)? {
            return Err("History bytes differ".into());
        }
        attachment_hits(&serde_json::from_slice(&left)?, historical, &mut past)?;
        count += 1;
    }
    if count == 0 || past.is_empty() || lb.next()?.is_some() {
        return Err("Missing exclusive history witness or unexpected extra rows".into());
    }
    for (set, digest) in [(&active, live), (&past, historical)] {
        for (name, size) in set {
            if digest == historical && mentions(&json, name) {
                return Err("Historical name still reachable".into());
            }
            if file_bytes(&a, name, *size, digest)? != file_bytes(&b, name, *size, digest)? {
                return Err("Media bytes changed".into());
            }
        }
    }
    println!("stable_v5_data_checkpoint={stage} source_schema={OFFICIAL_VERSION} successor_schema={new_version} history_rows={count} exact_current=true exact_history=true live_media_sha={live} exclusive_media_sha={historical}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    fn build(root: &Path) -> Result<(PathBuf, String, String)> {
        let p = root.join("databases/app_state.db");
        fs::create_dir_all(p.parent().unwrap())?;
        let dir = media_root(&p)?;
        fs::create_dir_all(&dir)?;
        let live = hex(b"current");
        let hist = hex(b"history");
        fs::write(dir.join("a.docx"), b"current")?;
        fs::write(dir.join("b.docx"), b"history")?;
        let doc = |name: &str, h: &str| {
            serde_json::json!({"schemaVersion":15,"notes":[{"attachments":[{"fileName":name,"sizeBytes":7,"sha256":h}]}]}).to_string()
        };
        let x = doc("a.docx", &live);
        let y = doc("b.docx", &hist);
        let db = Connection::open(&p)?;
        db.execute_batch("PRAGMA user_version=7;
        CREATE TABLE current_snapshot(workspace_key TEXT PRIMARY KEY,app_data_json TEXT,schema_version INTEGER,revision INTEGER,item_count INTEGER,updated_at_epoch_millis INTEGER,sha256 TEXT,envelope_sha256 TEXT);
        CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY,workspace_key TEXT,schema_version INTEGER,revision INTEGER,item_count INTEGER,created_at_epoch_millis INTEGER,sha256 TEXT,envelope_sha256 TEXT,storage_encoding INTEGER,app_data_json TEXT);
        CREATE TABLE snapshot_quarantine(id INTEGER);
        CREATE INDEX history_encoding_queue ON snapshot_history(workspace_key,storage_encoding,id);
        CREATE INDEX snapshot_history_schema_guard ON snapshot_history(workspace_key,schema_version);
        CREATE INDEX snapshot_history_digest_guard ON snapshot_history(workspace_key) WHERE sha256 IS NULL OR sha256 = '';
        CREATE INDEX snapshot_history_envelope_guard ON snapshot_history(workspace_key) WHERE envelope_sha256 IS NULL OR (envelope_sha256 = '' AND storage_encoding != 1);")?;
        let cp =
            "gridtimer-snapshot-envelope-v1\0current_snapshot\0guest\0guest\x0015\x002\x001\x002\0";
        let hp = header(1, OWNER, 15, 1, 1, 1);
        db.execute(
            "INSERT INTO current_snapshot VALUES('guest',?,15,2,1,2,?,?)",
            params![x, hex(&x), envelope(cp, x.as_bytes())],
        )?;
        db.execute(
            "INSERT INTO snapshot_history VALUES(1,'guest',15,1,1,1,?,?,0,?)",
            params![hex(&y), envelope(&hp, y.as_bytes()), y],
        )?;
        Ok((p, live, hist))
    }
    #[test]
    fn exact_old_v7_fingerprint_rejects_v5_decoys_and_post_install_schema_drift() -> Result<()> {
        let root = std::env::temp_dir().join(format!("tenrate-official-schema-{}-{}",
            std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos()));
        let (a, live, past) = build(&root.join("a"))?;
        let (b, _, _) = build(&root.join("b"))?;
        for phase in ["before", "installed"] { compare(&a, &b, &live, &past, phase)?; }
        for path in [&a, &b] {
            let c = Connection::open(path)?;
            for other in [0, 4, 5, 6, 8, 11] {
                c.pragma_update(None, "user_version", other)?;
                assert!(compare(&a, &b, &live, &past, "installed").is_err());
            }
            c.pragma_update(None, "user_version", OFFICIAL_VERSION)?;
            for mutation in [
                "CREATE TABLE history_chunk_ref_decoy(id INTEGER)",
                "DROP INDEX history_encoding_queue",
                "DROP INDEX snapshot_history_schema_guard; CREATE INDEX snapshot_history_schema_guard ON snapshot_history(schema_version,workspace_key)",
                "DROP INDEX snapshot_history_digest_guard; CREATE INDEX snapshot_history_digest_guard ON snapshot_history(workspace_key)",
                "DROP INDEX snapshot_history_envelope_guard; CREATE INDEX snapshot_history_envelope_guard ON snapshot_history(workspace_key) WHERE envelope_sha256 IS NULL OR envelope_sha256=''",
            ] {
                c.execute_batch("SAVEPOINT mutation")?;
                c.execute_batch(mutation)?;
                assert!(official_schema(&c).is_err(), "{mutation}");
                c.execute_batch("ROLLBACK TO mutation; RELEASE mutation")?;
            }
            official_schema(&c)?;
        }
        // Commit a damaged second copy: installed is a real checkpoint too.
        Connection::open(&b)?.execute_batch("DROP INDEX snapshot_history_schema_guard")?;
        assert!(compare(&a, &b, &live, &past, "installed").is_err());
        fs::remove_dir_all(root)?;
        Ok(())
    }
    #[test]
    fn stable_v5_rejects_incomplete_evidence() -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "tenrate-stable-v5-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
        let (a, l, h) = build(&root.join("old"))?;
        let (b, _, _) = build(&root.join("new"))?;
        compare(&a, &b, &l, &h, "before")?;
        assert!(compare(&a, &a, &l, &h, "before").is_err());
        assert!(compare(&a, &b, &l, &l, "before").is_err());
        assert!(compare(&a, &b, &h, &l, "before").is_err());
        assert!(compare(&a, &b, &l, &h, "opened").is_err());
        let db = Connection::open(&b)?;
        db.execute_batch("PRAGMA user_version=11")?;
        assert!(compare(&a, &b, &l, &h, "opened").is_err()); // version number alone is no migration
        db.execute_batch("CREATE TABLE history_chunk_manifest(workspace_key TEXT,history_id INTEGER,raw_bytes INTEGER,raw_digest BLOB,ordered_ids BLOB,PRIMARY KEY(workspace_key,history_id)) WITHOUT ROWID;
        CREATE TABLE history_chunk_payload(workspace_key TEXT,digest BLOB,payload BLOB,PRIMARY KEY(workspace_key,digest));
        CREATE TABLE history_chunk_reference(workspace_key TEXT,history_id INTEGER,digest BLOB,PRIMARY KEY(workspace_key,digest,history_id)) WITHOUT ROWID;")?;
        compare(&a, &b, &l, &h, "opened")?;
        let old = Connection::open(&a)?;
        let raw: String = old.query_row(
            "SELECT app_data_json FROM snapshot_history WHERE id=1",
            [],
            |r| r.get(0),
        )?;
        let proof = header(1, OWNER, 15, 1, 1, 1);
        let packed = android_snapshot_codec::seal(
            raw.as_bytes(),
            &proof,
            &hex(&raw),
            &envelope(&proof, raw.as_bytes()),
            15,
            &[42; 32],
        )
        .ok_or("test pack failed")?;
        old.execute(
            "UPDATE snapshot_history SET storage_encoding=1, app_data_json=? WHERE id=1",
            [packed],
        )?;
        compare(&a, &b, &l, &h, "opened")?;
        assert!(compare(&b, &a, &l, &h, "installed").is_err());
        let dir = media_root(&b)?;
        for (name, data) in [("a.docx", b"current"), ("b.docx", b"history")] {
            fs::write(dir.join(name), b"altered")?;
            assert!(compare(&a, &b, &l, &h, "opened").is_err());
            fs::write(dir.join(name), data)?;
        }
        db.execute("UPDATE snapshot_history SET app_data_json='{}'", [])?;
        assert!(compare(&a, &b, &l, &h, "opened").is_err());
        db.execute("DELETE FROM snapshot_history", [])?;
        assert!(compare(&a, &b, &l, &h, "opened").is_err());
        drop(db);
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
