//! Chunk ownership is indexed per workspace. The same SQL is exercised against
//! real SQLite and emitted into the Android schema upgrade.
// Keep payloads inline in a rowid table. On 4 KiB pages the key and
// 2 KiB blob would overflow an index leaf in a WITHOUT ROWID table.
// CREATE IF NOT EXISTS leaves an installed table (and its data) untouched.
const PAYLOAD: &str = "CREATE TABLE IF NOT EXISTS history_chunk_payload (workspace_key TEXT NOT NULL, digest BLOB NOT NULL CHECK(length(digest)=32), payload BLOB NOT NULL CHECK(length(payload) BETWEEN 1 AND 2048), PRIMARY KEY(workspace_key,digest))";
const MANIFEST: &str = "CREATE TABLE IF NOT EXISTS history_chunk_manifest (workspace_key TEXT NOT NULL, history_id INTEGER NOT NULL, raw_bytes INTEGER NOT NULL CHECK(raw_bytes BETWEEN 1 AND 134217728), raw_digest BLOB NOT NULL CHECK(length(raw_digest)=32), ordered_ids BLOB NOT NULL CHECK(length(ordered_ids)>0 AND length(ordered_ids)%32=0), PRIMARY KEY(workspace_key,history_id)) WITHOUT ROWID";
const REFERENCE: &str = "CREATE TABLE IF NOT EXISTS history_chunk_reference (workspace_key TEXT NOT NULL, history_id INTEGER NOT NULL, digest BLOB NOT NULL CHECK(length(digest)=32), PRIMARY KEY(workspace_key,digest,history_id)) WITHOUT ROWID";
// The previous WITHOUT ROWID secondary index repeated every digest and
// primary key. New stores use one tree; both point lookups and manifest-based
// release bind its leading key columns. Existing tables/triggers are untouched.
const REMOVE_REFERENCES: &str = "CREATE TRIGGER IF NOT EXISTS history_manifest_release AFTER DELETE ON history_chunk_manifest BEGIN
    DELETE FROM history_chunk_reference
    WHERE workspace_key=OLD.workspace_key AND history_id=OLD.history_id AND digest IN (
        WITH RECURSIVE offsets(p) AS (VALUES(1) UNION ALL
            SELECT p+32 FROM offsets WHERE p+32<=length(OLD.ordered_ids))
        SELECT substr(OLD.ordered_ids,p,32) FROM offsets
    ); END";
const REMOVE_UNUSED: &str = "CREATE TRIGGER IF NOT EXISTS history_chunk_release AFTER DELETE ON history_chunk_reference BEGIN
    DELETE FROM history_chunk_payload WHERE workspace_key=OLD.workspace_key AND digest=OLD.digest
    AND NOT EXISTS (SELECT 1 FROM history_chunk_reference WHERE workspace_key=OLD.workspace_key AND digest=OLD.digest); END";
const REMOVE_DELETED: &str = "CREATE TRIGGER IF NOT EXISTS history_chunk_deleted AFTER DELETE ON snapshot_history BEGIN
    DELETE FROM history_chunk_manifest WHERE workspace_key=OLD.workspace_key AND history_id=OLD.id; END";
const REMOVE_REWRITTEN: &str = "CREATE TRIGGER IF NOT EXISTS history_chunk_rewritten AFTER UPDATE OF app_data_json,id,workspace_key ON snapshot_history
    WHEN EXISTS (SELECT 1 FROM history_chunk_manifest WHERE workspace_key=OLD.workspace_key AND history_id=OLD.id)
    AND (NEW.app_data_json IS NOT '!gridtimer-history-chunks-v1' OR NEW.id IS NOT OLD.id OR NEW.workspace_key IS NOT OLD.workspace_key) BEGIN
    DELETE FROM history_chunk_manifest WHERE workspace_key=OLD.workspace_key AND history_id=OLD.id; END";

fn index_manifest(owner: &str, id: &str, ids: &str) -> String {
    format!("INSERT OR IGNORE INTO history_chunk_reference(workspace_key,history_id,digest)
    SELECT {owner},{id},substr({ids},p,32) FROM (
        WITH RECURSIVE offsets(p) AS (VALUES(1) UNION ALL
            SELECT p+32 FROM offsets WHERE p+32<=length({ids})) SELECT p FROM offsets)")
}

#[cfg(test)]
pub(super) fn legacy_payload_schema() -> String {
    format!("{PAYLOAD} WITHOUT ROWID")
}

fn schema() -> Vec<String> {
    let mut statements: Vec<_> = [PAYLOAD, MANIFEST, REFERENCE, REMOVE_UNUSED,
        REMOVE_REFERENCES, REMOVE_DELETED, REMOVE_REWRITTEN].iter().map(|s| s.to_string()).collect();
    let insert = index_manifest("NEW.workspace_key", "NEW.history_id", "NEW.ordered_ids");
    statements.push(format!("CREATE TRIGGER IF NOT EXISTS history_manifest_index AFTER INSERT ON history_chunk_manifest BEGIN {insert}; END"));
    statements
}

pub fn android_installer() -> String {
    let mut kotlin = String::from(r#"    fun installHistoryChunkSchema(database: SQLiteDatabase) {
        check(database.inTransaction())
        val indexed = database.rawQuery(
            "SELECT 1 FROM sqlite_master WHERE type='table' AND name='history_chunk_reference'", null
        ).use { it.moveToFirst() }
"#);
    for ddl in schema() {
        kotlin.push_str(&format!("        database.execSQL(\"\"\"{ddl}\"\"\")\n"));
    }
    // Old staging builds could leave complete manifests without this index.
    // Iterate only their metadata, independently of the size of snapshot_history.
    let backfill = index_manifest("?1", "?2", "?3");
    kotlin.push_str(&format!(r#"        if (!indexed) database.rawQuery(
            "SELECT workspace_key,history_id,ordered_ids FROM history_chunk_manifest", null
        ).use {{ cursor ->
            while (cursor.moveToNext()) database.execSQL("""{backfill}""",
                arrayOf<Any>(cursor.getString(0), cursor.getLong(1), cursor.getBlob(2)))
        }}
    }}
"#));
    kotlin
}

#[cfg(test)]
#[allow(dead_code)]
#[path = "../../tools/android_history_fixture/src/device_sql.rs"]
mod fixture_sql;

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::{params, Connection};

    #[test]
    fn device_fixture_recreates_v5_only_when_all_chunk_storage_is_empty() {
        use super::fixture_sql;
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY, workspace_key TEXT, app_data_json TEXT, storage_encoding INTEGER); PRAGMA user_version=11").unwrap();
        for ddl in schema() { db.execute_batch(&ddl).unwrap(); }
        db.execute("INSERT INTO history_chunk_payload VALUES('guest',zeroblob(32),X'11')", []).unwrap();
        assert!(db.execute_batch(fixture_sql::EMPTY_CHUNK_FIXTURE_TO_V5).is_err());
        db.execute_batch("ROLLBACK").unwrap();
        assert_eq!(db.query_row("SELECT count(*) FROM history_chunk_payload", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
        db.execute("DELETE FROM history_chunk_payload", []).unwrap();
        db.execute_batch(fixture_sql::EMPTY_CHUNK_FIXTURE_TO_V5).unwrap();
        assert_eq!(db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0)).unwrap(), 5);
        assert_eq!(db.query_row("SELECT count(*) FROM sqlite_master WHERE name LIKE 'history_chunk_%' OR name LIKE 'history_manifest_%'", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
    }

    #[test]
    fn fresh_payload_layout_reduces_mixed_pages_and_bounds_small_only_overhead() {
        fn pages(layout: &str, mixed: bool) -> i64 {
            let mut db = Connection::open_in_memory().unwrap();
            db.execute_batch("PRAGMA page_size=4096").unwrap();
            db.execute_batch(layout).unwrap();
            let tx = db.transaction().unwrap();
            {
                let mut insert = tx.prepare("INSERT INTO history_chunk_payload VALUES('guest',?1,?2)").unwrap();
                for i in 0u64..1200 {
                    // Multiply by an odd number to give every row a unique
                    // key and avoid a perfectly sequential B-tree workload.
                    let mut digest = [0u8; 32];
                    digest[..8].copy_from_slice(&i.wrapping_mul(0x9e3779b97f4a7c15).to_be_bytes());
                    let size = if mixed && i % 12 == 0 { 2048 } else { 256 };
                    insert.execute(params![digest, vec![42u8; size]]).unwrap();
                }
            }
            tx.commit().unwrap();
            assert_eq!(db.query_row("SELECT count(*) FROM history_chunk_payload", [], |r| r.get::<_, i64>(0)).unwrap(), 1200);
            db.query_row("PRAGMA page_count", [], |r| r.get(0)).unwrap()
        }
        let old = legacy_payload_schema();
        let mixed_before = pages(&old, true);
        let mixed_after = pages(PAYLOAD, true);
        let small_before = pages(&old, false);
        let small_after = pages(PAYLOAD, false);
        println!("payload pages mixed {mixed_before}->{mixed_after}; small only {small_before}->{small_after}");
        assert!(mixed_after < mixed_before);
        assert!(small_after <= small_before + (small_before / 10).max(4));
    }

    #[test]
    fn replacement_pruning_and_rollback_release_only_unshared_workspace_chunks() {
        for (layout, legacy) in [(PAYLOAD.to_owned(), false), (legacy_payload_schema(), true)] {
            prune_and_rollback(&layout, legacy);
        }
    }

    fn prune_and_rollback(payload_schema: &str, legacy: bool) {
        let mut db = Connection::open_in_memory().unwrap();
        db.execute_batch("PRAGMA recursive_triggers=OFF; CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY, workspace_key TEXT, app_data_json TEXT)").unwrap();
        // Include data created by the old staging implementation.
        for ddl in [payload_schema, MANIFEST] { db.execute_batch(ddl).unwrap(); }
        let digest = [18u8; 32];
        let repeated = [digest, digest].concat();
        db.execute("INSERT INTO history_chunk_manifest VALUES('a',1,2,?1,?2)", params![digest, repeated]).unwrap();
        for ddl in schema() { db.execute_batch(&ddl).unwrap(); }
        let actual_layout: String = db.query_row(
            "SELECT sql FROM sqlite_master WHERE name='history_chunk_payload'", [], |r| r.get(0),
        ).unwrap();
        assert_eq!(actual_layout.ends_with("WITHOUT ROWID"), legacy);
        db.execute(&index_manifest("?1","?2","?3"), params!["a",1,repeated]).unwrap();
        for (id, owner) in [(1, "a"), (2, "a"), (3, "b")] {
            db.execute("INSERT INTO snapshot_history VALUES(?1,?2,'!gridtimer-history-chunks-v1')", params![id,owner]).unwrap();
            db.execute("INSERT OR IGNORE INTO history_chunk_payload VALUES(?1,?2,X'11')", params![owner,digest]).unwrap();
            if id != 1 {
                db.execute("INSERT INTO history_chunk_manifest VALUES(?1,?2,2,?3,?4)", params![owner,id,digest,repeated]).unwrap();
            }
        }
        let count = |db: &Connection, table: &str| db.query_row(
            &format!("SELECT count(*) FROM {table}"), [], |r| r.get::<_, i64>(0)).unwrap();
        assert_eq!(count(&db, "history_chunk_reference"), 3);
        // A direct copy keeps either layout and remains readable after
        // running the older DDL as well. Existing dedup scope is unchanged.
        let mut copy = Connection::open_in_memory().unwrap();
        rusqlite::backup::Backup::new(&db, &mut copy).unwrap().step(-1).unwrap();
        copy.execute_batch(&legacy_payload_schema()).unwrap();
        assert_eq!(count(&copy, "history_chunk_payload"), 2);
        assert_eq!(copy.query_row(
            "SELECT payload FROM history_chunk_payload WHERE workspace_key='b' AND digest=?",
            [digest], |r| r.get::<_, Vec<u8>>(0),
        ).unwrap(), vec![0x11]);
        let tx = db.transaction().unwrap();
        tx.execute("DELETE FROM snapshot_history WHERE workspace_key='a'", []).unwrap();
        assert_eq!(count(&tx,"history_chunk_payload"), 1);
        tx.rollback().unwrap();
        assert_eq!(count(&db,"history_chunk_payload"), 2);
        db.execute("UPDATE snapshot_history SET app_data_json='redacted' WHERE id=1", []).unwrap();
        assert_eq!(count(&db,"history_chunk_reference"), 2);
        assert_eq!(count(&db,"history_chunk_payload"), 2);
        db.execute("DELETE FROM snapshot_history WHERE id=2", []).unwrap();
        assert_eq!(count(&db,"history_chunk_manifest"), 1);
        let owner: String = db.query_row("SELECT workspace_key FROM history_chunk_payload", [], |r| r.get(0)).unwrap();
        assert_eq!(owner,"b");
    }
}
