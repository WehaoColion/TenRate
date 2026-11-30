// v3.0.2.91 - Share pinned persisted-manifest recovery with the Android snapshot cursor.
// v3.0.2.90 - Verify the persisted source payload in the pinned SQLite transaction before staging.
// v3.0.2.89 - Stage authenticated chunks and manifest in the pinned Android SQLite transaction; no marker publication.
// v3.0.2.83 - Bind authenticated native chunk recovery to a pinned workspace SQLite reader.
// v3.0.2.64 - Expose bounded authenticated native chunk plan for the Android database adapter.
// v3.0.2.49 - Avoid redundant raw history allocation during bounded lossless packing.
// v3.0.2.24 - Retain single-row deferred compaction contract of downstream sourcegen.
// v3.0.2.15 - Defer large history compression, retaining the canonical authenticated row.
// v2.22.49.8 - Authenticate compact canonical history without expanding it at launch.
const DATABASE: &str = "com/ofairyo/gridtimer/data/AppStateDatabase.kt";
const DIAGNOSTICS: &str = "com/ofairyo/gridtimer/diagnostics/DiagnosticsExporter.kt";

fn replace(source: &mut String, old: &str, new: &str) -> Result<(), String> {
    if source.matches(old).count() != 1 {
        return Err(format!("history storage anchor is not unique: {old}"));
    }
    *source = source.replacen(old, new, 1);
    Ok(())
}

pub fn render(path: &str, base: &str) -> Result<String, String> {
    let mut source = base.to_owned();
    if path == DIAGNOSTICS {
        replace(
            &mut source,
            "val raw = cursor.getString(4)",
            "val raw = com.ofairyo.gridtimer.data.SnapshotPayload.decode(cursor.getString(4))",
        )?;
    }
    if path == "com/ofairyo/gridtimer/ui/GridTimerScreen.kt" {
        replace(
            &mut source,
            "    androidx.activity.compose.ReportDrawnWhen { true }",
            r#"    androidx.activity.compose.ReportDrawnWhen { true }
    val loadingGateStarted = androidx.compose.runtime.remember {
        if (initialized) null else android.os.SystemClock.elapsedRealtime()
    }
    androidx.compose.runtime.LaunchedEffect(initialized) {
        if (initialized) {
            androidx.compose.runtime.withFrameNanos { }
            val elapsed = loadingGateStarted?.let { android.os.SystemClock.elapsedRealtime() - it } ?: 0L
            android.util.Log.i("StartupLatency", "loadingGate elapsedMs=$elapsed")
        }
    }"#,
        )?;
    }
    if path != DATABASE {
        return Ok(source);
    }
    replace(
        &mut source,
        "const val DATABASE_VERSION = 4",
        "const val DATABASE_VERSION = 5",
    )?;
    replace(&mut source, "        setWriteAheadLoggingEnabled(true)",
        "        NativeSnapshotVerifier.initialize(context.applicationContext)\n        setWriteAheadLoggingEnabled(true)")?;
    // The extra column is a migration queue, never an integrity receipt. Every
    // actual payload (including rows marked complete) is still verified at launch.
    replace(&mut source, "        createSnapshotQuarantineSchema(database)\n    }\n\n    override fun onUpgrade",
        "        createSnapshotQuarantineSchema(database)\n        createHistoryEncodingSchema(database)\n    }\n\n    override fun onUpgrade")?;
    replace(&mut source, "    private fun createSnapshotQuarantineSchema(database: SQLiteDatabase) {",
        "    private fun createHistoryEncodingSchema(database: SQLiteDatabase) {\n        database.execSQL(\"ALTER TABLE $HISTORY_TABLE ADD COLUMN storage_encoding INTEGER NOT NULL DEFAULT 0\")\n        database.execSQL(\"CREATE INDEX history_encoding_queue ON $HISTORY_TABLE(workspace_key, storage_encoding, id)\")\n        database.execSQL(\"CREATE TABLE history_codec_key_state (id INTEGER PRIMARY KEY, key_id TEXT NOT NULL)\")\n    }\n\n    private fun createSnapshotQuarantineSchema(database: SQLiteDatabase) {")?;
    replace(&mut source, "                rebuildVersionTwoQuarantine(database)\n            }\n        }\n    }",
        "                rebuildVersionTwoQuarantine(database)\n            }\n        }\n        if (oldVersion < 5) createHistoryEncodingSchema(database)\n    }")?;
    replace(&mut source, "                database.execSQL(\"PRAGMA app_state_backup.user_version=$DATABASE_VERSION\")",
        "                database.execSQL(\"ALTER TABLE app_state_backup.snapshot_history ADD COLUMN storage_encoding INTEGER NOT NULL DEFAULT 0\")\n                database.execSQL(\"CREATE INDEX app_state_backup.history_encoding_queue ON snapshot_history(workspace_key, storage_encoding, id)\")\n                database.execSQL(\"CREATE TABLE app_state_backup.history_codec_key_state (id INTEGER PRIMARY KEY, key_id TEXT NOT NULL)\")\n                database.execSQL(\"PRAGMA app_state_backup.user_version=$DATABASE_VERSION\")")?;
    replace(&mut source, "        val freshTransaction = !database.inTransaction()\n        return withVerifiedSnapshotReads",
        "        val freshTransaction = !database.inTransaction()\n        if (freshTransaction) runCatching { compactHistory(workspaceKey) }.onFailure {\n            android.util.Log.w(\"StartupLatency\", \"historyCompact incomplete; retaining original rows\", it)\n        }\n        return withVerifiedSnapshotReads")?;
    replace(&mut source, "    private val snapshotReadWindow = ThreadLocal<SnapshotVerificationWindow>()",
        &format!("{MIGRATION}\n    private val snapshotReadWindow = ThreadLocal<SnapshotVerificationWindow>()"))?;
    // Allocate the row identity without temporarily storing the entire raw
    // payload. The enclosing transaction must replace the placeholder with
    // the original bytes or their authenticated packed representation.
    let history_insert = source.find("val historyId = database.insertOrThrow(")
        .ok_or("missing history insert")?;
    let history_end = history_insert + source[history_insert..].find("val historyEnvelope =")
        .ok_or("missing history envelope")?;
    let mut insert = source[history_insert..history_end].to_owned();
    replace(&mut insert, "appDataJson = current.appDataJson,",
        "appDataJson = if (current.appDataJson.length <= 2_097_152) \"\" else current.appDataJson,")?;
    source.replace_range(history_insert..history_end, &insert);
    replace(&mut source, "ContentValues().apply { put(\"envelope_sha256\", historyEnvelope) }",
        "ContentValues().apply {\n                        put(\"envelope_sha256\", historyEnvelope)\n                        // The old current remains durable until the transaction commits.\n                        // Avoid whole-workspace compression inside the foreground transaction for large payloads.\n                        if (current.appDataJson.length <= 2_097_152) {\n                            val packed = packHistory(current.appDataJson, historyId.toString(), workspaceKey, current.schemaVersion, current.revision, current.itemCount, now, currentDigest, historyEnvelope)\n                            put(\"app_data_json\", packed)\n                            put(\"storage_encoding\", if (SnapshotPayload.isPacked(packed)) 1 else 0)\n                        } else {\n                            put(\"storage_encoding\", 0)\n                            android.util.Log.i(\"NoteSaveLatency\", \"phase=history_pack_deferred\")\n                        }\n                    }")?;
    let history_start = source
        .find("            historyIds.forEach { id ->")
        .ok_or("missing history rewrite")?;
    let history_end = history_start
        + source[history_start..]
            .find("            val quarantineIds")
            .ok_or("missing quarantine rewrite")?;
    let old_history = source[history_start..history_end].to_owned();
    let mut new_history = old_history.clone();
    replace(&mut new_history, "cursor.getString(0).also { raw -> requirePrivacySnapshotSchema(raw, cursor.getInt(1)) }",
        "SnapshotPayload.decode(cursor.getString(0)).also { raw -> requirePrivacySnapshotSchema(raw, cursor.getInt(1)) }")?;
    replace(&mut source, &old_history, &new_history)?;
    replace(&mut source, "                        timestampColumn = \"created_at_epoch_millis\"\n                    ),\n                    \"id = ?\"",
        "                        timestampColumn = \"created_at_epoch_millis\"\n                    ).apply {\n                        val packed = packHistory(rewritten.appDataJson, id.toString(), workspaceKey, rewritten.schemaVersion, rewritten.revision, rewritten.itemCount, timestamp, digest, envelope)\n                        put(\"app_data_json\", packed)\n                        put(\"storage_encoding\", if (SnapshotPayload.isPacked(packed)) 1 else 0)\n                    },\n                    \"id = ?\"")?;
    replace(&mut source, "val raw = cursor.getString(0) ?: error(\"Backup contains an empty snapshot.\")",
        "val raw = SnapshotPayload.decode(cursor.getString(0) ?: error(\"Backup contains an empty snapshot.\"))")?;
    replace(
        &mut source,
        "appDataJson = cursor.getString(6),",
        "appDataJson = SnapshotPayload.decode(cursor.getString(6)),",
    )?;
    replace(&mut source, "val raw = cursor.getString(cursor.getColumnIndexOrThrow(\"app_data_json\"))\n                        ?: error(\"History snapshot JSON is null.\")",
        "val raw = SnapshotPayload.decode(cursor.getString(cursor.getColumnIndexOrThrow(\"app_data_json\"))\n                        ?: error(\"History snapshot JSON is null.\"))")?;
    replace(&mut source, "val raw = getString(getColumnIndexOrThrow(\"app_data_json\")) ?: return null",
        "val raw = SnapshotPayload.decode(getString(getColumnIndexOrThrow(\"app_data_json\")) ?: return null)")?;
    replace(
        &mut source,
        "private object NativeSnapshotVerifier {",
        &format!("private object NativeSnapshotVerifier {{\n{BRIDGE}"),
    )?;
    replace(&mut source, "nativeVerify(raw, length, prefix, digest, envelope, schema)",
        "if (raw.isNotEmpty() && raw[0] == 33.toByte()) nativeVerifyPacked(raw, length, prefix, digest, envelope, schema, key)\n            else nativeVerify(raw, length, prefix, digest, envelope, schema)")?;
    source.push_str(PAYLOAD);
    Ok(source)
}

const MIGRATION: &str = r####"
    private fun historyPrefix(id: String, owner: String, schema: Int, revision: Long, count: Int, time: Long): String =
        listOf("gridtimer-snapshot-envelope-v1", HISTORY_TABLE, id, owner, schema.toString(),
            revision.toString(), count.toString(), time.toString()).joinToString("\u0000", postfix = "\u0000")

    private fun packHistory(raw: String, id: String, owner: String, schema: Int, revision: Long,
        count: Int, time: Long, digest: String, envelope: String): String =
        NativeSnapshotVerifier.seal(raw, historyPrefix(id, owner, schema, revision, count, time), digest, envelope) ?: raw

    // Resume after the last committed batch in this process. Successfully packed
    // rows leave the durable queue; failed/unsupported rows stay eligible on a later sweep.
    private val historyCompactionAfter = mutableMapOf<String, Long>()

    @Synchronized
    private fun compactHistory(workspaceKey: String) {
        if (!NativeSnapshotVerifier.available || NativeSnapshotVerifier.key.size != 32) return
        val database = writableDatabase
        check(!database.inTransaction())
        val keyId = sha256(android.util.Base64.encodeToString(NativeSnapshotVerifier.key, android.util.Base64.NO_WRAP))
        withSnapshotWriteTransaction {
            val previousKey = database.rawQuery("SELECT key_id FROM history_codec_key_state WHERE id = 1", null).use {
                if (it.moveToFirst()) it.getString(0) else null
            }
            if (previousKey != keyId) {
                // Backup restore / key replacement pays full validation once and
                // reseals each canonical payload before its next fast startup.
                database.execSQL("UPDATE $HISTORY_TABLE SET storage_encoding = 0 WHERE storage_encoding != 0")
                database.execSQL("INSERT OR REPLACE INTO history_codec_key_state(id, key_id) VALUES(1, ?)", arrayOf(keyId))
                historyCompactionAfter.clear()
            }
        }
        var after = historyCompactionAfter[workspaceKey] ?: 0L
        var changed = 0
        var beforeBytes = 0L
        var afterBytes = 0L
        val started = android.os.SystemClock.elapsedRealtime()
        // This call is on the verified read path, never drain the queue here.
        // Row count is a hard bound; elapsed time is checked between rows, not
        // a guarantee that one SQLite or native operation finishes in time.
        run {
            val ids = database.rawQuery("SELECT id FROM $HISTORY_TABLE WHERE workspace_key = ? AND storage_encoding = 0 AND id > ? ORDER BY id LIMIT 4",
                arrayOf(workspaceKey, after.toString())).use { cursor ->
                buildList { while (cursor.moveToNext()) add(cursor.getLong(0)) }
            }
            if (ids.isEmpty()) {
                historyCompactionAfter.remove(workspaceKey)
                return
            }
            withSnapshotWriteTransaction {
                for (id in ids) {
                    if (id != ids.first() && android.os.SystemClock.elapsedRealtime() - started >= 50L) break
                    after = id
                    database.query(HISTORY_TABLE, HISTORY_QUERY_COLUMNS, "id = ? AND workspace_key = ?",
                        arrayOf(id.toString(), workspaceKey), null, null, null, "1").use { cursor ->
                        if (cursor is android.database.sqlite.SQLiteCursor && android.os.Build.VERSION.SDK_INT >= 28)
                            cursor.window = android.database.CursorWindow("history-pack", 16L * 1024 * 1024)
                        if (!cursor.moveToFirst()) return@use
                        val stored = cursor.getString(cursor.getColumnIndexOrThrow("app_data_json"))
                        val raw = runCatching { SnapshotPayload.decode(stored) }.getOrElse {
                            // Do not alter an unreadable row. The original verified
                            // read path still applies its recovery/read-only barriers.
                            return@use
                        }
                        val prefix = historyPrefix(id.toString(), workspaceKey,
                            cursor.getInt(cursor.getColumnIndexOrThrow("schema_version")),
                            cursor.getLong(cursor.getColumnIndexOrThrow("revision")),
                            cursor.getInt(cursor.getColumnIndexOrThrow("item_count")),
                            cursor.getLong(cursor.getColumnIndexOrThrow("created_at_epoch_millis")))
                        val digest = cursor.getString(cursor.getColumnIndexOrThrow("sha256"))
                        val envelope = cursor.getString(cursor.getColumnIndexOrThrow("envelope_sha256"))
                        // A future, corrupt or unrepresentable row stays untouched and
                        // is handled by the original recovery / read-only barriers.
                        val packed = NativeSnapshotVerifier.seal(raw, prefix, digest, envelope) ?: return@use
                        check(database.update(HISTORY_TABLE, ContentValues().apply {
                            put("app_data_json", packed)
                            put("storage_encoding", 1)
                        }, "id = ? AND workspace_key = ?", arrayOf(id.toString(), workspaceKey)) == 1)
                        val roundTrip = database.rawQuery("SELECT app_data_json FROM $HISTORY_TABLE WHERE id = ?", arrayOf(id.toString())).use {
                            if (it is android.database.sqlite.SQLiteCursor && android.os.Build.VERSION.SDK_INT >= 28)
                                it.window = android.database.CursorWindow("history-pack-check", 16L * 1024 * 1024)
                            check(it.moveToFirst()); it.getString(0)
                        }
                        check(roundTrip == packed) { "Compressed history write did not round-trip" }
                        changed++
                        beforeBytes += raw.toByteArray(Charsets.UTF_8).size
                        afterBytes += packed.length
                    }
                }
            }
            // Do not advance this cursor if the transaction threw or rolled back.
            historyCompactionAfter[workspaceKey] = after
        }
        if (changed > 0) android.util.Log.i("StartupLatency", "historyCompact rows=$changed rawBytes=$beforeBytes packedBytes=$afterBytes elapsedMs=${android.os.SystemClock.elapsedRealtime() - started}")
    }
"####;

const BRIDGE: &str = r####"
    @Volatile var key: ByteArray = ByteArray(0)
        private set

    @Synchronized fun initialize(context: Context) {
        if (key.isNotEmpty() || !available) return
        val file = File(context.noBackupFilesDir, "history_codec_key_v1")
        key = runCatching {
            val existing = runCatching {
                android.util.Base64.decode(file.readText(), android.util.Base64.NO_WRAP).also { check(it.size == 32) }
            }.getOrNull()
            existing ?: ByteArray(32).also { bytes ->
                java.security.SecureRandom().nextBytes(bytes)
                AtomicFileStore.writeText(file, android.util.Base64.encodeToString(bytes, android.util.Base64.NO_WRAP))
            }
        }.getOrDefault(ByteArray(0))
        // Missing/unreadable keys use full decoding and original digest checks.
        // They never discard histories or make a cached proof authoritative.
    }

    fun seal(raw: String, prefix: String, digest: String, envelope: String): String? =
        if (!available || key.size != 32) null else runCatching {
            nativeSeal(raw, prefix, digest, envelope, APP_DATA_SCHEMA_VERSION, key)
        }.getOrNull()

    fun decode(packed: String): String? = if (!available) null else runCatching {
        nativeDecode(packed, APP_DATA_SCHEMA_VERSION, key)
    }.getOrNull()

    // Native plan is inert until the production row/backup adapter is ready.
    // It authorizes a plan only, not replacement of an existing history row.
    fun historyChunkPlan(raw: ByteArray, prefix: String, expected: String, envelope: String): ByteArray? =
        if (!available) null else runCatching {
            nativeHistoryChunkPlan(raw, prefix, expected, envelope, APP_DATA_SCHEMA_VERSION)
        }.getOrNull()

    // Production transaction adapter for the first migration stage. Do not call
    // from the live migration queue until every reader, backup and privacy
    // path can interpret chunk manifests. The original row remains untouched.
    // Bound this first stage to ordinary rows so manifest reads fit CursorWindow.
    fun stageHistoryChunks(database: SQLiteDatabase, workspaceKey: String, historyId: Long,
        raw: ByteArray, prefix: String, expected: String, envelope: String) {
        check(database.inTransaction()) { "History chunks require a pinned write transaction." }
        require(workspaceKey.isNotEmpty() && historyId > 0L && raw.size in 1..2097152)
        // The native verifier validates the original row digest and envelope.
        // Bind the provided prefix to this exact workspace and row before staging.
        val fields = prefix.split('\u0000')
        require(fields.size == 9 && fields[1] == "snapshot_history" &&
            fields[2] == historyId.toString() && fields[3] == workspaceKey)
        val plan = checkNotNull(historyChunkPlan(raw, prefix, expected, envelope))
        check(plan.size >= 40)
        val buffer = java.nio.ByteBuffer.wrap(plan).order(java.nio.ByteOrder.LITTLE_ENDIAN)
        check(buffer.int == raw.size)
        val manifestDigest = ByteArray(32).also { buffer.get(it) }
        val count = buffer.int
        check(count in 1..8192 && buffer.remaining() == count * 34)
        // All DDL and writes participate in the caller's transaction. Any
        // exception MUST abort that transaction; never catch and publish.
        database.execSQL("CREATE TABLE IF NOT EXISTS history_chunk_payload (workspace_key TEXT NOT NULL, digest BLOB NOT NULL CHECK(length(digest)=32), payload BLOB NOT NULL CHECK(length(payload) BETWEEN 1 AND 2048), PRIMARY KEY(workspace_key,digest)) WITHOUT ROWID")
        database.execSQL("CREATE TABLE IF NOT EXISTS history_chunk_manifest (workspace_key TEXT NOT NULL, history_id INTEGER NOT NULL, raw_bytes INTEGER NOT NULL CHECK(raw_bytes BETWEEN 1 AND 134217728), raw_digest BLOB NOT NULL CHECK(length(raw_digest)=32), ordered_ids BLOB NOT NULL CHECK(length(ordered_ids)>0 AND length(ordered_ids)%32=0), PRIMARY KEY(workspace_key,history_id)) WITHOUT ROWID")
        // The source row must still exist in the exact workspace and retain
        // its original metadata. No other row can authorize this manifest.
        database.rawQuery("SELECT schema_version,revision,item_count,created_at_epoch_millis,sha256,envelope_sha256,app_data_json FROM snapshot_history WHERE id=? AND workspace_key=? AND length(CAST(app_data_json AS BLOB))<=4194304",
            arrayOf(historyId.toString(), workspaceKey)).use { cursor ->
            if (cursor is android.database.sqlite.SQLiteCursor && android.os.Build.VERSION.SDK_INT >= 28)
                cursor.window = android.database.CursorWindow("history-stage-source", 8L * 1024 * 1024)
            check(cursor.moveToFirst())
            check(cursor.getInt(0).toString() == fields[4] &&
                cursor.getLong(1).toString() == fields[5] &&
                cursor.getInt(2).toString() == fields[6] &&
                cursor.getLong(3).toString() == fields[7] &&
                cursor.getString(4) == expected && cursor.getString(5) == envelope)
            // Metadata alone cannot authorize staging if the persisted payload
            // changed or was damaged. Compare the actual canonical source bytes.
            val persisted = SnapshotPayload.decode(cursor.getString(6))
            check(persisted.toByteArray(Charsets.UTF_8).contentEquals(raw)) {
                "History source payload differs from authenticated staging input."
            }
        }
        val orderedIds = ByteArray(count * 32)
        var offset = 0
        for (i in 0 until count) {
            val size = buffer.short.toInt() and 65535
            check(size in 1..2048 && size <= raw.size - offset)
            val digest = ByteArray(32).also { buffer.get(it) }
            digest.copyInto(orderedIds, i * 32)
            val payload = raw.copyOfRange(offset, offset + size)
            database.insertWithOnConflict("history_chunk_payload", null, ContentValues().apply {
                put("workspace_key", workspaceKey)
                put("digest", digest)
                put("payload", payload)
            }, SQLiteDatabase.CONFLICT_IGNORE)
            // A duplicate digest is not proof: compare actual bytes before reuse.
            val hex = digest.joinToString("") { "%02x".format(it.toInt() and 255) }
            database.rawQuery("SELECT payload FROM history_chunk_payload WHERE workspace_key=? AND digest=X'$hex' AND length(payload) BETWEEN 1 AND 2048",
                arrayOf(workspaceKey)).use { cursor ->
                check(cursor.moveToFirst() && cursor.getBlob(0).contentEquals(payload))
            }
            offset += size
        }
        check(offset == raw.size && !buffer.hasRemaining())
        database.insertOrThrow("history_chunk_manifest", null, ContentValues().apply {
            put("workspace_key", workspaceKey)
            put("history_id", historyId)
            put("raw_bytes", raw.size)
            put("raw_digest", manifestDigest)
            put("ordered_ids", orderedIds)
        })
        // Recover the stored manifest, not the plan in memory. Full native
        // authentication and exact byte comparison precede any future publication.
        val restored = readPersistedHistoryChunks(database, historyId)
        check(restored.contentEquals(raw)) { "History chunk readback differs from original." }
    }

    // The persisted row owns the account and independent digest/envelope.
    // Staging readback and snapshot cursors use the same pinned reader.
    // Marker publication remains disabled until all consumers are compatible.
    fun readPersistedHistoryChunks(database: SQLiteDatabase, historyId: Long): ByteArray {
        check(database.inTransaction()) { "History manifest requires a pinned SQLite transaction." }
        require(historyId > 0L)
        val identity = database.rawQuery(
            "SELECT workspace_key,schema_version,revision,item_count,created_at_epoch_millis,sha256,envelope_sha256 FROM snapshot_history WHERE id=?",
            arrayOf(historyId.toString())
        ).use { cursor ->
            check(cursor.moveToFirst()) { "History manifest source row missing." }
            val owner = checkNotNull(cursor.getString(0))
            check(owner.isNotEmpty())
            val prefix = listOf("gridtimer-snapshot-envelope-v1", "snapshot_history",
                historyId.toString(), owner, cursor.getInt(1).toString(),
                cursor.getLong(2).toString(), cursor.getInt(3).toString(),
                cursor.getLong(4).toString()).joinToString("\u0000", postfix = "\u0000")
            Triple(prefix, checkNotNull(cursor.getString(5)), checkNotNull(cursor.getString(6))) to owner
        }
        val (proof, owner) = identity
        val (prefix, expected, envelope) = proof
        check(expected.isNotEmpty() && envelope.isNotEmpty())
        // Only the bounded staging format is supported here.
        return database.rawQuery(
            "SELECT raw_bytes,raw_digest,ordered_ids FROM history_chunk_manifest WHERE workspace_key=? AND history_id=? AND raw_bytes BETWEEN 1 AND 2097152 AND length(ordered_ids) BETWEEN 32 AND 262144 AND length(ordered_ids)%32=0 AND length(raw_digest)=32",
            arrayOf(owner, historyId.toString())
        ).use { cursor ->
            check(cursor.moveToFirst()) { "History manifest missing or outside supported bounds." }
            checkNotNull(restoreHistoryChunks(database, owner, cursor.getInt(0),
                cursor.getBlob(1), cursor.getBlob(2), prefix, expected, envelope)) {
                "History manifest could not be authenticated."
            }
        }
    }

    // The recovery endpoint is usable only on the caller's pinned Android
    // transaction. The native verifier authenticates the manifest and every
    // returned chunk against the original row digest and envelope.
    private fun interface HistoryChunkReader {
        fun readChunk(workspaceKey: String, digest: ByteArray): ByteArray?
    }

    fun restoreHistoryChunks(database: SQLiteDatabase, workspaceKey: String,
        rawBytes: Int, manifestDigest: ByteArray, orderedIds: ByteArray,
        prefix: String, expected: String, envelope: String): ByteArray? {
        if (!available || !database.inTransaction()) return null
        if (rawBytes !in 1..134217728 || manifestDigest.size != 32 ||
            orderedIds.isEmpty() || orderedIds.size > 16777216 || orderedIds.size % 32 != 0) return null
        val reader = HistoryChunkReader { owner, digest ->
            if (owner != workspaceKey || digest.size != 32 || !database.inTransaction()) {
                null
            } else {
                // SQL arguments bind the owner. The only interpolated value is
                // exactly 64 hexadecimal characters generated from native bytes.
                val hex = digest.joinToString("") { "%02x".format(it.toInt() and 255) }
                database.rawQuery(
                    "SELECT payload FROM history_chunk_payload WHERE workspace_key = ? AND digest = X'$hex' AND length(payload) BETWEEN 1 AND 2048",
                    arrayOf(workspaceKey)
                ).use { cursor ->
                    if (cursor.moveToFirst()) cursor.getBlob(0) else null
                }
            }
        }
        return runCatching {
            nativeRestoreHistoryChunks(reader, rawBytes, manifestDigest, orderedIds,
                prefix, expected, envelope, APP_DATA_SCHEMA_VERSION)
        }.getOrNull()
    }

    @JvmStatic private external fun nativeRestoreHistoryChunks(reader: HistoryChunkReader, rawBytes: Int,
        manifestDigest: ByteArray, orderedIds: ByteArray, prefix: String, expected: String,
        envelope: String, supported: Int): ByteArray?

    @JvmStatic private external fun nativeHistoryChunkPlan(raw: ByteArray, prefix: String, expected: String, envelope: String, supported: Int): ByteArray?
    @JvmStatic private external fun nativeSeal(raw: String, prefix: String, expected: String, envelope: String, supported: Int, key: ByteArray): String?
    @JvmStatic private external fun nativeDecode(packed: String, supported: Int, key: ByteArray): String?
    @JvmStatic private external fun nativeVerifyPacked(raw: ByteArray, length: Int, prefix: String, expected: String, envelope: String, supported: Int, key: ByteArray): Boolean
"####;

const PAYLOAD: &str = r####"

internal object SnapshotPayload {
    fun isPacked(raw: String): Boolean = raw.startsWith("!gridtimer-history-v1:")
    const val CHUNK_MARKER = "!gridtimer-history-chunks-v1"
    private val chunkMarkerBytes = CHUNK_MARKER.toByteArray(Charsets.UTF_8)
    fun isChunkMarker(raw: ByteArray): Boolean = raw.contentEquals(chunkMarkerBytes)
    fun decode(raw: String): String {
        check(raw != CHUNK_MARKER) { "Chunk history requires its pinned database reader." }
        return if (!isPacked(raw)) raw else
            checkNotNull(NativeSnapshotVerifier.decode(raw)) { "History payload cannot be verified; original bytes retained" }
    }
}
"####;
