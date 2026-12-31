// 3.0.3.150 - 为旧原文、单条压缩和旧分块建立独立于新版的可恢复整理进度。
// 3.0.3.149 - 在原有进度之前补查旧版跳过的原文记录。
// 3.0.3.147 - 重新遍历旧版已跳过的历史
//! Bounded explicit Android maintenance, with a crash-resumable per-owner cursor.
const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS history_storage_sweep (owner_hash TEXT PRIMARY KEY, through_id INTEGER NOT NULL, after_id INTEGER NOT NULL, examined INTEGER NOT NULL, rewritten INTEGER NOT NULL, baseline_bytes INTEGER NOT NULL) WITHOUT ROWID";
const LOAD: &str = "SELECT through_id,after_id,examined,rewritten,baseline_bytes FROM history_storage_sweep WHERE owner_hash=?";
const STORE: &str = "INSERT OR REPLACE INTO history_storage_sweep(owner_hash,through_id,after_id,examined,rewritten,baseline_bytes) VALUES(?,?,?,?,?,?)";
const LAST: &str = "SELECT id FROM snapshot_history INDEXED BY history_encoding_queue WHERE workspace_key=? AND storage_encoding=? ORDER BY id DESC LIMIT 1";
const NEXT: &str = "SELECT id,storage_encoding,length(sha256),length(envelope_sha256) FROM snapshot_history INDEXED BY history_encoding_queue WHERE workspace_key=?1 AND storage_encoding=0 AND id>?2 AND id<=?3 UNION ALL SELECT id,storage_encoding,length(sha256),length(envelope_sha256) FROM snapshot_history INDEXED BY history_encoding_queue WHERE workspace_key=?1 AND storage_encoding=1 AND id>?2 AND id<=?3 UNION ALL SELECT id,storage_encoding,length(sha256),length(envelope_sha256) FROM snapshot_history INDEXED BY history_encoding_queue WHERE workspace_key=?1 AND storage_encoding=2 AND id>?2 AND id<=?3 ORDER BY id LIMIT 1";
const FINISH: &str = "DELETE FROM history_storage_sweep WHERE owner_hash=? AND through_id=after_id";

pub fn database_methods() -> String {
    let automatic = AUTOMATIC.replace("__AUTO_SCHEMA__", AUTO_SCHEMA)
        .replace("__AUTO_LOAD__", AUTO_LOAD).replace("__AUTO_STORE__", AUTO_STORE)
        .replace("__AUTO_ROWS__", AUTO_ROWS)
        .replace("__PREVIOUS_RAW__", PREVIOUS_RAW)
        .replace("__SHARE_ROWS__", SHARE_ROWS);
    (automatic + METHODS).replace("__SCHEMA__", SCHEMA).replace("__LOAD__", LOAD).replace("__STORE__", STORE)
        .replace("__LAST__", LAST).replace("__NEXT__", NEXT).replace("__FINISH__", FINISH)
}

// The watermark only schedules work. It never certifies a row or replaces verification.
// Both arms use bounded index seeks, even for workspaces with millions of chunk markers.
const AUTO_SCHEMA: &str = "CREATE TABLE IF NOT EXISTS history_auto_pack (owner_hash TEXT PRIMARY KEY, after_id INTEGER NOT NULL, saved_bytes INTEGER NOT NULL) WITHOUT ROWID";
const AUTO_LOAD: &str = "SELECT after_id,saved_bytes FROM history_auto_pack WHERE owner_hash=?";
const AUTO_STORE: &str = "INSERT OR REPLACE INTO history_auto_pack(owner_hash,after_id,saved_bytes) VALUES(?,?,?)";
const AUTO_ROWS: &str = "SELECT id FROM snapshot_history INDEXED BY history_encoding_queue WHERE workspace_key=?1 AND storage_encoding=0 AND id>?2 UNION ALL SELECT id FROM snapshot_history INDEXED BY history_encoding_queue WHERE workspace_key=?1 AND storage_encoding=1 AND id>?2 UNION ALL SELECT id FROM snapshot_history INDEXED BY history_encoding_queue WHERE workspace_key=?1 AND storage_encoding=2 AND id>?2 ORDER BY id LIMIT 16";

// A release may already have advanced its cursor past v5 records. Revisit
// only raw IDs in the skipped prefix. Never scan through chunked/packed data.
const PREVIOUS_RAW: &str = "SELECT id FROM snapshot_history INDEXED BY history_encoding_queue WHERE workspace_key=? AND storage_encoding=0 AND id>? AND id<=? ORDER BY id LIMIT 16";

// Read only a bounded run of packed rows. Do not scan an entire workspace looking
// for good candidates. Hold the short tail for the next saves to complete a group.
const SHARE_ROWS: &str = "SELECT id,length(CAST(app_data_json AS BLOB)) FROM snapshot_history INDEXED BY history_encoding_queue WHERE workspace_key=? AND storage_encoding=1 AND id>? AND id<=? ORDER BY id LIMIT 8";

const AUTOMATIC: &str = r####"    internal fun packIdleHistory(owner: String): Pair<Boolean, Long> {
        val db = writableDatabase
        check(db.inTransaction())
        check(NativeSnapshotVerifier.available && NativeSnapshotVerifier.key.size == 32)
        val hash = "blocks1:" + sha256(owner)
        val exists = db.rawQuery("SELECT 1 FROM sqlite_master WHERE type='table' AND name='history_auto_pack'", null)
            .use { it.moveToFirst() }
        val previous = if (exists) db.rawQuery("__AUTO_LOAD__", arrayOf(hash)).use {
            if (it.moveToFirst()) it.getLong(0) to it.getLong(1) else null
        } else null
        val after = previous?.first ?: 0L
        var saved = previous?.second ?: 0L
        // A separate per-owner checkpoint covers the fixed prefix skipped by
        // earlier releases. A new database has no prefix. -1 means complete.
        val legacyKey = "v5raw:$hash"
        val resume = if (previous == null) -1L else
            db.rawQuery("__AUTO_LOAD__", arrayOf(legacyKey)).use { if (it.moveToFirst()) it.getLong(0) else 0L }
        val backfill = resume >= 0L
        val selection = if (backfill)
            db.rawQuery("__PREVIOUS_RAW__", arrayOf(owner, resume.toString(), after.toString()))
        else db.rawQuery("__AUTO_ROWS__", arrayOf(owner, after.toString()))
        val ids = selection.use { cursor ->
            buildList<Long> { while (cursor.moveToNext()) add(cursor.getLong(0)) }
        }
        if (ids.isEmpty()) {
            if (!backfill) return (exists && after > 0L && shareIdleGroup(db, owner, hash, after)) to saved
            db.execSQL("__AUTO_STORE__", arrayOf<Any>(legacyKey, -1L, 0L))
            return true to saved
        }
        val started = android.os.SystemClock.elapsedRealtime()
        var through = ids.first()
        for (id in ids) {
            compactHistoryRow(db, owner, id, manual = true, onSaving = { saved += it })
            through = id
            if (android.os.SystemClock.elapsedRealtime() - started >= 20L) break
        }
        if (!exists) db.execSQL("__AUTO_SCHEMA__")
        if (backfill || previous == null) {
            db.execSQL("__AUTO_STORE__", arrayOf<Any>(legacyKey, if (backfill) through else -1L, 0L))
        }
        db.execSQL("__AUTO_STORE__", arrayOf<Any>(hash, if (backfill) after else through, saved))
        return true to saved
    }

    // Probe the actual SQLite trees including references, overflow, manifests
    // and indexes. Rejecting a group rolls back *all* changes before advancing
    // its scheduling cursor in a new transaction. No history record is dropped.
    private fun shareIdleGroup(db: SQLiteDatabase, owner: String, hash: String, through: Long): Boolean {
        val after = db.rawQuery("__AUTO_LOAD__", arrayOf("chunks:$hash")).use {
            if (it.moveToFirst()) it.getLong(0) else 0L
        }
        val group = db.rawQuery("__SHARE_ROWS__", arrayOf(owner, after.toString(), through.toString())).use { c ->
            buildList<Pair<Long, Long>> { while (c.moveToNext()) add(c.getLong(0) to c.getLong(1)) }
        }
        if (group.size < 8) return false
        val end = group.last().first
        val candidates = group.filter { it.second in 8192L..262144L }
        if (candidates.isNotEmpty()) {
            fun pages(pragma: String) = db.rawQuery("PRAGMA $pragma", null).use {
                check(it.moveToFirst()); it.getLong(0)
            }
            fun used() = pages("page_count") - pages("freelist_count")
            val before = used()
            var changed = false
            for ((id, _) in candidates) {
                if (compactHistoryRow(db, owner, id, manual = true, shareOnly = true)) changed = true
            }
            if (changed && used() >= before) throw StorageGroupNotSmaller(end)
        }
        finishIdleGroup(owner, end)
        return true
    }

    internal fun finishIdleGroup(owner: String, through: Long) {
        val db = writableDatabase
        check(db.inTransaction())
        db.execSQL("__AUTO_STORE__", arrayOf<Any>("chunks:blocks1:" + sha256(owner), through, 0L))
    }

    private fun acknowledgeIdleRewrite(db: SQLiteDatabase, owner: String) {
        if (db.rawQuery("SELECT 1 FROM sqlite_master WHERE type='table' AND name='history_auto_pack'", null)
                .use { it.moveToFirst() }) {
            db.execSQL("UPDATE history_auto_pack SET saved_bytes=0 WHERE owner_hash=? AND saved_bytes>0",
                arrayOf("blocks1:" + sha256(owner)))
        }
    }

"####;

const METHODS: &str = r####"    internal fun storageBytesOnDisk(): Long =
        databaseFile.length() + java.io.File(databaseFile.path + "-wal").length()

    // A complete row cursor can still be waiting for a safe physical rewrite.
    // Check the per-owner receipt, never the number of rows or the global schema.
    internal fun hasInterruptedSweep(workspaceKey: String): Boolean {
        val db = writableDatabase
        check(db.inTransaction())
        val exists = db.rawQuery("SELECT 1 FROM sqlite_master WHERE type='table' AND name='history_storage_sweep'", null)
            .use { it.moveToFirst() }
        return exists && db.rawQuery("__LOAD__", arrayOf("blocks1:" + sha256(workspaceKey))).use { it.moveToFirst() }
    }

    // A few rows share a sync barrier. Never hold the writer for an unbounded
    // batch. Cursors and converted rows commit together or not at all.
    internal fun runStorageBatch(workspaceKey: String): StorageSweepProgress {
        val start = android.os.SystemClock.elapsedRealtime()
        var progress = advanceStorageSweep(workspaceKey)
        var rows = 1
        while (!progress.complete && rows < 12 && android.os.SystemClock.elapsedRealtime() - start < 140L) {
            progress = advanceStorageSweep(workspaceKey)
            rows++
        }
        return progress
    }

    internal fun advanceStorageSweep(workspaceKey: String): StorageSweepProgress {
        val db = writableDatabase
        check(db.inTransaction())
        val owner = "blocks1:" + sha256(workspaceKey)
        db.execSQL("__SCHEMA__")
        val saved = db.rawQuery("__LOAD__", arrayOf(owner)).use {
            if (it.moveToFirst()) StorageSweepProgress(it.getLong(0), it.getLong(1),
                it.getLong(2), it.getLong(3), it.getLong(4)) else null
        }
        fun lastId(encoding: Int) = db.rawQuery("__LAST__", arrayOf(workspaceKey, encoding.toString())).use {
            if (it.moveToFirst()) it.getLong(0) else 0L
        }
        val start = saved ?: StorageSweepProgress(maxOf(lastId(0), lastId(1), lastId(2)), 0, 0, 0, storageBytesOnDisk())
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
            statement.bindString(1, "blocks1:" + sha256(workspaceKey))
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
        assert_eq!(next("a"), [1,3,4]);
        db.execute_batch("BEGIN; UPDATE snapshot_history SET app_data_json='smaller' WHERE id=1").unwrap();
        db.execute(AUTO_STORE, params!["a",1,300]).unwrap();
        db.execute_batch("ROLLBACK").unwrap();
        assert_eq!(next("a"), [1,3,4]);
        assert_eq!(db.query_row("SELECT app_data_json FROM snapshot_history WHERE id=1", [], |r| r.get::<_,String>(0)).unwrap(), "old");
        db.execute(AUTO_STORE, params!["a",4,300]).unwrap();
        assert!(next("a").is_empty());
        assert_eq!(next("b"), [2]);
        let old_raw = |after, through| db.prepare(PREVIOUS_RAW).unwrap()
            .query_map(params!["a", after, through], |r| r.get::<_, i64>(0)).unwrap()
            .collect::<Result<Vec<_>, _>>().unwrap();
        // A previous sweep skipped id=4. No other owner's raw id=2,
        // packed id=1, chunk id=3, or newer rows may enter this prefix.
        assert_eq!(old_raw(0, 4), [4]);
        assert!(old_raw(4, 4).is_empty());
        db.execute_batch("BEGIN; UPDATE snapshot_history SET storage_encoding=1 WHERE id=4").unwrap();
        db.execute(AUTO_STORE, params!["v5raw:a",4,0]).unwrap();
        assert!(old_raw(0, 4).is_empty());
        db.execute_batch("ROLLBACK").unwrap();
        assert!(db.query_row(AUTO_LOAD, ["v5raw:a"], |r| r.get::<_, i64>(0)).is_err());
        assert_eq!(old_raw(0, 4), [4]);
        db.execute_batch("WITH RECURSIVE n(i) AS (VALUES(5) UNION ALL SELECT i+1 FROM n WHERE i<100)
            INSERT INTO snapshot_history SELECT i,'a',i%2,'new' FROM n").unwrap();
        assert_eq!(next("a"), (5..21).collect::<Vec<_>>());
        assert_eq!(old_raw(0, 4), [4]);
        assert_eq!(old_raw(4, 99), (6..38).step_by(2).collect::<Vec<_>>());
    }

    #[test]
    fn sharing_uses_only_processed_packed_rows_for_one_owner_in_bounded_groups() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY, workspace_key TEXT, storage_encoding INTEGER, app_data_json TEXT);
            CREATE INDEX history_encoding_queue ON snapshot_history(workspace_key,storage_encoding,id);
            INSERT INTO snapshot_history VALUES(1,'a',1,'done'),(2,'b',1,'other'),(3,'a',2,'marker'),(4,'a',0,'raw');
            WITH RECURSIVE n(i) AS (VALUES(5) UNION ALL SELECT i+1 FROM n WHERE i<100)
            INSERT INTO snapshot_history SELECT i,'a',1,'文' FROM n").unwrap();
        let select = |after: i64, through: i64| {
            db.prepare(SHARE_ROWS).unwrap().query_map(params!["a",after,through], |r|
                Ok((r.get::<_,i64>(0)?, r.get::<_,i64>(1)?)))
                .unwrap().collect::<Result<Vec<_>, _>>().unwrap()
        };
        assert_eq!(select(1,6), [(5,3),(6,3)]);
        assert_eq!(select(7,100), (8..16).map(|id| (id,3)).collect::<Vec<_>>());
        assert!(select(99,99).is_empty());
    }

    #[test]
    fn manual_sweep_seeks_three_queues_resumes_after_rollback_and_isolates_owners() {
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
        assert_eq!(ids(2), [4]);
        assert_eq!(ids(4), [5]);
        assert_eq!(ids(5), [8]);
        let plan = db.prepare(&format!("EXPLAIN QUERY PLAN {NEXT}")).unwrap()
            .query_map(params!["guest",2,high], |r| r.get::<_,String>(3)).unwrap()
            .collect::<Result<Vec<_>,_>>().unwrap().join("\n");
        assert_eq!(plan.matches("SEARCH snapshot_history USING INDEX history_encoding_queue").count(), 3, "{plan}");
        assert!(!plan.contains("TEMP B-TREE"), "{plan}");
        db.execute_batch("BEGIN; UPDATE snapshot_history SET storage_encoding=3 WHERE id=5").unwrap();
        db.execute(STORE, params!["guest hash",high,5,2,1,12345]).unwrap();
        db.execute_batch("ROLLBACK").unwrap();
        let after = db.query_row(LOAD, ["guest hash"], |r| r.get::<_,i64>(1)).unwrap();
        assert_eq!(ids(after), [4]);
        assert_eq!(ids(4), [5]);
        assert_eq!(db.execute(FINISH, ["guest hash"]).unwrap(), 0);
        db.execute(STORE, params!["other hash",3,3,1,0,100]).unwrap();
        db.execute(STORE, params!["guest hash",high,high,3,1,12345]).unwrap();
        assert_eq!(db.execute(FINISH, ["guest hash"]).unwrap(), 1);
        assert_eq!(db.query_row(LOAD, ["other hash"], |r| r.get::<_,i64>(0)).unwrap(), 3);
    }
}
