//! Bounded explicit Android maintenance, with a crash-resumable per-owner cursor.
const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS history_storage_sweep (owner_hash TEXT PRIMARY KEY, through_id INTEGER NOT NULL, after_id INTEGER NOT NULL, examined INTEGER NOT NULL, rewritten INTEGER NOT NULL, baseline_bytes INTEGER NOT NULL) WITHOUT ROWID";
const LOAD: &str = "SELECT through_id,after_id,examined,rewritten,baseline_bytes FROM history_storage_sweep WHERE owner_hash=?";
const STORE: &str = "INSERT OR REPLACE INTO history_storage_sweep(owner_hash,through_id,after_id,examined,rewritten,baseline_bytes) VALUES(?,?,?,?,?,?)";
const LAST: &str = "SELECT id FROM snapshot_history INDEXED BY history_encoding_queue WHERE workspace_key=? AND storage_encoding=? ORDER BY id DESC LIMIT 1";
const NEXT: &str = "SELECT id,storage_encoding,length(sha256),length(envelope_sha256) FROM snapshot_history INDEXED BY history_encoding_queue WHERE workspace_key=?1 AND storage_encoding=0 AND id>?2 AND id<=?3 UNION ALL SELECT id,storage_encoding,length(sha256),length(envelope_sha256) FROM snapshot_history INDEXED BY history_encoding_queue WHERE workspace_key=?1 AND storage_encoding=1 AND id>?2 AND id<=?3 ORDER BY id LIMIT 32";
const FINISH: &str = "DELETE FROM history_storage_sweep WHERE owner_hash=? AND through_id=after_id";

pub fn database_methods() -> String {
    let automatic = AUTOMATIC.replace("__AUTO_SCHEMA__", AUTO_SCHEMA)
        .replace("__AUTO_LOAD__", AUTO_LOAD).replace("__AUTO_STORE__", AUTO_STORE)
        .replace("__AUTO_ROWS__", AUTO_ROWS);
    (automatic + METHODS).replace("__SCHEMA__", SCHEMA).replace("__LOAD__", LOAD).replace("__STORE__", STORE)
        .replace("__LAST__", LAST).replace("__NEXT__", NEXT).replace("__FINISH__", FINISH)
}

// The watermark only schedules work. It never certifies a row or replaces verification.
// Both arms use bounded index seeks, even for workspaces with millions of chunk markers.
const AUTO_SCHEMA: &str = "CREATE TABLE IF NOT EXISTS history_auto_pack (owner_hash TEXT PRIMARY KEY, after_id INTEGER NOT NULL, saved_bytes INTEGER NOT NULL) WITHOUT ROWID";
const AUTO_LOAD: &str = "SELECT after_id,saved_bytes FROM history_auto_pack WHERE owner_hash=?";
const AUTO_STORE: &str = "INSERT OR REPLACE INTO history_auto_pack(owner_hash,after_id,saved_bytes) VALUES(?,?,?)";
const AUTO_ROWS: &str = "SELECT id FROM snapshot_history INDEXED BY history_encoding_queue WHERE workspace_key=?1 AND storage_encoding=0 AND id>?2 UNION ALL SELECT id FROM snapshot_history INDEXED BY history_encoding_queue WHERE workspace_key=?1 AND storage_encoding=1 AND id>?2 ORDER BY id LIMIT 16";

const AUTOMATIC: &str = r####"    internal fun packIdleHistory(owner: String): Pair<Boolean, Long> {
        val db = writableDatabase
        check(db.inTransaction())
        check(NativeSnapshotVerifier.available && NativeSnapshotVerifier.key.size == 32)
        val hash = sha256(owner)
        val exists = db.rawQuery("SELECT 1 FROM sqlite_master WHERE type='table' AND name='history_auto_pack'", null)
            .use { it.moveToFirst() }
        val previous = if (exists) db.rawQuery("__AUTO_LOAD__", arrayOf(hash)).use {
            if (it.moveToFirst()) it.getLong(0) to it.getLong(1) else null
        } else null
        var after = previous?.first ?: 0L
        var saved = previous?.second ?: 0L
        val ids = db.rawQuery("__AUTO_ROWS__", arrayOf(owner, after.toString())).use { cursor ->
            buildList<Long> { while (cursor.moveToNext()) add(cursor.getLong(0)) }
        }
        if (ids.isEmpty()) return false to saved
        val started = android.os.SystemClock.elapsedRealtime()
        for (id in ids) {
            compactHistoryRow(db, owner, id, manual = true, onSaving = { saved += it })
            after = id
            if (android.os.SystemClock.elapsedRealtime() - started >= 20L) break
        }
        if (!exists) db.execSQL("__AUTO_SCHEMA__")
        db.execSQL("__AUTO_STORE__", arrayOf<Any>(hash, after, saved))
        return true to saved
    }

    private fun acknowledgeIdleRewrite(db: SQLiteDatabase, owner: String) {
        if (db.rawQuery("SELECT 1 FROM sqlite_master WHERE type='table' AND name='history_auto_pack'", null)
                .use { it.moveToFirst() }) {
            db.execSQL("UPDATE history_auto_pack SET saved_bytes=0 WHERE owner_hash=? AND saved_bytes>0",
                arrayOf(sha256(owner)))
        }
    }

"####;

const METHODS: &str = r####"    private fun storageBytesOnDisk(): Long =
        databaseFile.length() + java.io.File(databaseFile.path + "-wal").length()

    internal fun advanceStorageSweep(workspaceKey: String): StorageSweepProgress {
        val db = writableDatabase
        check(db.inTransaction())
        val owner = sha256(workspaceKey)
        db.execSQL("__SCHEMA__")
        val saved = db.rawQuery("__LOAD__", arrayOf(owner)).use {
            if (it.moveToFirst()) StorageSweepProgress(it.getLong(0), it.getLong(1),
                it.getLong(2), it.getLong(3), it.getLong(4)) else null
        }
        fun lastId(encoding: Int) = db.rawQuery("__LAST__", arrayOf(workspaceKey, encoding.toString())).use {
            if (it.moveToFirst()) it.getLong(0) else 0L
        }
        val start = saved ?: StorageSweepProgress(maxOf(lastId(0), lastId(1)), 0, 0, 0, storageBytesOnDisk())
        if (saved != null && start.complete) return start
        // Finish the cursor before changing any index entry it selected.
        val rows = db.rawQuery("__NEXT__", arrayOf(workspaceKey, start.afterId.toString(), start.throughId.toString())).use { cursor ->
            buildList<Pair<Long, Boolean>> {
                while (cursor.moveToNext()) {
                    val eligible = cursor.getInt(2) == 64 && (cursor.getInt(1) == 0 || cursor.getInt(3) == 64)
                    add(cursor.getLong(0) to eligible)
                    if (eligible) break
                }
            }
        }
        var rewritten = start.rewritten
        rows.lastOrNull()?.let { (id, eligible) ->
            if (eligible && compactHistoryRow(db, workspaceKey, id, manual = true)) rewritten++
        }
        val next = start.copy(afterId = rows.lastOrNull()?.first ?: start.throughId,
            examined = start.examined + rows.size, rewritten = rewritten)
        db.execSQL("__STORE__", arrayOf<Any>(owner, next.throughId, next.afterId,
            next.examined, next.rewritten, next.baselineBytes))
        return next
    }

    internal fun finishStorageSweep(workspaceKey: String) {
        val db = writableDatabase
        check(db.inTransaction())
        db.compileStatement("__FINISH__").use { statement ->
            statement.bindString(1, sha256(workspaceKey))
            check(statement.executeUpdateDelete() == 1) { "Storage maintenance cursor was not complete." }
        }
    }

"####;

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::{params, Connection};

    #[test]
    fn idle_progress_rolls_back_with_payload_and_resumes_only_its_owner() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY, workspace_key TEXT, storage_encoding INTEGER, app_data_json TEXT);
            CREATE INDEX history_encoding_queue ON snapshot_history(workspace_key,storage_encoding,id);
            INSERT INTO snapshot_history VALUES(1,'a',1,'old'),(2,'b',0,'private'),(3,'a',2,'marker'),(4,'a',0,'raw');").unwrap();
        db.execute_batch(AUTO_SCHEMA).unwrap();
        let next = |owner: &str| {
            let after = db.query_row(AUTO_LOAD, [owner], |r| r.get::<_, i64>(0)).unwrap_or(0);
            db.prepare(AUTO_ROWS).unwrap().query_map(params![owner,after], |r| r.get::<_, i64>(0))
                .unwrap().collect::<Result<Vec<_>, _>>().unwrap()
        };
        assert_eq!(next("a"), [1,4]);
        db.execute_batch("BEGIN; UPDATE snapshot_history SET app_data_json='smaller' WHERE id=1").unwrap();
        db.execute(AUTO_STORE, params!["a",1,300]).unwrap();
        db.execute_batch("ROLLBACK").unwrap();
        assert_eq!(next("a"), [1,4]);
        assert_eq!(db.query_row("SELECT app_data_json FROM snapshot_history WHERE id=1", [], |r| r.get::<_,String>(0)).unwrap(), "old");
        db.execute(AUTO_STORE, params!["a",4,300]).unwrap();
        assert!(next("a").is_empty());
        assert_eq!(next("b"), [2]);
        db.execute_batch("WITH RECURSIVE n(i) AS (VALUES(5) UNION ALL SELECT i+1 FROM n WHERE i<100)
            INSERT INTO snapshot_history SELECT i,'a',i%2,'new' FROM n").unwrap();
        assert_eq!(next("a"), (5..21).collect::<Vec<_>>());
    }

    #[test]
    fn manual_sweep_seeks_two_queues_resumes_after_rollback_and_isolates_owners() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY, workspace_key TEXT, storage_encoding INTEGER, sha256 TEXT, envelope_sha256 TEXT);
            CREATE INDEX history_encoding_queue ON snapshot_history(workspace_key,storage_encoding,id);
            INSERT INTO snapshot_history VALUES (2,'guest',1,'a',''),(3,'other',0,'b',''),(4,'guest',2,'c','e'),(5,'guest',0,'d','e'),(8,'guest',1,'e','e');").unwrap();
        db.execute_batch(SCHEMA).unwrap();
        let high = db.query_row(LAST, params!["guest", 1], |r| r.get::<_, i64>(0)).unwrap();
        assert_eq!(high, 8);
        db.execute(STORE, params!["guest hash",high,2,1,0,12345]).unwrap();
        db.execute("INSERT INTO snapshot_history VALUES (9,'guest',0,'f','')", []).unwrap();
        let ids = |after| db.prepare(NEXT).unwrap().query_map(params!["guest",after,high],
            |r| r.get::<_,i64>(0)).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(ids(2), [5,8]);
        let plan = db.prepare(&format!("EXPLAIN QUERY PLAN {NEXT}")).unwrap()
            .query_map(params!["guest",2,high], |r| r.get::<_,String>(3)).unwrap()
            .collect::<Result<Vec<_>,_>>().unwrap().join("\n");
        assert_eq!(plan.matches("SEARCH snapshot_history USING INDEX history_encoding_queue").count(), 2, "{plan}");
        assert!(!plan.contains("TEMP B-TREE"), "{plan}");
        db.execute_batch("BEGIN; UPDATE snapshot_history SET storage_encoding=2 WHERE id=5").unwrap();
        db.execute(STORE, params!["guest hash",high,5,2,1,12345]).unwrap();
        db.execute_batch("ROLLBACK").unwrap();
        let after = db.query_row(LOAD, ["guest hash"], |r| r.get::<_,i64>(1)).unwrap();
        assert_eq!(ids(after), [5,8]);
        assert_eq!(db.execute(FINISH, ["guest hash"]).unwrap(), 0);
        db.execute(STORE, params!["other hash",3,3,1,0,100]).unwrap();
        db.execute(STORE, params!["guest hash",high,high,3,1,12345]).unwrap();
        assert_eq!(db.execute(FINISH, ["guest hash"]).unwrap(), 1);
        assert_eq!(db.query_row(LOAD, ["other hash"], |r| r.get::<_,i64>(0)).unwrap(), 3);
    }
}
