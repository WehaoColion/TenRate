// 3.0.3.151 - 在同一笔只读步骤内复用旧历史分块查询。
// 3.0.3.150 - 保存、读取、整理和导出统一使用经验证的共享片段。
// 3.0.3.149 - 经旧格式原有校验压缩历史原文，保留空封套和摘要。
// 3.0.3.147 - 大工作区历史直接分块，事务内逐字节复核
// v3.0.2.101 - Persist bounded per-workspace old-key resealing progress.
// v3.0.2.100 - Single owner of verified deferred history packing.
// v3.0.2.91 - Share pinned persisted-manifest recovery with the Android snapshot cursor.
// v3.0.2.90 - Verify the persisted source payload in the pinned SQLite transaction before staging.
// v3.0.2.89 - Stage authenticated chunks and manifest in the pinned Android SQLite transaction; no marker publication.
// v3.0.2.83 - Bind authenticated native chunk recovery to a pinned workspace SQLite reader.
// v3.0.2.64 - Expose bounded authenticated native chunk plan for the Android database adapter.
// v3.0.2.49 - Avoid redundant raw history allocation during bounded lossless packing.
// v3.0.2.24 - Retain single-row deferred compaction contract of downstream sourcegen.
// v3.0.2.15 - Defer large history compression, retaining the canonical authenticated row.
// v2.22.49.8 - Authenticate compact canonical history without expanding it at launch.
#[path = "android_history_chunk_schema.rs"]
mod chunk_schema;
#[path = "android_history_blocks.rs"]
mod blocks;

const DATABASE: &str = "com/ofairyo/gridtimer/data/AppStateDatabase.kt";

fn replace(source: &mut String, old: &str, new: &str) -> Result<(), String> {
    if source.matches(old).count() != 1 {
        return Err(format!("history storage anchor is not unique: {old}"));
    }
    *source = source.replacen(old, new, 1);
    Ok(())
}

pub fn render(path: &str, base: &str) -> Result<String, String> {
    let mut source = base.to_owned();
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
    // Add the encoding column before copying history, including backups from
    // older releases which marked compressed rows as raw. Diagnostics and
    // older Android versions can then read the backup without a chunk store.
    let start = source.find("                    INSERT INTO app_state_backup.snapshot_history (")
        .ok_or("missing attached history copy")?;
    let end = start + source[start..].find("FROM main.snapshot_history")
        .ok_or("missing attached history source")? + "FROM main.snapshot_history".len();
    source.replace_range(start..end, COPY_BACKUP_HISTORY);
    replace(&mut source, "                database.execSQL(\n                    \"\"\"\n                    INSERT INTO app_state_backup.current_snapshot",
        "                database.execSQL(\"ALTER TABLE app_state_backup.snapshot_history ADD COLUMN storage_encoding INTEGER NOT NULL DEFAULT 0\")\n                database.execSQL(\n                    \"\"\"\n                    INSERT INTO app_state_backup.current_snapshot")?;
    replace(&mut source, "    private fun copyDatabaseToAttachedBackup(temporary: File) {",
        &format!("{PORTABLE_HISTORY}    private fun copyDatabaseToAttachedBackup(temporary: File) {{"))?;
    replace(&mut source, "                database.execSQL(\"PRAGMA app_state_backup.user_version=$DATABASE_VERSION\")",
        "                materializeBackupHistory(database)\n                database.execSQL(\"CREATE INDEX app_state_backup.history_encoding_queue ON snapshot_history(workspace_key, storage_encoding, id)\")\n                database.execSQL(\"CREATE TABLE app_state_backup.history_codec_key_state (id INTEGER PRIMARY KEY, key_id TEXT NOT NULL)\")\n                database.execSQL(\"PRAGMA app_state_backup.user_version=$DATABASE_VERSION\")")?;
    replace(&mut source, "    private val snapshotReadWindow = ThreadLocal<SnapshotVerificationWindow>()",
        &format!("{}\n    private val snapshotReadWindow = ThreadLocal<SnapshotVerificationWindow>()", MIGRATION.replace("__REKEY_SCHEMA__", REKEY_SCHEMA).replace("__REKEY_LOAD__", REKEY_LOAD).replace("__REKEY_STORE__", REKEY_STORE).replace("__REKEY_NEXT__", REKEY_NEXT)))?;
    // Allocate the row identity without temporarily storing the entire raw
    // payload. The enclosing transaction must replace the placeholder with
    // the original bytes or their authenticated packed representation.
    let history_insert = source.find("val historyId = database.insertOrThrow(")
        .ok_or("missing history insert")?;
    let history_end = history_insert + source[history_insert..].find("val historyEnvelope =")
        .ok_or("missing history envelope")?;
    let mut insert = source[history_insert..history_end].to_owned();
    replace(&mut insert, "appDataJson = current.appDataJson,",
        "appDataJson = \"\",")?;
    source.replace_range(history_insert..history_end, &insert);
    replace(&mut source,
        "                val historyUpdated = database.update(",
        ROTATION_PREPARE)?;
    replace(&mut source,
        "ContentValues().apply { put(\"envelope_sha256\", historyEnvelope) }",
        ROTATION_VALUES)?;
    replace(&mut source,
        "                check(historyUpdated == 1) { \"Could not seal the history snapshot envelope.\" }",
        ROTATION_FINISH)?;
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
    replace(&mut source, "val raw = storedHistoryJson",
        "val raw = SnapshotPayload.decode(storedHistoryJson)")?;
    replace(&mut source, "val raw = getString(getColumnIndexOrThrow(\"app_data_json\")) ?: return null",
        "val raw = SnapshotPayload.decode(getString(getColumnIndexOrThrow(\"app_data_json\")) ?: return null)")?;
    replace(
        &mut source,
        "private object NativeSnapshotVerifier {",
        &format!("private object NativeSnapshotVerifier {{\n{}\n{}\n{BRIDGE}", chunk_schema::android_installer(), blocks::database_adapter()),
    )?;
    replace(&mut source, "nativeVerify(raw, length, prefix, digest, envelope, schema)",
        "if (raw.isNotEmpty() && raw[0] == 33.toByte()) nativeVerifyPacked(raw, length, prefix, digest, envelope, schema, key)\n            else nativeVerify(raw, length, prefix, digest, envelope, schema)")?;
    replace(
        &mut source,
        "    private val databaseFile = context.applicationContext.getDatabasePath(DATABASE_NAME)",
        "    private val maintenanceContext = context.applicationContext\n    private val databaseFile = context.applicationContext.getDatabasePath(DATABASE_NAME)",
    )?;
    source.push_str(PAYLOAD);
    Ok(source)
}

// Never insert the full packed snapshot just to shrink it in-place: it
// splits SQLite pages on every edit. The original current row is pinned and
// still authoritative until either representation is finalized and committed.
const ROTATION_PREPARE: &str = r#"                val largeSource = if (current.appDataJson.length in 43691..33554432)
                    current.appDataJson.toByteArray(Charsets.UTF_8) else null
                val wideBytes = largeSource?.size ?: 0
                val blockHistory = largeSource != null && wideBytes in 131072..33554432 &&
                    NativeSnapshotVerifier.publishBlocks(database, workspaceKey, historyId, largeSource,
                        historyPrefix(historyId.toString(), workspaceKey, current.schemaVersion, current.revision,
                            current.itemCount, now), currentDigest, historyEnvelope, 0, rotating = true)
                val sharedHistory = blockHistory || (wideBytes in 2097153..12582912 && manualLargeRawFitsHeap(wideBytes.toLong()) &&
                    NativeSnapshotVerifier.publishHistoryChunks(database, workspaceKey, historyId, "",
                        current.appDataJson, historyPrefix(historyId.toString(), workspaceKey, current.schemaVersion,
                            current.revision, current.itemCount, now), currentDigest, historyEnvelope, rotating = true))
                val packedHistory = if (!sharedHistory && current.appDataJson.length <= 33_554_432)
                    packHistory(current.appDataJson, historyId.toString(), workspaceKey, current.schemaVersion,
                        current.revision, current.itemCount, now, currentDigest, historyEnvelope)
                else null
                val smallHistory = packedHistory != null && SnapshotPayload.isPacked(packedHistory) &&
                    packedHistory.length >= 2048 && current.appDataJson.length in 4096..16383
                val historyUpdated = if (sharedHistory) 1 else database.update("#;

const ROTATION_VALUES: &str = r#"ContentValues().apply {
                        put("envelope_sha256", historyEnvelope)
                        if (packedHistory == null) {
                            put("app_data_json", current.appDataJson)
                            put("storage_encoding", 0)
                            android.util.Log.i("NoteSaveLatency", "phase=history_pack_deferred")
                        } else if (!smallHistory) {
                            put("app_data_json", packedHistory)
                            put("storage_encoding", if (SnapshotPayload.isPacked(packedHistory)) 1 else 0)
                        }
                    }"#;

const ROTATION_FINISH: &str = r#"                check(historyUpdated == 1) { "Could not seal the history snapshot envelope." }
                if (smallHistory && !NativeSnapshotVerifier.publishHistoryChunks(database, workspaceKey, historyId,
                        "", current.appDataJson, historyPrefix(historyId.toString(), workspaceKey,
                            current.schemaVersion, current.revision, current.itemCount, now),
                        currentDigest, historyEnvelope, rotating = true)) {
                    check(database.update(HISTORY_TABLE, ContentValues().apply {
                        put("app_data_json", checkNotNull(packedHistory))
                        put("storage_encoding", 1)
                    }, "id=? AND workspace_key=? AND app_data_json='' AND sha256=? AND envelope_sha256=?",
                        arrayOf(historyId.toString(), workspaceKey, currentDigest, historyEnvelope)) == 1) {
                        "Could not finalize the retained history row."
                    }
                }"#;

const COPY_BACKUP_HISTORY: &str = r#"                    INSERT INTO app_state_backup.snapshot_history (
                        id, workspace_key, schema_version, revision, item_count,
                        app_data_json, sha256, envelope_sha256, created_at_epoch_millis, storage_encoding
                    )
                    SELECT id, workspace_key, schema_version, revision, item_count,
                        app_data_json, sha256, envelope_sha256, created_at_epoch_millis,
                        CASE WHEN app_data_json GLOB '!gridtimer-history-v1:*' THEN 1 ELSE 0 END
                    FROM main.snapshot_history"#;

// Read only stable main-database cursors while updating the attached copy.
// Every source row is already present. A missing or corrupt manifest cannot
// silently omit a row: the backup verifier rejects an unresolved marker.
const PORTABLE_HISTORY: &str = r#"    private fun materializeBackupHistory(database: SQLiteDatabase) {
        check(database.inTransaction())
        database.rawQuery(
            "SELECT h.id,h.workspace_key,h.schema_version,h.revision,h.item_count,h.created_at_epoch_millis,h.sha256,h.envelope_sha256,h.app_data_json " +
                "FROM main.snapshot_history h WHERE h.app_data_json IN (?,?)",
            arrayOf(SnapshotPayload.CHUNK_MARKER, SnapshotPayload.BLOCK_MARKER)
        ).use { cursor ->
            while (cursor.moveToNext()) {
                val id = cursor.getLong(0)
                val owner = cursor.getString(1)
                val raw = NativeSnapshotVerifier.readPersistedHistoryChunks(database, id).toString(Charsets.UTF_8)
                val portable = packHistory(raw, id.toString(), owner, cursor.getInt(2), cursor.getLong(3),
                    cursor.getInt(4), cursor.getLong(5), cursor.getString(6), cursor.getString(7))
                check(database.update("app_state_backup.snapshot_history", ContentValues().apply {
                    put("app_data_json", portable)
                    put("storage_encoding", if (SnapshotPayload.isPacked(portable)) 1 else 0)
                }, "id=? AND workspace_key=? AND app_data_json=?",
                    arrayOf(id.toString(), owner, cursor.getString(8))) == 1) {
                    "Archived history row changed during its verified backup."
                }
            }
        }
    }

"#;

const REKEY_SCHEMA: &str = "CREATE TABLE IF NOT EXISTS history_codec_workspace_progress (workspace_hash TEXT PRIMARY KEY NOT NULL, key_id TEXT NOT NULL, after_id INTEGER NOT NULL CHECK(after_id >= -1))";
const REKEY_LOAD: &str = "SELECT after_id FROM history_codec_workspace_progress WHERE workspace_hash = ? AND key_id = ?";
const REKEY_STORE: &str = "INSERT OR REPLACE INTO history_codec_workspace_progress(workspace_hash, key_id, after_id) VALUES(?, ?, ?)";
const REKEY_NEXT: &str = "SELECT id FROM $HISTORY_TABLE INDEXED BY history_encoding_queue WHERE workspace_key = ? AND storage_encoding = 1 AND id > ? ORDER BY id LIMIT 1";

const MIGRATION: &str = r####"
    private fun historyPrefix(id: String, owner: String, schema: Int, revision: Long, count: Int, time: Long): String =
        listOf("gridtimer-snapshot-envelope-v1", HISTORY_TABLE, id, owner, schema.toString(),
            revision.toString(), count.toString(), time.toString()).joinToString("\u0000", postfix = "\u0000")

    private fun packHistory(raw: String, id: String, owner: String, schema: Int, revision: Long,
        count: Int, time: Long, digest: String, envelope: String): String =
        NativeSnapshotVerifier.seal(raw, historyPrefix(id, owner, schema, revision, count, time), digest, envelope) ?: raw

    // Sole owner of the deferred history packing contract. The repository
    // admits one row under its verified writer transaction; callers advance
    // their workspace cursor only after that transaction commits.
    @Synchronized
    fun compactHistoryBatch(workspaceKey: String, afterId: Long): Long? {
        if (!NativeSnapshotVerifier.available || NativeSnapshotVerifier.key.size != 32) return null
        val database = writableDatabase
        check(database.inTransaction())
        val keyId = sha256(android.util.Base64.encodeToString(NativeSnapshotVerifier.key, android.util.Base64.NO_WRAP))
        // The encoding flag is a queue hint, not proof of key authenticity.
        // Native verification falls back to the original digest/envelope checks
        // for old-key packed rows. Never reset the entire history table.
        database.execSQL("__REKEY_SCHEMA__")
        val workspaceHash = sha256(workspaceKey)
        val savedAfter = database.rawQuery("__REKEY_LOAD__",
            arrayOf(workspaceHash, keyId)).use { cursor ->
            if (cursor.moveToFirst()) cursor.getLong(0) else null
        }
        // Upgrade from the legacy global queue: a matching key already
        // admitted packed rows, so do not unnecessarily reseal them.
        val legacyKey = if (savedAfter == null) database.rawQuery(
            "SELECT key_id FROM history_codec_key_state WHERE id = 1", null
        ).use { if (it.moveToFirst()) it.getString(0) else null } else null
        val rekeyAfter = savedAfter ?: if (legacyKey == keyId) -1L else 0L
        fun saveRekeyProgress(value: Long) {
            database.execSQL("__REKEY_STORE__", arrayOf(workspaceHash, keyId, value))
        }
        // Prefer ordinary deferred raw rows. Once this queue is exhausted,
        // visit one previously packed row with the persisted per-owner cursor.
        val rawId = database.rawQuery("SELECT id FROM $HISTORY_TABLE INDEXED BY history_encoding_queue WHERE workspace_key = ? AND storage_encoding = 0 AND id > ? ORDER BY id LIMIT 1",
            arrayOf(workspaceKey, afterId.toString())).use { cursor ->
            if (cursor.moveToFirst()) cursor.getLong(0) else null
        }
        val rekey = rawId == null && rekeyAfter >= 0L
        val id = if (rekey) database.rawQuery("__REKEY_NEXT__",
            arrayOf(workspaceKey, rekeyAfter.toString())).use { cursor ->
            if (cursor.moveToFirst()) cursor.getLong(0) else null
        } else rawId
        if (id == null) {
            if (rekey || savedAfter == null) saveRekeyProgress(-1L)
            return null
        }
        compactHistoryRow(database, workspaceKey, id, manual = false)
        // Checkpoint and payload update share the caller's pinned transaction.
        // Failed/unsupported rows remain unchanged and still require verification.
        if (rekey) {
            saveRekeyProgress(id)
            return afterId
        }
        return id
    }

    private fun manualLargeRawFitsHeap(rawBytes: Long): Boolean {
        val runtime = Runtime.getRuntime()
        val javaHeadroom = runtime.maxMemory() - (runtime.totalMemory() - runtime.freeMemory())
        val activity = maintenanceContext.getSystemService(android.app.ActivityManager::class.java)
            ?: return false
        val memory = android.app.ActivityManager.MemoryInfo()
        activity.getMemoryInfo(memory)
        val reserve = 64L * 1024L * 1024L + 8L * rawBytes
        return !memory.lowMemory && memory.availMem >= reserve && javaHeadroom >= reserve
    }

    private fun compactHistoryRow(database: SQLiteDatabase, workspaceKey: String, id: Long, manual: Boolean,
        onSaving: ((Long) -> Unit)? = null, shareOnly: Boolean = false): Boolean {
        check(database.inTransaction())
        val filter = if (manual) "id = ? AND workspace_key = ? AND length(CAST(app_data_json AS BLOB)) <= 33554432"
            else "id = ? AND workspace_key = ?"
        val columns = if (manual) HISTORY_QUERY_COLUMNS + arrayOf(
            "storage_encoding", "typeof(app_data_json) AS payload_type",
            "length(CAST(app_data_json AS BLOB)) AS stored_bytes"
        ) else HISTORY_QUERY_COLUMNS
        return database.querySnapshotRows(HISTORY_TABLE, columns, filter,
            arrayOf(id.toString(), workspaceKey), null, null, null, "1").use { cursor ->
            if (!cursor.moveToFirst()) return@use false
            val measuredBytes = if (manual) cursor.getLong(cursor.getColumnIndexOrThrow("stored_bytes")) else 0L
            if (manual && !shareOnly) {
                val originalEncoding = cursor.getInt(cursor.getColumnIndexOrThrow("storage_encoding"))
                if (originalEncoding !in 0..2) return@use false
                val oldDigest = cursor.getString(cursor.getColumnIndexOrThrow("sha256"))
                val oldEnvelope = cursor.getString(cursor.getColumnIndexOrThrow("envelope_sha256"))
                val legacyBlocks = originalEncoding == 2
                val eligible = when {
                    legacyBlocks -> database.rawQuery(
                        "SELECT raw_bytes FROM history_chunk_manifest WHERE workspace_key=? AND history_id=?",
                        arrayOf(workspaceKey, id.toString())
                    ).use { manifest -> manifest.moveToFirst() && manifest.getLong(0) in 131072L..12582912L }
                    originalEncoding == 1 -> measuredBytes >= 4096L
                    else -> measuredBytes >= 131072L
                }
                if (eligible && oldDigest.length == 64 && oldEnvelope.length == 64) {
                    val oldPrefix = historyPrefix(id.toString(), workspaceKey,
                        cursor.getInt(cursor.getColumnIndexOrThrow("schema_version")),
                        cursor.getLong(cursor.getColumnIndexOrThrow("revision")),
                        cursor.getInt(cursor.getColumnIndexOrThrow("item_count")),
                        cursor.getLong(cursor.getColumnIndexOrThrow("created_at_epoch_millis")))
                    val original = cursor.getBlob(cursor.getColumnIndexOrThrow("app_data_json")) ?: return@use false
                    if (NativeSnapshotVerifier.publishBlocks(database, workspaceKey, id, original,
                            oldPrefix, oldDigest, oldEnvelope, originalEncoding, rotating = false)) return@use true
                }
                // A v11 manifest is either staged atomically above or left intact.
                if (legacyBlocks || measuredBytes > 12582912L) return@use false
            }
            val largeRaw = manual && measuredBytes > 2L * 1024L * 1024L &&
                cursor.getInt(cursor.getColumnIndexOrThrow("storage_encoding")) == 0
            if (manual && measuredBytes > 2L * 1024L * 1024L && !manualLargeRawFitsHeap(measuredBytes))
                throw StorageMaintenanceInsufficientMemory()
            val digest = cursor.getString(cursor.getColumnIndexOrThrow("sha256"))
            val envelope = cursor.getString(cursor.getColumnIndexOrThrow("envelope_sha256"))
            val legacyRaw = manual && envelope.isEmpty() &&
                (canPackLegacyHistory(cursor.getInt(cursor.getColumnIndexOrThrow("storage_encoding")),
                    cursor.getString(cursor.getColumnIndexOrThrow("payload_type")), measuredBytes, digest, envelope) ||
                    (largeRaw && measuredBytes <= 12582912L && digest.length == 64 &&
                        cursor.getString(cursor.getColumnIndexOrThrow("payload_type")) == "text"))
            if (onSaving != null && !legacyRaw && (digest.length != 64 || envelope.length != 64)) return@use false
            val payloadColumn = cursor.getColumnIndexOrThrow("app_data_json")
            val stored = if (legacyRaw) {
                // Only the existing single-row native path accepts v5. It checks
                // the exact bytes, digest and both schema versions before writing.
                val bytes = cursor.getBlob(payloadColumn) ?: return@use false
                if (bytes.size.toLong() != measuredBytes || bytes.firstOrNull() != '{'.code.toByte()) return@use false
                try {
                    Charsets.UTF_8.newDecoder().decode(java.nio.ByteBuffer.wrap(bytes)).toString()
                } catch (_: java.nio.charset.CharacterCodingException) { return@use false }
            } else if (largeRaw) {
                if (measuredBytes > 12L * 1024L * 1024L ||
                    cursor.getInt(cursor.getColumnIndexOrThrow("storage_encoding")) != 0 ||
                    cursor.getString(cursor.getColumnIndexOrThrow("payload_type")) != "text" ||
                    digest.length != 64 || envelope.length != 64) return@use false
                // Do not advance the persistent sweep cursor on a transient memory shortage.
                if (!manualLargeRawFitsHeap(measuredBytes)) throw StorageMaintenanceInsufficientMemory()
                val bytes = cursor.getBlob(payloadColumn) ?: return@use false
                if (bytes.size.toLong() != measuredBytes || bytes.firstOrNull() != '{'.code.toByte()) return@use false
                try {
                    Charsets.UTF_8.newDecoder().decode(java.nio.ByteBuffer.wrap(bytes)).toString()
                } catch (_: java.nio.charset.CharacterCodingException) { return@use false }
            } else cursor.getString(payloadColumn)
            if (shareOnly && !SnapshotPayload.isPacked(stored)) return@use false
            val raw = if (manual && SnapshotPayload.isPacked(stored)) {
                NativeSnapshotVerifier.decode(stored, if (shareOnly) 256 * 1024 else 12 * 1024 * 1024) ?: return@use false
            } else runCatching { SnapshotPayload.decode(stored) }.getOrElse {
                // Do not alter an unreadable row. The original verified
                // read path still applies its recovery/read-only barriers.
                return@use false
            }
            val prefix = historyPrefix(id.toString(), workspaceKey,
                cursor.getInt(cursor.getColumnIndexOrThrow("schema_version")),
                cursor.getLong(cursor.getColumnIndexOrThrow("revision")),
                cursor.getInt(cursor.getColumnIndexOrThrow("item_count")),
                cursor.getLong(cursor.getColumnIndexOrThrow("created_at_epoch_millis")))
            // A large authenticated row shares the same storage and reader as a live rotation.
            if (!legacyRaw && !shareOnly && raw.length in 699051..12582912) {
                val size = raw.toByteArray(Charsets.UTF_8).size
                if (size in 2097153..12582912 && stored.length <= 12582912) {
                    if (!manualLargeRawFitsHeap(size.toLong())) throw StorageMaintenanceInsufficientMemory()
                    if (NativeSnapshotVerifier.publishHistoryChunks(database, workspaceKey, id,
                            stored, raw, prefix, digest, envelope)) {
                        android.util.Log.i("StorageReclaim", "wide_history=shared sourceBytes=$measuredBytes rawBytes=$size")
                        return@use true
                    }
                }
            }
            if (shareOnly && stored.length * 5 < raw.toByteArray(Charsets.UTF_8).size) return@use false
            if (onSaving == null && (manual || !SnapshotPayload.isPacked(stored))) {
                if (!largeRaw && NativeSnapshotVerifier.publishHistoryChunks(database, workspaceKey, id,
                        stored, raw, prefix, digest, envelope)) return@use true
            }
            if (shareOnly) return@use false
            val repacking = manual && SnapshotPayload.isPacked(stored)
            if (repacking && (cursor.getInt(cursor.getColumnIndexOrThrow("storage_encoding")) != 1 ||
                    stored.length !in 1024..2097152 || raw.length > 2097152)) return@use false
            val storedBytes = if (largeRaw || repacking) measuredBytes
                else if (manual) stored.toByteArray(Charsets.UTF_8).size.toLong() else 0L
            if (manual && !largeRaw && storedBytes > 2L * 1024L * 1024L) return@use false
            val packed = (if (repacking) NativeSnapshotVerifier.repackHistory(stored, prefix, digest, envelope)
                else NativeSnapshotVerifier.seal(raw, prefix, digest, envelope)) ?: return@use false
            // The legacy key queue can revisit a densely repacked row. Never
            // replace that frame with a larger fast encoding or churn identical bytes.
            if (!manual && SnapshotPayload.isPacked(stored) &&
                (packed == stored || packed.length > stored.length)) return@use false
            if (manual) {
                if (packed.length.toLong() >= storedBytes ||
                    (largeRaw && storedBytes - packed.length < 4096L)) return@use false
                val available = android.os.StatFs(requireNotNull(databaseFile.parent)).availableBytes
                val writeBytes = if (largeRaw) measuredBytes else packed.length.toLong()
                if (available < 64L * 1024L * 1024L + 8L * writeBytes) throw StorageMaintenanceInsufficientSpace()
            }
            val values = ContentValues().apply {
                put("app_data_json", packed)
                put("storage_encoding", 1)
            }
            val updated = if (largeRaw || legacyRaw) database.update(HISTORY_TABLE, values,
                "id = ? AND workspace_key = ? AND storage_encoding = 0 AND sha256 = ? AND envelope_sha256 = ?",
                arrayOf(id.toString(), workspaceKey, digest, envelope))
            else if (repacking) database.update(HISTORY_TABLE, values,
                "id=? AND workspace_key=? AND storage_encoding=1 AND sha256=? AND envelope_sha256=? AND app_data_json=?",
                arrayOf(id.toString(), workspaceKey, digest, envelope, stored))
            else database.update(HISTORY_TABLE, values, "id = ? AND workspace_key = ?", arrayOf(id.toString(), workspaceKey))
            check(updated == 1)
            // Use the shared pinned payload reader directly; no later generator
            // should rewrite this method based on indentation or SQL text.
            val roundTrip = database.querySnapshotRows(HISTORY_TABLE, arrayOf("app_data_json"),
                "id = ? AND workspace_key = ?", arrayOf(id.toString(), workspaceKey), null, null, null, "1").use {
                check(it.moveToFirst()); it.getString(0)
            }
            check(roundTrip == packed) { "Compressed history write did not round-trip" }
            if (largeRaw || (onSaving != null && !repacking)) check(NativeSnapshotVerifier.decode(checkNotNull(roundTrip), 12 * 1024 * 1024) == raw) {
                "Large history readback did not reproduce the original."
            }
            if (repacking) check(NativeSnapshotVerifier.decode(checkNotNull(roundTrip), 2 * 1024 * 1024) == raw) {
                "Repacked history readback did not reproduce the original."
            }
            onSaving?.invoke(storedBytes - packed.length)
            true
        }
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

    fun repackHistory(stored: String, prefix: String, digest: String, envelope: String): String? =
        if (!available || key.size != 32 || stored.length !in 1024..2097152) null else runCatching {
            nativeRepackHistory(stored, prefix, digest, envelope, APP_DATA_SCHEMA_VERSION, key)
        }.getOrNull()

    fun decode(packed: String, maxRawBytes: Int = Int.MAX_VALUE): String? = if (!available) null else runCatching {
        nativeDecode(packed, APP_DATA_SCHEMA_VERSION, key, maxRawBytes)
    }.getOrNull()

    private fun historyChunkPlan(raw: ByteArray, prefix: String, expected: String, envelope: String): ByteArray? =
        if (!available) null else runCatching {
            nativeHistoryChunkPlan(raw, prefix, expected, envelope, APP_DATA_SCHEMA_VERSION)
        }.getOrNull()

    private fun chunkHex(digest: ByteArray): String {
        val alphabet = "0123456789abcdef"
        return CharArray(digest.size * 2).also { out ->
            digest.forEachIndexed { index, byte ->
                val value = byte.toInt() and 255
                out[2 * index] = alphabet[value ushr 4]
                out[2 * index + 1] = alphabet[value and 15]
            }
        }.concatToString()
    }

    // A digest collision or damaged prior payload must not block an ordinary
    // packed save. This bounded probe never repairs or overwrites an existing
    // chunk. The pinned post-write byte comparison remains mandatory as well.
    private fun reusableHistoryChunks(database: SQLiteDatabase, owner: String,
        plan: java.nio.ByteBuffer, raw: ByteArray): Boolean {
        var offset = 0
        while (plan.hasRemaining()) {
            val size = plan.short.toInt() and 65535
            if (size !in 1..2048 || size > raw.size - offset) return false
            val hex = chunkHex(ByteArray(32).also { plan.get(it) })
            val matches = database.rawQuery(
                "SELECT CASE WHEN length(payload)=CAST(?1 AS INTEGER) THEN payload ELSE NULL END " +
                    "FROM history_chunk_payload WHERE workspace_key=?2 AND digest=X'$hex'",
                arrayOf(size.toString(), owner)
            ).use { cursor ->
                !cursor.moveToFirst() || (!cursor.isNull(0) && cursor.getBlob(0).contentEquals(raw.copyOfRange(offset, offset + size)))
            }
            if (!matches) return false
            offset += size
        }
        return offset == raw.size
    }

    // Publish only a complete, authenticated row in this pinned transaction.
    // Unsealed legacy records and already-small single-row encodings retain
    // their existing read/pack behavior. Storage failures roll back the row.
    fun publishHistoryChunks(database: SQLiteDatabase, workspaceKey: String, historyId: Long,
        stored: String, canonical: String, prefix: String, expected: String, envelope: String,
        rotating: Boolean = false): Boolean {
        check(database.inTransaction())
        if (envelope.length != 64 || canonical.length !in 4096..12582912) return false
        val raw = canonical.toByteArray(Charsets.UTF_8)
        val wide = raw.size in 2097153..12582912
        if (rotating) {
            if (stored.isNotEmpty() || (!wide && raw.size !in 4096..16383)) return false
        } else if (!wide && raw.size !in 16384..2097152) return false
        val payloadTable = if (wide) "history_wide_payload" else "history_chunk_payload"
        val maxPart = if (wide) 61440 else 2048
        require(workspaceKey.isNotEmpty() && historyId > 0L)
        val fields = prefix.split('\u0000')
        require(fields.size == 9 && fields[1] == "snapshot_history" &&
            fields[2] == historyId.toString() && fields[3] == workspaceKey)
        val plan = historyChunkPlan(raw, prefix, expected, envelope) ?: return false
        check(plan.size >= 40)
        // Even with perfect reuse, the manifest has a per-row cost. Keep a
        // packed row when its whole representation is smaller than that cost.
        if (SnapshotPayload.isPacked(stored) && stored.length <= plan.size + 128) return false
        val availableBytes = try {
            android.os.StatFs(requireNotNull(File(database.path).parent)).availableBytes
        } catch (failure: IllegalArgumentException) {
            if (rotating) return false
            throw failure
        }
        if (availableBytes < 64L * 1024L * 1024L + 8L * raw.size) {
            if (rotating) return false
            throw StorageMaintenanceInsufficientSpace()
        }
        val buffer = java.nio.ByteBuffer.wrap(plan).order(java.nio.ByteOrder.LITTLE_ENDIAN)
        check(buffer.int == raw.size)
        val manifestDigest = ByteArray(32).also { buffer.get(it) }
        val count = buffer.int
        check(count in 1..8192 && buffer.remaining() == count * 34)
        // Optional rotation: reject damaged reuse, unexpected pre-existing
        // manifests and missing schema before any staged write. The current
        // owner, revision and exact bytes are still pinned by this transaction.
        if (wide && rotating) {
            // The old current row remains pinned until the new history has passed readback.
            val same = database.querySnapshotRows("current_snapshot", arrayOf("app_data_json"),
                "workspace_key=? AND schema_version=? AND revision=? AND item_count=?",
                arrayOf(workspaceKey, fields[4], fields[5], fields[6]), null, null, null, "1").use {
                it.moveToFirst() && it.getBlob(0).contentEquals(raw)
            }
            if (!same) return false
            check(database.update("snapshot_history", ContentValues().apply {
                put("envelope_sha256", envelope)
            }, "id=? AND workspace_key=? AND sha256=? AND app_data_json=''",
                arrayOf(historyId.toString(), workspaceKey, expected)) == 1)
        }
        if (rotating && !wide) {
            if (count > 10) return false
            val usable = try {
                database.rawQuery("SELECT CAST(app_data_json AS BLOB) FROM current_snapshot " +
                    "WHERE workspace_key=? AND schema_version=? AND revision=? AND item_count=? " +
                    "AND length(CAST(app_data_json AS BLOB))=CAST(? AS INTEGER) " +
                    "AND (SELECT count(*) FROM sqlite_master WHERE type='trigger' AND name IN " +
                    "('history_manifest_index','history_manifest_release','history_chunk_release','history_chunk_deleted','history_chunk_rewritten'))=5 " +
                    "AND NOT EXISTS (SELECT 1 FROM history_chunk_manifest WHERE workspace_key=? AND history_id=?)",
                    arrayOf(workspaceKey, fields[4], fields[5], fields[6], raw.size.toString(),
                        workspaceKey, historyId.toString())).use { cursor ->
                    cursor.moveToFirst() && cursor.getBlob(0).contentEquals(raw)
                } && reusableHistoryChunks(database, workspaceKey, buffer.duplicate().order(java.nio.ByteOrder.LITTLE_ENDIAN), raw)
            } catch (_: android.database.sqlite.SQLiteException) { false }
            if (!usable) return false
        }
        // The source row must still exist in the exact workspace and retain
        // its original metadata. No other row can authorize this manifest.
        database.querySnapshotRows("snapshot_history", arrayOf("schema_version","revision","item_count",
            "created_at_epoch_millis","sha256","envelope_sha256","app_data_json"),
            "id=? AND workspace_key=? AND length(CAST(app_data_json AS BLOB))<=12582912",
            arrayOf(historyId.toString(), workspaceKey), null, null, null, "1").use { cursor ->
            check(cursor.moveToFirst())
            check(cursor.getInt(0).toString() == fields[4] &&
                cursor.getLong(1).toString() == fields[5] &&
                cursor.getInt(2).toString() == fields[6] &&
                cursor.getLong(3).toString() == fields[7] &&
                cursor.getString(4) == expected && cursor.getString(5) == envelope)
            // Metadata alone cannot authorize staging if the persisted payload
            // changed or was damaged. Compare the actual canonical source bytes.
            val persistedRepresentation = cursor.getString(6)
            check(persistedRepresentation == stored) { "History representation changed before compaction." }
            if (!rotating) {
                val persisted = SnapshotPayload.decode(persistedRepresentation)
                check(persisted == canonical || persisted.toByteArray(Charsets.UTF_8).contentEquals(raw)) {
                    "History source payload differs from authenticated staging input."
                }
            }
        }
        // Earlier staging builds may have a manifest beside the still-valid
        // original. Replace just that row's staging in this transaction.
        if (!rotating) database.delete("history_chunk_manifest", "workspace_key=? AND history_id=?",
            arrayOf(workspaceKey, historyId.toString()))
        if (wide) {
            database.execSQL("CREATE TABLE IF NOT EXISTS history_wide_payload (workspace_key TEXT NOT NULL, digest BLOB NOT NULL CHECK(length(digest)=32), payload BLOB NOT NULL CHECK(length(payload) BETWEEN 1 AND 61440), PRIMARY KEY(workspace_key,digest))")
            database.execSQL("CREATE TRIGGER IF NOT EXISTS history_wide_release AFTER DELETE ON history_chunk_reference BEGIN DELETE FROM history_wide_payload WHERE workspace_key=OLD.workspace_key AND digest=OLD.digest AND NOT EXISTS (SELECT 1 FROM history_chunk_reference WHERE workspace_key=OLD.workspace_key AND digest=OLD.digest); END")
        }
        val orderedIds = ByteArray(count * 32)
        var offset = 0
        for (i in 0 until count) {
            val size = buffer.short.toInt() and 65535
            check(size in 1..maxPart && size <= raw.size - offset)
            val digest = ByteArray(32).also { buffer.get(it) }
            digest.copyInto(orderedIds, i * 32)
            val payload = raw.copyOfRange(offset, offset + size)
            database.insertWithOnConflict(payloadTable, null, ContentValues().apply {
                put("workspace_key", workspaceKey)
                put("digest", digest)
                put("payload", payload)
            }, SQLiteDatabase.CONFLICT_IGNORE)
            // A duplicate digest is not proof: compare actual bytes before reuse.
            val hex = chunkHex(digest)
            database.rawQuery("SELECT payload FROM $payloadTable WHERE workspace_key=? AND digest=X'$hex' AND length(payload) BETWEEN 1 AND $maxPart",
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
        check(database.update("snapshot_history", ContentValues().apply {
            put("app_data_json", SnapshotPayload.CHUNK_MARKER)
            put("storage_encoding", 2)
        }, "id=? AND workspace_key=? AND app_data_json=? AND sha256=? AND envelope_sha256=?",
            arrayOf(historyId.toString(), workspaceKey, stored, expected, envelope)) == 1) {
            "Original history changed before marker publication."
        }
        if (wide && rotating) android.util.Log.i("StorageReclaim", "wide_history=direct rawBytes=$offset parts=$count")
        return true
    }

    // The persisted row owns the account and independent digest/envelope.
    // Staging readback and snapshot cursors use the same pinned reader.
    // Recovery derives the proof from the source row in the same transaction.
    fun readPersistedHistoryChunks(database: SQLiteDatabase, historyId: Long): ByteArray {
        check(database.inTransaction()) { "History manifest requires a pinned SQLite transaction." }
        require(historyId > 0L)
        val identity = database.rawQuery(
            "SELECT workspace_key,schema_version,revision,item_count,created_at_epoch_millis,sha256,envelope_sha256,storage_encoding FROM snapshot_history WHERE id=?",
            arrayOf(historyId.toString())
        ).use { cursor ->
            check(cursor.moveToFirst()) { "History manifest source row missing." }
            val owner = checkNotNull(cursor.getString(0))
            check(owner.isNotEmpty())
            val prefix = listOf("gridtimer-snapshot-envelope-v1", "snapshot_history",
                historyId.toString(), owner, cursor.getInt(1).toString(),
                cursor.getLong(2).toString(), cursor.getInt(3).toString(),
                cursor.getLong(4).toString()).joinToString("\u0000", postfix = "\u0000")
            val expected = checkNotNull(cursor.getString(5))
            val envelope = checkNotNull(cursor.getString(6))
            if (cursor.getInt(7) == 3) return readBlocks(database, historyId, owner, prefix, expected, envelope)
            Triple(prefix, expected, envelope) to owner
        }
        val (proof, owner) = identity
        val (prefix, expected, envelope) = proof
        check(expected.isNotEmpty() && envelope.isNotEmpty())
        // Only the bounded staging format is supported here.
        return database.rawQuery(
            "SELECT raw_bytes,raw_digest,ordered_ids FROM history_chunk_manifest WHERE workspace_key=? AND history_id=? AND raw_bytes BETWEEN 1 AND 12582912 AND length(ordered_ids) BETWEEN 32 AND 262144 AND length(ordered_ids)%32=0 AND length(raw_digest)=32",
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
        val payloadTable = if (rawBytes > 2097152) "history_wide_payload" else "history_chunk_payload"
        val maxPart = if (rawBytes > 2097152) 61440 else 2048
        if (android.os.Build.VERSION.SDK_INT >= 35) {
            return restorePinnedChunks(database, workspaceKey, payloadTable, maxPart, rawBytes,
                manifestDigest, orderedIds, prefix, expected, envelope)
        }
        val reader = HistoryChunkReader { owner, digest ->
            if (owner != workspaceKey || digest.size != 32 || !database.inTransaction()) {
                null
            } else {
                // SQL arguments bind the owner. The only interpolated value is
                // exactly 64 hexadecimal characters generated from native bytes.
                val hex = chunkHex(digest)
                database.rawQuery(
                    "SELECT payload FROM $payloadTable WHERE workspace_key = ? AND digest = X'$hex' AND length(payload) BETWEEN 1 AND $maxPart",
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

    // A v11 manifest may own thousands of parts. Keep one compiled lookup
    // for this pinned read. Neither its result nor its bindings escape the
    // head row. The native decoder still proves every digest and the envelope.
    @androidx.annotation.RequiresApi(35)
    private fun restorePinnedChunks(database: SQLiteDatabase, workspaceKey: String,
        table: String, maxPart: Int, rawBytes: Int, manifestDigest: ByteArray, orderedIds: ByteArray,
        prefix: String, expected: String, envelope: String): ByteArray? {
        check(database.inTransaction())
        return database.createRawStatement(
            "SELECT payload FROM $table WHERE workspace_key=? AND digest=? AND length(payload) BETWEEN 1 AND $maxPart"
        ).use { statement ->
            val reader = HistoryChunkReader { owner, digest ->
                if (owner != workspaceKey || digest.size != 32 || !database.inTransaction()) {
                    null
                } else {
                    statement.reset()
                    statement.bindText(1, workspaceKey)
                    statement.bindBlob(2, digest)
                    if (!statement.step()) null else {
                        val size = statement.getColumnLength(0)
                        if (size !in 1..maxPart) null else {
                            val result = ByteArray(size)
                            if (statement.readColumnBlob(0, result, 0, size, 0) == size && !statement.step()) result else null
                        }
                    }
                }
            }
            nativeRestoreHistoryChunks(reader, rawBytes, manifestDigest, orderedIds,
                prefix, expected, envelope, APP_DATA_SCHEMA_VERSION)
        }
    }

    @JvmStatic private external fun nativeRestoreHistoryChunks(reader: HistoryChunkReader, rawBytes: Int,
        manifestDigest: ByteArray, orderedIds: ByteArray, prefix: String, expected: String,
        envelope: String, supported: Int): ByteArray?

    @JvmStatic private external fun nativeHistoryChunkPlan(raw: ByteArray, prefix: String, expected: String, envelope: String, supported: Int): ByteArray?
    @JvmStatic private external fun nativeRepackHistory(stored: String, prefix: String, expected: String, envelope: String, supported: Int, key: ByteArray): String?
    @JvmStatic private external fun nativeSeal(raw: String, prefix: String, expected: String, envelope: String, supported: Int, key: ByteArray): String?
    @JvmStatic private external fun nativeDecode(packed: String, supported: Int, key: ByteArray, maxRawBytes: Int): String?
    @JvmStatic private external fun nativeVerifyPacked(raw: ByteArray, length: Int, prefix: String, expected: String, envelope: String, supported: Int, key: ByteArray): Boolean
"####;

const PAYLOAD: &str = r####"

// This only selects a raw candidate. It never authenticates or promotes a row.
internal fun canPackLegacyHistory(encoding: Int, type: String, bytes: Long, digest: String, envelope: String): Boolean =
    encoding == 0 && type == "text" && bytes in 1L..2097152L && envelope.isEmpty() &&
        digest.length == 64 && digest.all { it in '0'..'9' || it in 'a'..'f' || it in 'A'..'F' }

internal object SnapshotPayload {
    fun isPacked(raw: String): Boolean = raw.startsWith("!gridtimer-history-v1:")
    const val CHUNK_MARKER = "!gridtimer-history-chunks-v1"
    // Both markers are exactly 28 ASCII bytes for the API 35+ stream reader.
    const val BLOCK_MARKER = "!gridtimer-history-blocks-v1"
    private val blockMarkerBytes = BLOCK_MARKER.toByteArray(Charsets.UTF_8)
    private val chunkMarkerBytes = CHUNK_MARKER.toByteArray(Charsets.UTF_8)
    fun isChunkMarker(raw: ByteArray): Boolean = raw.contentEquals(chunkMarkerBytes) || raw.contentEquals(blockMarkerBytes)
    fun decode(raw: String): String {
        check(raw != CHUNK_MARKER && raw != BLOCK_MARKER) { "Chunk history requires its pinned database reader." }
        return if (!isPacked(raw)) raw else
            checkNotNull(NativeSnapshotVerifier.decode(raw)) { "History payload cannot be verified; original bytes retained" }
    }
}
"####;


#[cfg(test)]
mod rekey_queue_tests {
    use super::*;
    use rusqlite::{params, Connection, OptionalExtension};

    #[test]
    fn compaction_keeps_pinned_source_and_independent_readback_before_publish() {
        let publication = BRIDGE
            .split_once("fun publishHistoryChunks(")
            .unwrap()
            .1
            .split_once("fun readPersistedHistoryChunks(")
            .unwrap()
            .0;
        let mut remainder = publication;
        for required in [
            "check(database.inTransaction())",
            "val plan = historyChunkPlan(raw, prefix, expected, envelope)",
            "cursor.getString(4) == expected && cursor.getString(5) == envelope",
            "val persistedRepresentation = cursor.getString(6)",
            "check(persistedRepresentation == stored)",
            "val persisted = SnapshotPayload.decode(persistedRepresentation)",
            "check(persisted == canonical || persisted.toByteArray(Charsets.UTF_8).contentEquals(raw))",
            "database.insertOrThrow(\"history_chunk_manifest\"",
            "val restored = readPersistedHistoryChunks(database, historyId)",
            "check(restored.contentEquals(raw))",
            "put(\"app_data_json\", SnapshotPayload.CHUNK_MARKER)",
        ] {
            remainder = remainder.split_once(required).expect(required).1;
        }
        assert_eq!(publication.matches("cursor.getString(6)").count(), 1);
    }

    #[test]
    fn attached_backup_preserves_all_identities_and_recovers_actual_encoding() {
        let mut db = Connection::open_in_memory().unwrap();
        db.execute_batch("ATTACH DATABASE ':memory:' AS app_state_backup;
            CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY, workspace_key, schema_version, revision,
                item_count, app_data_json, sha256, envelope_sha256, created_at_epoch_millis, storage_encoding);
            CREATE TABLE app_state_backup.snapshot_history AS SELECT * FROM main.snapshot_history WHERE 0;
            INSERT INTO main.snapshot_history VALUES
                (1,'a',15,2,3,'{}','a','b',4,0),
                (2,'b',15,7,9,'!gridtimer-history-v1:actual','c','d',11,0),
                (3,'a',15,8,9,'!gridtimer-history-chunks-v1','e','f',12,2);").unwrap();
        let tx = db.transaction().unwrap();
        tx.execute(COPY_BACKUP_HISTORY, []).unwrap();
        let rows: Vec<(i64, String, i64)> = tx.prepare(
            "SELECT id,app_data_json,storage_encoding FROM app_state_backup.snapshot_history ORDER BY id"
        ).unwrap().query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap().collect::<Result<_, _>>().unwrap();
        assert_eq!(rows, [(1, "{}".into(), 0), (2, "!gridtimer-history-v1:actual".into(), 1),
            (3, "!gridtimer-history-chunks-v1".into(), 0)]);
        // Abort a partial export. Neither the source nor the previous backup
        // is allowed to change if the manifest cannot be recovered.
        tx.rollback().unwrap();
        assert_eq!(db.query_row("SELECT count(*) FROM main.snapshot_history", [], |row| row.get::<_, i64>(0)).unwrap(), 3);
        assert_eq!(db.query_row("SELECT count(*) FROM app_state_backup.snapshot_history", [], |row| row.get::<_, i64>(0)).unwrap(), 0);
    }

    #[test]
    fn old_key_reseal_seek_is_bounded_and_checkpoint_is_transactional() {
        let mut db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY, workspace_key TEXT NOT NULL, storage_encoding INTEGER NOT NULL, payload TEXT NOT NULL);
            CREATE INDEX history_encoding_queue ON snapshot_history(workspace_key, storage_encoding, id);
            WITH RECURSIVE seq(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM seq WHERE n < 500000)
            INSERT INTO snapshot_history SELECT n, CASE WHEN n % 2 = 0 THEN 'a' ELSE 'b' END, 1, 'retained' FROM seq;").unwrap();
        db.execute_batch(REKEY_SCHEMA).unwrap();
        let sql = REKEY_NEXT.replace("$HISTORY_TABLE", "snapshot_history");
        let plan: String = db.query_row(&format!("EXPLAIN QUERY PLAN {sql}"), params!["a", 0], |row| row.get(3)).unwrap();
        assert!(plan.contains("SEARCH") && plan.contains("history_encoding_queue"), "{plan}");
        let next = |db: &Connection, owner: &str, after: i64| db.query_row(&sql, params![owner, after], |row| row.get::<_, i64>(0)).optional().unwrap();
        assert_eq!(next(&db, "a", 0), Some(2));
        assert_eq!(next(&db, "b", 0), Some(1));
        assert_eq!(next(&db, "a", 499998), Some(500000));
        assert_eq!(next(&db, "a", 500000), None);
        {
            let tx = db.transaction().unwrap();
            tx.execute("UPDATE snapshot_history SET payload = 'resealed' WHERE id = 2", []).unwrap();
            tx.execute(REKEY_STORE, params!["a", "key2", 2]).unwrap();
            tx.rollback().unwrap();
        }
        let progress = |db: &Connection, owner: &str, key: &str| db.query_row(REKEY_LOAD, params![owner, key], |row| row.get::<_, i64>(0)).optional().unwrap();
        assert_eq!(progress(&db, "a", "key2"), None);
        assert_eq!(db.query_row("SELECT payload FROM snapshot_history WHERE id=2", [], |r| r.get::<_, String>(0)).unwrap(), "retained");
        {
            let tx = db.transaction().unwrap();
            tx.execute("UPDATE snapshot_history SET payload = 'resealed' WHERE id=2", []).unwrap();
            tx.execute(REKEY_STORE, params!["a", "key2", 2]).unwrap();
            tx.commit().unwrap();
        }
        assert_eq!(progress(&db, "a", "key2"), Some(2));
        assert_eq!(next(&db, "a", 2), Some(4));
        assert_eq!(progress(&db, "b", "key2"), None);
        assert_eq!(progress(&db, "a", "key3"), None);
        assert_eq!(db.query_row("SELECT count(*) FROM snapshot_history WHERE storage_encoding=1", [], |r| r.get::<_, i64>(0)).unwrap(), 500000);
        assert_eq!(db.query_row("SELECT count(*) FROM snapshot_history WHERE payload='resealed'", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
    }
}
