// 3.0.3.151 - 手动整理按系统负载等待。
// 3.0.3.150 - 在现有事务内转换和复核大工作区历史。
#[path = "../android_shared_history_sql.rs"]
mod sql;

pub fn database_adapter() -> String {
    let mut ddl = String::new();
    for statement in sql::SCHEMA {
        ddl.push_str(&format!("        database.execSQL(\"\"\"{statement}\"\"\")\n"));
    }
    BLOCKS.replace("__SCHEMA__", &ddl).replace("__READ_PARTS__", sql::READ_PARTS)
}

const BLOCKS: &str = r####"
    fun installBlockSchema(database: SQLiteDatabase) {
        check(database.inTransaction())
__SCHEMA__    }

    @JvmStatic private external fun nativeStorageDelay(status: Int, previousMs: Long, coolingMs: Long): Long
    fun storageDelay(status: Int, previousMs: Long, coolingMs: Long): Long =
        if (available) nativeStorageDelay(status, previousMs, coolingMs)
        else if (status >= 3) -2L else previousMs.coerceIn(0L, 2000L)

    @JvmStatic private external fun nativePrepareBlocks(stored: ByteArray, prefix: String, expected: String,
        envelope: String, supported: Int, limit: Int): Array<ByteArray>?
    @JvmStatic private external fun nativePackPart(raw: ByteArray): ByteArray?
    @JvmStatic private external fun nativeRestoreBlocks(parts: Array<ByteArray>, prefix: String,
        expected: String, envelope: String, supported: Int): ByteArray?

    private fun readBlocks(database: SQLiteDatabase, id: Long, owner: String,
        prefix: String, expected: String, envelope: String): ByteArray {
        check(database.inTransaction())
        val parts = ArrayList<ByteArray>()
        var bytes = 0L
        database.rawQuery("""__READ_PARTS__""", arrayOf(id.toString(), owner)).use { c ->
            while (c.moveToNext()) {
                check(!c.isNull(0) && parts.size < 8192)
                val part = c.getBlob(0)
                bytes += part.size
                check(bytes <= 33554432L + 8192 * 3)
                parts.add(part)
            }
        }
        return checkNotNull(nativeRestoreBlocks(parts.toTypedArray(), prefix, expected, envelope,
            APP_DATA_SCHEMA_VERSION)) { "Cannot reconstruct verified history." }
    }

    private class BlockStatements(val db: SQLiteDatabase, val owner: String) : java.io.Closeable {
        private val statements = mutableListOf<android.database.sqlite.SQLiteStatement>()
        private fun sql(text: String) = db.compileStatement(text).also { statements.add(it) }
        private val span by lazy { sql("SELECT coalesce((SELECT id FROM history_span WHERE workspace_key=? AND digest=?),0)") }
        private val part by lazy { sql("SELECT coalesce((SELECT id FROM history_part WHERE workspace_key=? AND digest=?),0)") }
        private val addSpan by lazy { sql("INSERT INTO history_span(workspace_key,digest) VALUES(?,?)") }
        private val addPart by lazy { sql("INSERT INTO history_part(workspace_key,digest,body) VALUES(?,?,?)") }
        private val addMember by lazy { sql("INSERT INTO history_member(span,pos,part) VALUES(?,?,?)") }
        private val addUse by lazy { sql("INSERT INTO history_use(history_id,pos,span) VALUES(?,?,?)") }
        override fun close() { statements.asReversed().forEach { it.close() } }
        private fun android.database.sqlite.SQLiteStatement.keyed(key: ByteArray) = apply {
            bindString(1, owner)
            bindBlob(2, key)
        }
        private fun android.database.sqlite.SQLiteStatement.link(parent: Long, pos: Int, child: Long) {
            check(parent > 0L && child > 0L)
            bindLong(1, parent)
            bindLong(2, pos.toLong())
            bindLong(3, child)
            execute()
        }

        // Known spans cost one indexed lookup. Only new parts cross the encoder.
        fun stage(id: Long, raw: ByteArray, layout: ByteArray) {
            val b = java.nio.ByteBuffer.wrap(layout).order(java.nio.ByteOrder.LITTLE_ENDIAN)
            check(b.int == raw.size)
            val spans = b.int
            check(spans in 1..683)
            var offset = 0
            for (index in 0 until spans) {
                val key = ByteArray(32).also { b.get(it) }
                val n = b.short.toInt() and 65535
                check(n in 1..48)
                val found = span.keyed(key).simpleQueryForLong()
                val sid = if (found > 0L) found else addSpan.keyed(key).executeInsert()
                for (pos in 0 until n) {
                    val len = b.short.toInt() and 65535
                    check(len in 1..32768 && offset <= raw.size - len)
                    if (found > 0L) {
                        b.position(b.position() + 32)
                    } else {
                        val digest = ByteArray(32).also { b.get(it) }
                        var partId = part.keyed(digest).simpleQueryForLong()
                        if (partId == 0L) {
                            val encoded = checkNotNull(nativePackPart(raw.copyOfRange(offset, offset + len)))
                            addPart.keyed(digest).bindBlob(3, encoded)
                            partId = addPart.executeInsert()
                        }
                        addMember.link(sid, pos, partId)
                    }
                    offset += len
                }
                addUse.link(id, index, sid)
            }
            check(offset == raw.size && !b.hasRemaining())
        }
    }

    fun publishBlocks(database: SQLiteDatabase, owner: String, id: Long, source: ByteArray,
        prefix: String, expected: String, envelope: String, encoding: Int, rotating: Boolean): Boolean {
        check(database.inTransaction() && owner.isNotEmpty() && id > 0L)
        if (!available || envelope.length != 64 || expected.length != 64 || encoding !in 0..2 ||
            source.size !in 4096..33554432 || (source.size < 131072 && source[0] != 33.toByte())) return false
        val rt = Runtime.getRuntime()
        val spare = rt.maxMemory() - (rt.totalMemory() - rt.freeMemory()) - 32L * 1024L * 1024L
        val limit = (spare / 4L).coerceIn(0L, 33554432L).toInt()
        if (limit < 131072 || source.size > limit) {
            if (rotating) return false
            throw StorageMaintenanceInsufficientMemory()
        }
        val prepared = nativePrepareBlocks(source, prefix, expected, envelope, APP_DATA_SCHEMA_VERSION, limit)
            ?: return false
        val raw = prepared[0]
        val disk = android.os.StatFs(requireNotNull(File(database.path).parent)).availableBytes
        if (disk < 64L * 1024L * 1024L + 3L * raw.size) {
            if (rotating) return false
            throw StorageMaintenanceInsufficientSpace()
        }
        val fields = prefix.split('\u0000')
        check(fields.size == 9 && fields[1] == "snapshot_history" && fields[2] == id.toString() && fields[3] == owner)
        if (rotating) {
            val exact = database.querySnapshotRows("current_snapshot", arrayOf("app_data_json"),
                "workspace_key=? AND schema_version=? AND revision=? AND item_count=? AND sha256=?",
                arrayOf(owner, fields[4], fields[5], fields[6], expected), null, null, null, "1").use {
                it.moveToFirst() && it.getBlob(0).contentEquals(raw)
            }
            check(exact) { "Source row changed before rotation." }
        }
        // A pinned migration reads its source directly from querySnapshotRows.
        // Publication follows readback of the real persisted spans, not the plan.
        // A throw after the first INSERT aborts the entire enclosing transaction.
        BlockStatements(database, owner).use { it.stage(id, raw, prepared[1]) }
        val checked = readBlocks(database, id, owner, prefix, expected, envelope)
        check(checked.contentEquals(raw)) { "Stored history differs from source." }
        val constraint = if (rotating) " AND app_data_json='' AND envelope_sha256=''" else " AND envelope_sha256=?"
        val args = arrayOf(id.toString(), owner, fields[4], fields[5], fields[6], fields[7],
            expected, encoding.toString())
        check(database.update("snapshot_history", ContentValues().apply {
            put("storage_encoding", 3)
            put("app_data_json", SnapshotPayload.BLOCK_MARKER)
            put("envelope_sha256", envelope)
        }, "id=? AND workspace_key=? AND schema_version=? AND revision=? AND item_count=? " +
           "AND created_at_epoch_millis=? AND sha256=? AND storage_encoding=?" + constraint,
            if (rotating) args else args + envelope) == 1) { "History row changed before publication." }
        return true
    }

"####;
