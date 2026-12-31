// 3.0.3.150 - 启用分工作区的共享历史表，继续导出便携副本。
// Build the portable sparse guard before filling its newly created history table.
// v3.0.2.114 - Build a sparse schema rejection index for new migrations; retain existing full indexes.
// v3.0.2.112 - Reject a known future history column before streaming payloads; never grant a receipt.
// v3.0.2.78 - Keep late rejected-history evidence in a bounded restart preflight after burst saves.
// v3.0.2.70 - Bounded recent-history rejection probe without optional header index.
// v3.0.2.67 - Avoid a doomed complete native prepass when an indexed missing digest is already known.
// v3.0.2.44 - Split mandatory local schema protection from optional historical header acceleration.
// v3.0.2.43 - Device-bounded SQLite migration hints; retain mandatory index and integrity gates.
// v3.0.2.36 - Bounded index migration cache and forward history verification.
// v3.0.2.34 - Consolidate historical safety guards without changing authentication.
// v3.0.2.27 - Trace each schema upgrade guard index.
// v3.0.2.14 - Keep full history recovery out of the local write transaction.
// v3.0.2.6 - Flush save diagnostics after SQLite unlock and resume legacy authentication.
// v3.0.2.5 - Make preflight guards index-seeking and expose outer transaction wait.
// v3.0.2.4 - Use a transaction-pinned authenticated current snapshot for ordinary saves.
// v2.23.2.54 - Report native preflight separately from schema and mirror checks.
// v2.23.2.35 - Reuse verified history within the current local-save transaction.
const REPOSITORY: &str = "com/ofairyo/gridtimer/data/TimerRepository.kt";
const DATABASE: &str = "com/ofairyo/gridtimer/data/AppStateDatabase.kt";
// A positive match rejects native prepass only; a miss never grants a receipt.
// Immutable compatibility floor for the v10 sparse index. Never raise this
// when the application schema increases; older rejected rows remain indexed.
const HISTORY_SCHEMA_FLOOR: i32 = 15;
const HISTORY_SCHEMA_PREDICATE: &str = "schema_version IS NULL OR schema_version > 15";
const FUTURE_HISTORY_QUERY: &str = "SELECT 1 FROM snapshot_history INDEXED BY snapshot_history_schema_v9 WHERE workspace_key = ? AND schema_version > 15 AND schema_version > ? LIMIT 1";
const RECENT_MISSING_DIGEST_QUERY: &str = "SELECT id FROM (SELECT id, sha256 FROM snapshot_history INDEXED BY snapshot_history_workspace_time WHERE workspace_key = ? ORDER BY created_at_epoch_millis DESC, id DESC LIMIT 256) WHERE sha256 IS NULL OR sha256 = '' LIMIT 32";

fn replace(source: &mut String, old: &str, new: &str) -> Result<(), String> {
    if source.matches(old).count() != 1 {
        return Err(format!(
            "note persist preflight anchor is not unique: {old}"
        ));
    }
    *source = source.replacen(old, new, 1);
    Ok(())
}

pub fn render(path: &str, base: &str) -> Result<String, String> {
    let mut source = base.to_owned();
    match path {
        REPOSITORY => {
            let start = source
                .find("    private fun futureSchemaVersionOnAnySurface(")
                .ok_or("missing note save schema preflight")?;
            let end = start
                + source[start..]
                    .find("    private fun migrateLegacyStateOnce(")
                    .ok_or("missing note save schema preflight end")?;
            source.replace_range(start..end, SCHEMA_PREFLIGHT);
            replace(&mut source,
                "            is android.database.sqlite.SQLiteFullException -> NoteSaveFailure.STORAGE_FULL",
                "            is LocalSnapshotSchemaException -> NoteSaveFailure.SCHEMA_MISMATCH\n            is LocalSnapshotRecoveryException -> NoteSaveFailure.READ_ONLY_PROTECTION\n            is android.database.sqlite.SQLiteFullException -> NoteSaveFailure.STORAGE_FULL")?;
            // An unchanged, authenticated startup/save stamp can skip preflight
            // entirely. Record this explicitly so the emulator cannot confuse
            // absence of a scan with missing diagnostic data.
            replace(&mut source,
                "                // Preflight and the authoritative write share one primary transaction;",
                REPOSITORY_CACHE_DIAGNOSTIC)?;
            replace(&mut source,
                "val futureSchema = futureSchemaVersionOnAnySurface(workspaceKey)",
                "val futureSchema = futureSchemaVersionOnAnySurface(workspaceKey, diagnostic = ::recordPreflight)")?;
            replace(&mut source,
                "                    check(futureSchema == null) {\n                        \"Refusing to overwrite persisted evidence created by future schema $futureSchema.\"\n                    }",
                "                    if (futureSchema != null) throw LocalSnapshotSchemaException(futureSchema)")?;
            replace(&mut source,
                "                stageFinished(\"snapshot_preflight\")",
                r####"                val preflightMillis = (System.nanoTime() - stageStarted) / 1_000_000L
                if (preflightMillis >= 1_000L) recordPreflight(
                    "notes.local_save.latency", "phase=snapshot_preflight durationMs=$preflightMillis"
                )
                commitStarted = System.nanoTime()"####)?;
            let transaction = source.find("            val committedStamp = stateDatabase.withSnapshotWriteTransaction {")
                .ok_or("missing save transaction for deferred diagnostics")?;
            let transaction_end = transaction + source[transaction..].find("            stageFinished(\"sqlite_commit\")")
                .ok_or("missing end of save transaction for deferred diagnostics")?;
            let transaction_body = source[transaction..transaction_end]
                .strip_prefix("            val committedStamp = stateDatabase.withSnapshotWriteTransaction {\n")
                .and_then(|body| body.strip_suffix("            }\n"))
                .ok_or("unexpected save transaction shape")?;
            let transaction_body: String = transaction_body.lines().map(|line| format!("    {line}\n")).collect();
            source.replace_range(transaction..transaction_end + "            stageFinished(\"sqlite_commit\")\n".len(),
                &format!("{TRACKED_TRANSACTION}{transaction_body}{FLUSH_DIAGNOSTICS}"));
        }
        DATABASE => {
            if source.contains("    fun forEachSnapshot(\n") {
                replace(&mut source,
                    "        skipVerifiedHistory: (() -> Boolean)? = null,\n        action: (StoredStateSnapshot) -> Unit",
                    "        skipVerifiedHistory: (() -> Boolean)? = null,\n        currentOnlyForLocalWrite: Boolean = false,\n        action: (StoredStateSnapshot) -> Unit")?;
                replace(&mut source,
                    "        quarantineDigestMismatches(workspaceKey, includeHistory = !currentOnlyStartup)",
                    "        quarantineDigestMismatches(\n            workspaceKey, includeHistory = !currentOnlyStartup && !currentOnlyForLocalWrite\n        )")?;
                replace(&mut source,
                    "        if (currentOnlyStartup) quarantineDigestMismatches(workspaceKey, includeHistory = true)",
                    "        if (currentOnlyForLocalWrite) return\n        if (currentOnlyStartup) quarantineDigestMismatches(workspaceKey, includeHistory = true)")?;
            }
            // Sourcegen unit tests also render a pre-migration v4 fragment.
            // Full production generation has the v5 history codec already installed.
            if source.contains("const val DATABASE_VERSION = 5") {
            // Migrate existing v5 history storage in place, retaining all payloads.
            replace(&mut source, "const val DATABASE_VERSION = 5", "const val DATABASE_VERSION = 12")?;
            replace(&mut source, "        createHistoryEncodingSchema(database)\n    }\n\n    override fun onUpgrade",
                "        createHistoryEncodingSchema(database)\n        createHistoryGuardIndexes(database)\n        NativeSnapshotVerifier.installHistoryChunkSchema(database)\n        NativeSnapshotVerifier.installBlockSchema(database)\n    }\n\n    override fun onUpgrade")?;
            replace(&mut source, "        if (oldVersion < 5) createHistoryEncodingSchema(database)",
                "        if (oldVersion < 5) createHistoryEncodingSchema(database)\n        if (oldVersion < 9) {\n            createHistoryGuardIndexes(database)\n            database.execSQL(\"DROP INDEX IF EXISTS snapshot_history_schema_guard\")\n            database.execSQL(\"DROP INDEX IF EXISTS snapshot_history_digest_guard\")\n            database.execSQL(\"DROP INDEX IF EXISTS snapshot_history_envelope_guard\")\n        }\n        if (oldVersion < 11) NativeSnapshotVerifier.installHistoryChunkSchema(database)\n        if (oldVersion < 12) NativeSnapshotVerifier.installBlockSchema(database)")?;
            replace(&mut source, "    private fun createHistoryEncodingSchema(database: SQLiteDatabase) {",
                &format!("{}\n    private fun createHistoryEncodingSchema(database: SQLiteDatabase) {{", HISTORY_GUARD_INDEXES.replace("__HISTORY_GUARD_FLAGS__", HISTORY_GUARD_FLAGS).replace("__HISTORY_SCHEMA_COLUMNS__", HISTORY_SCHEMA_COLUMNS).replace("__HISTORY_SCHEMA_PREDICATE__", HISTORY_SCHEMA_PREDICATE).replace("__HISTORY_SCHEMA_FLOOR__", &HISTORY_SCHEMA_FLOOR.to_string())))?;
            // The portable destination is *new* and the copy is transactional. Build the
            // sparse schema guard while its history is empty and let SQLite maintain it
            // on INSERT. Appending it after materialization rereads every wide row.
            // This does NOT allow a pre-existing legacy database to skip its mandatory scan.
            let portable_encoding_column = r#"                database.execSQL("ALTER TABLE app_state_backup.snapshot_history ADD COLUMN storage_encoding INTEGER NOT NULL DEFAULT 0")"#;
            replace(&mut source, portable_encoding_column, &format!(
                "{portable_encoding_column}\n                database.execSQL(historySchemaGuardIndexSql(\"app_state_backup.\"))"
            ))?;
            replace(&mut source,
                "                database.execSQL(\"PRAGMA app_state_backup.user_version=$DATABASE_VERSION\")",
                r####"                // The portable copy contains only v10 raw and single-row encodings.
                database.execSQL("PRAGMA app_state_backup.user_version=10")"####)?;
            // Saves may bypass a legacy row's body, but must NEVER prune
            // unauthenticated history before an explicit recovery/verification.
            replace(&mut source,
                "              AND created_at_epoch_millis < ?\n              AND id NOT IN (",
                "              AND created_at_epoch_millis < ?\n              AND sha256 IS NOT NULL AND sha256 != ''\n              AND envelope_sha256 IS NOT NULL AND envelope_sha256 != ''\n              AND id NOT IN (")?;
            }
            // Startup and save use the same historical metadata safety guard.
            let startup = source.find("    private fun historyRequiresFullStartupScan(")
                .ok_or("missing startup history metadata guard")?;
            let startup_end = startup + source[startup..].find("\n\n    fun <T> withVerifiedWorkspaceReads(")
                .ok_or("missing startup history guard end")?;
            source.replace_range(startup..startup_end,
                "    private fun historyRequiresFullStartupScan(workspaceKey: String): Boolean =\n        historyRequiresFullSaveVerification(workspaceKey) || historyHasUncheckedLegacyRows(workspaceKey)");
            // Recovery writes must precede the stamp, and must force full native
            // verification even when removing the last unsafe header.
            replace(&mut source,
                "if (freshTransaction) {\n                val before = snapshotWriteStamp()",
                "if (freshTransaction) {\n                val quarantinedHistory = quarantineStartupMissingDigests(workspaceKey)\n                val before = snapshotWriteStamp()")?;
            replace(&mut source,
                "val metadataSafe = runCatching { !historyRequiresFullStartupScan(workspaceKey) }",
                "val metadataSafe = !quarantinedHistory && runCatching { !historyRequiresFullStartupScan(workspaceKey) }")?;
            replace(&mut source,
                "verifiedRows = runCatching { verifyNativeSnapshotRows(workspaceKey) }\n                        .onFailure { android.util.Log.w(\"StartupLatency\", \"snapshotStream fallback: ${it.javaClass.simpleName}\", it) }\n                        .getOrDefault(-1L)",
                r####"verifiedRows = if (runCatching { database.inTransaction() && startupHasKnownMissingDigest(workspaceKey) }.getOrDefault(false)) {
                        android.util.Log.i("StartupLatency", "snapshotStream native_prepass_skipped reason=missing_history_digest; full_recovery_required")
                        -1L
                    } else if (runCatching { database.inTransaction() && startupHasKnownFutureHistory(workspaceKey) }.getOrDefault(false)) {
                        android.util.Log.i("StartupLatency", "snapshotStream native_prepass_skipped reason=future_history_schema; full_recovery_required")
                        -1L
                    } else runCatching { verifyNativeSnapshotRows(workspaceKey) }
                        .onFailure { android.util.Log.w("StartupLatency", "snapshotStream fallback: ${it.javaClass.simpleName}", it) }
                        .getOrDefault(-1L)"####)?;
            replace(&mut source, "    private val snapshotReadWindow = ThreadLocal<SnapshotVerificationWindow>()",
                &format!("{}\n    private val snapshotReadWindow = ThreadLocal<SnapshotVerificationWindow>()", DATABASE_PREFLIGHT.replace("__RECENT_MISSING_DIGEST_QUERY__", RECENT_MISSING_DIGEST_QUERY).replace("__FUTURE_HISTORY_QUERY__", FUTURE_HISTORY_QUERY).replace("__HISTORY_SCHEMA_FLOOR__", &HISTORY_SCHEMA_FLOOR.to_string())))?;
            source.push_str(POLICY);
        }
        _ => {}
    }
    Ok(source)
}

const REPOSITORY_CACHE_DIAGNOSTIC: &str = r####"                if (cached?.first == workspaceKey && cached?.second == stamp) {
                    recordPreflight("notes.local_save.preflight", "scope=cached")
                }
                // Preflight and the authoritative write share one primary transaction;"####;

const TRACKED_TRANSACTION: &str = r####"            val preflightDiagnostics = mutableListOf<Pair<String, String>>()
            var commitStarted: Long? = null
            fun recordPreflight(category: String, message: String) {
                preflightDiagnostics.add(category to message)
            }
            val committedStamp = try {
                stateDatabase.withSnapshotWriteTransactionTracked(
                    onMonitorWait = { millis -> recordPreflight(
                        "notes.local_save.latency", "phase=outer_database_monitor_wait durationMs=$millis"
                    ) },
                    onSqliteBeginWait = { millis -> recordPreflight(
                        "notes.local_save.latency", "phase=outer_sqlite_begin_wait durationMs=$millis"
                    ) }
                ) {
                    stageStarted = System.nanoTime()
"####;

const FLUSH_DIAGNOSTICS: &str = r####"                }
            } finally {
                commitStarted?.let { started ->
                    val commitMillis = (System.nanoTime() - started) / 1_000_000L
                    if (commitMillis >= 1_000L) recordPreflight(
                        "notes.local_save.latency", "phase=sqlite_commit durationMs=$commitMillis"
                    )
                }
                preflightDiagnostics.forEach { (category, message) -> logDiagnosticEvent(category, message) }
            }
            stageStarted = System.nanoTime()
"####;

// One compact key instead of three full scans of large inline JSON rows.
// Keep the expression identical in index DDL and all seek predicates.
const HISTORY_GUARD_FLAGS: &str = "(CASE WHEN sha256 IS NULL OR sha256 = '' THEN 1 ELSE 0 END + CASE WHEN envelope_sha256 IS NULL OR (envelope_sha256 = '' AND storage_encoding != 1) THEN 2 ELSE 0 END)";

const HISTORY_SCHEMA_COLUMNS: &str = "workspace_key, schema_version";

const HISTORY_GUARD_INDEXES: &str = r####"    // Bit 0: missing digest. Bit 1: unverified legacy envelope.
    // Each row occupies one compact index key, never stores the JSON payload.
    private val historyGuardFlags: String
        get() = "__HISTORY_GUARD_FLAGS__"

    private fun historyGuardIndexSql(schemaPrefix: String = ""): String =
        "CREATE INDEX IF NOT EXISTS ${schemaPrefix}snapshot_history_header_guard " +
            "ON $HISTORY_TABLE(workspace_key, $historyGuardFlags, schema_version)"

    // Only unknown and above-floor schema columns can block a write.
    // Existing v9 full indexes remain valid and are not rebuilt. New v10
    // databases and legacy upgrades omit normal rows from the sorter/index.
    // Never move the historical floor when the supported schema advances.
    private fun historySchemaGuardIndexSql(schemaPrefix: String = ""): String {
        check(APP_DATA_SCHEMA_VERSION >= __HISTORY_SCHEMA_FLOOR__)
        return "CREATE INDEX IF NOT EXISTS ${schemaPrefix}snapshot_history_schema_v9 " +
            "ON $HISTORY_TABLE(__HISTORY_SCHEMA_COLUMNS__) WHERE __HISTORY_SCHEMA_PREDICATE__"
    }

    private fun hasHistoryHeaderGuard(database: SQLiteDatabase): Boolean =
        database.rawQuery(
            "SELECT 1 FROM sqlite_master WHERE type='index' AND name='snapshot_history_header_guard'",
            null
        ).use { it.moveToFirst() }

    private fun createHistoryGuardIndexes(database: SQLiteDatabase) {
        val started = android.os.SystemClock.elapsedRealtime()
        android.util.Log.i("StartupLatency", "historyGuard phase=header begin")
        // The mandatory schema guard still scans legacy rows once, but only
        // sorts/inserts exceptional schema values. Existing full guards remain
        // intact. The optional payload-header guard is built only when empty.
        database.execSQL(historySchemaGuardIndexSql())
        val schemaDone = android.os.SystemClock.elapsedRealtime()
        val empty = database.rawQuery("SELECT 1 FROM $HISTORY_TABLE LIMIT 1", null)
            .use { !it.moveToFirst() }
        if (empty && !hasHistoryHeaderGuard(database)) database.execSQL(historyGuardIndexSql())
        android.util.Log.i("StartupLatency",
            "historyGuard fullIndex=${hasHistoryHeaderGuard(database)} schemaIndex=true schemaDdlMs=${schemaDone - started} optionalCheckMs=${android.os.SystemClock.elapsedRealtime() - schemaDone}")
        android.util.Log.i("StartupLatency", "historyGuard phase=header elapsedMs=${android.os.SystemClock.elapsedRealtime() - started}")
    }


"####;

const DATABASE_PREFLIGHT: &str = r####"    // The flag domain is exactly 0..3. IN permits an indexed seek for
    // each value, including null/future schema even when the digest is absent.
    private fun historyRequiresFullSaveVerification(workspaceKey: String): Boolean {
        // Absence of an optional index is not evidence that history is safe.
        // Force the established full verifier for any nonempty workspace.
        if (!hasHistoryHeaderGuard(writableDatabase)) return hasHistoryForLocalWrite(workspaceKey)
        val unknownSchema = writableDatabase.rawQuery(
            "SELECT 1 FROM $HISTORY_TABLE INDEXED BY snapshot_history_header_guard " +
                "WHERE workspace_key = ? AND $historyGuardFlags IN (0,1,2,3) AND schema_version IS NULL LIMIT 1",
            arrayOf(workspaceKey)
        ).use { it.moveToFirst() }
        if (unknownSchema) return true
        val futureSchema = writableDatabase.rawQuery(
            "SELECT 1 FROM $HISTORY_TABLE INDEXED BY snapshot_history_header_guard " +
                "WHERE workspace_key = ? AND $historyGuardFlags IN (0,1,2,3) AND schema_version > ? LIMIT 1",
            arrayOf(workspaceKey, APP_DATA_SCHEMA_VERSION.toString())
        ).use { it.moveToFirst() }
        if (futureSchema) return true
        return historyHasKnownMissingDigest(workspaceKey)
    }

    // Positive proof only: no index or query failure must not suppress the
    // native pass. The caller uses this only to choose the same full fallback
    // that a rejected native scan would take, never to authorize a read.
    private fun historyHasKnownMissingDigest(workspaceKey: String): Boolean {
        val database = writableDatabase
        if (!hasHistoryHeaderGuard(database)) return false
        return database.rawQuery(
            "SELECT 1 FROM $HISTORY_TABLE INDEXED BY snapshot_history_header_guard " +
                "WHERE workspace_key = ? AND $historyGuardFlags IN (1,3) LIMIT 1",
            arrayOf(workspaceKey)
        ).use { it.moveToFirst() }
    }

    // Legacy upgrades deliberately omit the expensive optional digest index.
    // Inspect at most 256 newest rows via the existing workspace/time index.
    // A retained bad row can be followed by dozens of valid burst-save rows
    // before restart (3.0.2.77 million-row recovery failure).
    // The bounded probe can only establish failure, never history safety.
    private fun startupHasKnownMissingDigest(workspaceKey: String): Boolean {
        val database = writableDatabase
        check(database.inTransaction())
        if (historyHasKnownMissingDigest(workspaceKey)) return true
        return database.rawQuery("__RECENT_MISSING_DIGEST_QUERY__",
            arrayOf(workspaceKey)).use { it.moveToFirst() }
    }

    // Move only ordinary supported history with an absent digest. Keep the
    // original bytes and metadata in quarantine, in the same pinned transaction.
    // An unreadable header or unhandled encoding takes the existing recovery path.
    private fun quarantineStartupMissingDigests(workspaceKey: String): Boolean {
        val database = writableDatabase
        check(database.inTransaction())
        if (!NativeSnapshotVerifier.available) return false
        val ids = runCatching {
            val sql = if (hasHistoryHeaderGuard(database))
                "SELECT id FROM $HISTORY_TABLE INDEXED BY snapshot_history_header_guard " +
                    "WHERE workspace_key = ? AND $historyGuardFlags IN (1,3) LIMIT 32"
            else "__RECENT_MISSING_DIGEST_QUERY__"
            database.rawQuery(sql, arrayOf(workspaceKey)).use { cursor ->
                buildList { while (cursor.moveToNext()) add(cursor.getLong(0)) }
            }
        }.getOrElse { return false }
        if (ids.isEmpty() || runCatching { blockingHistorySchemaForLocalWrite(workspaceKey) != null }
                .getOrDefault(true)) return false
        var quarantined = false
        for (id in ids) {
            val mismatch = database.querySnapshotRows(HISTORY_TABLE, HISTORY_QUERY_COLUMNS,
                "id = ? AND workspace_key = ? AND sha256 = '' AND storage_encoding = 0 " +
                    "AND typeof(app_data_json) = 'text' AND substr(CAST(app_data_json AS BLOB), 1, 1) != X'21' " +
                    "AND schema_version BETWEEN 0 AND ?",
                arrayOf(id.toString(), workspaceKey, APP_DATA_SCHEMA_VERSION.toString()),
                null, null, null, "1").use { cursor ->
                if (!cursor.moveToFirst()) return@use null
                val bytes = cursor.getBlob(cursor.getColumnIndexOrThrow("app_data_json")) ?: return@use null
                val row = historyDigestMismatch(cursor) ?: return@use null
                // Match the exact bytes, both schema barriers and any stored
                // envelope. The missing original digest remains in quarantine.
                val prefix = historyPrefix(row.sourceRowId, workspaceKey, row.schemaVersion,
                    row.revision, row.itemCount, row.sourceTimestampEpochMillis)
                row.takeIf { NativeSnapshotVerifier.verify(bytes, bytes.size, prefix,
                    row.observedSha256, row.storedEnvelopeSha256, APP_DATA_SCHEMA_VERSION) }
            } ?: continue
            preserveQuarantinedRow(database, mismatch, System.currentTimeMillis())
            quarantined = true
        }
        return quarantined
    }

    // A positive indexed hit proves the full native pass cannot succeed.
    // Missing index, SQL failure or no hit grants no proof. Keep the complete
    // recovery visitor and all quarantine/schema protections unchanged.
    private fun startupHasKnownFutureHistory(workspaceKey: String): Boolean {
        val database = writableDatabase
        check(database.inTransaction())
        check(APP_DATA_SCHEMA_VERSION >= __HISTORY_SCHEMA_FLOOR__)
        return database.rawQuery("__FUTURE_HISTORY_QUERY__",
            arrayOf(workspaceKey, APP_DATA_SCHEMA_VERSION.toString())).use { it.moveToFirst() }
    }

    // Never overwrite a future or unknown schema even if its digest is unusable.
    fun blockingHistorySchemaForLocalWrite(workspaceKey: String): Int? {
        val database = writableDatabase
        check(database.inTransaction())
        check(APP_DATA_SCHEMA_VERSION >= __HISTORY_SCHEMA_FLOOR__)
        val unknownSchema = database.rawQuery(
            "SELECT 1 FROM $HISTORY_TABLE INDEXED BY snapshot_history_schema_v9 " +
                "WHERE workspace_key = ? AND schema_version IS NULL LIMIT 1",
            arrayOf(workspaceKey)
        ).use { it.moveToFirst() }
        if (unknownSchema) throw LocalSnapshotRecoveryException("A history snapshot has an unknown schema.")
        return database.rawQuery(
            "SELECT MAX(schema_version) FROM $HISTORY_TABLE INDEXED BY snapshot_history_schema_v9 " +
                "WHERE workspace_key = ? AND schema_version > __HISTORY_SCHEMA_FLOOR__ AND schema_version > ?",
            arrayOf(workspaceKey, APP_DATA_SCHEMA_VERSION.toString())
        ).use { cursor ->
            if (cursor.moveToFirst() && !cursor.isNull(0)) cursor.getLong(0).coerceAtMost(Int.MAX_VALUE.toLong()).toInt() else null
        }
    }

    fun hasHistoryForLocalWrite(workspaceKey: String): Boolean = writableDatabase.rawQuery(
        // The rejection index is sparse: ordinary membership must use the
        // existing complete workspace/encoding index, never the sparse guard.
        "SELECT 1 FROM $HISTORY_TABLE INDEXED BY history_encoding_queue WHERE workspace_key = ? LIMIT 1",
        arrayOf(workspaceKey)
    ).use { it.moveToFirst() }

    // Legacy rows remain recovery evidence. The codec changes the flag only
    // after authenticating, packing and reading back the original content.
    private fun historyHasUncheckedLegacyRows(workspaceKey: String): Boolean {
        if (!hasHistoryHeaderGuard(writableDatabase)) return hasHistoryForLocalWrite(workspaceKey)
        return writableDatabase.rawQuery(
            "SELECT 1 FROM $HISTORY_TABLE INDEXED BY snapshot_history_header_guard " +
                "WHERE workspace_key = ? AND $historyGuardFlags IN (2,3) LIMIT 1",
            arrayOf(workspaceKey)
        ).use { it.moveToFirst() }
    }

    fun <T> withVerifiedSavePreflight(
        workspaceKey: String,
        currentOnlyForLocalWrite: Boolean = false,
        onNativeVerification: (Long, Long) -> Unit = { _, _ -> },
        onTransactionWait: (Long) -> Unit = {},
        onScope: (Boolean) -> Unit = {},
        action: () -> T
    ): T {
        val waitingSince = System.nanoTime()
        return withSnapshotWriteTransaction {
            val waitMs = (System.nanoTime() - waitingSince).coerceAtLeast(0L) / 1_000_000L
            if (waitMs >= 1_000L) onTransactionWait(waitMs)
            var currentOnlyVerified = false
            // Every receipt belongs solely to this pinned transaction.
            runNoteSavePreflight(
                workspaceKey = workspaceKey,
                windows = snapshotReadWindow,
                transactionActive = { writableDatabase.inTransaction() },
                snapshotStamp = ::snapshotWriteStamp,
                verifyRows = {
                    val began = System.nanoTime()
                    var verifiedRows = -1L
                    try {
                        val safeHistoryHeaders = currentOnlyForLocalWrite ||
                            !historyRequiresFullSaveVerification(workspaceKey)
                        val currentRows = if (safeHistoryHeaders)
                            runCatching { verifyNativeSnapshotRows(workspaceKey, currentOnly = true) }
                                .getOrDefault(-1L)
                        else -1L
                        if (canUseCurrentOnlySaveProof(safeHistoryHeaders, currentRows)) {
                            currentOnlyVerified = true
                            verifiedRows = currentRows
                        } else if (!currentOnlyForLocalWrite) {
                            // Unknown schema, absent/corrupt current or native failure:
                            // preserve the original full history/recovery guard.
                            verifyNativeSnapshotRows(workspaceKey).also { verifiedRows = it }
                        }
                        verifiedRows
                    } finally {
                        val elapsedMs = (System.nanoTime() - began).coerceAtLeast(0L) / 1_000_000L
                        if (elapsedMs >= 1_000L) onNativeVerification(elapsedMs, verifiedRows)
                    }
                },
                currentOnlyVerified = { currentOnlyVerified },
                onVerificationFailure = {
                    android.util.Log.w("NoteSaveLatency", "Native verification unavailable; using the snapshot reader", it)
                },
                action = {
                    val currentProof = currentOnlyVerified &&
                        snapshotReadWindow.get()?.hasCurrentOnlyReceipt(
                            workspaceKey, snapshotWriteStamp()
                        ) == true
                    // Diagnostic logging must never turn a committed save into a failure.
                    runCatching { onScope(currentProof) }.onFailure {
                        android.util.Log.w("NoteSaveLatency", "scope diagnostic unavailable", it)
                    }
                    android.util.Log.i(
                        "NoteSaveLatency",
                        "savePreflight scope=" + if (currentProof) "current" else "full"
                    )
                    action()
                }
            )
        }
    }
"####;

const SCHEMA_PREFLIGHT: &str = r####"    private fun futureSchemaVersionOnAnySurface(
        workspaceKey: String,
        includeUnmigratedLegacy: Boolean = false,
        currentOnlyForLocalWrite: Boolean = false,
        diagnostic: (String, String) -> Unit = { _, _ -> }
    ): Int? = stateDatabase.withVerifiedSavePreflight(
        workspaceKey,
        currentOnlyForLocalWrite = currentOnlyForLocalWrite,
        onNativeVerification = { millis, rows ->
            diagnostic(
                "notes.local_save.latency",
                "phase=preflight_native_verification durationMs=$millis rows=$rows"
            )
        },
        onTransactionWait = { millis ->
            diagnostic(
                "notes.local_save.latency",
                "phase=preflight_transaction_wait durationMs=$millis"
            )
        },
        onScope = { current ->
            diagnostic(
                "notes.local_save.preflight",
                if (current) "scope=current" else if (currentOnlyForLocalWrite) "scope=current_fallback" else "scope=full"
            )
        }
    ) {
        val evidence = NoteSavePreflightEvidence(APP_DATA_SCHEMA_VERSION)
        if (currentOnlyForLocalWrite) {
            stateDatabase.blockingHistorySchemaForLocalWrite(workspaceKey)?.let {
                return@withVerifiedSavePreflight it
            }
        }
        // Native success proves payload, envelope and BOTH schema declarations.
        // Read and accept the current row before skipping verified histories.
        // Missing/corrupt/future current and native failures use the old visitor.
        stateDatabase.forEachSnapshot(
            workspaceKey,
            skipVerifiedHistory = { evidence.acceptedCurrentWithoutFuture },
            currentOnlyForLocalWrite = currentOnlyForLocalWrite
        ) { stored ->
            evidence.observe(stored.source, rawSchemaVersion(stored.appDataJson), stored.schemaVersion)
        }
        // A current/history receipt never authorizes quarantine or JSON mirrors.
        stateDatabase.forEachQuarantinedCurrentSnapshot(workspaceKey) {
            evidence.observe(it.source, rawSchemaVersion(it.appDataJson), it.schemaVersion)
        }
        val files = workspaceFiles(workspaceKey)
        fun observeFile(file: File) {
            if (file.isFile) evidence.observe("file", rawSchemaVersion(file.readText()))
        }
        observeFile(files.state)
        observeFile(files.backup)
        if (workspaceKey == GUEST_WORKSPACE_KEY && includeUnmigratedLegacy) {
            observeFile(legacyStateFile)
            observeFile(legacyBackupFile)
            observeFile(legacyTempFile)
        }
        if (currentOnlyForLocalWrite && evidence.futureVersion == null && !evidence.acceptedCurrentWithoutFuture) {
            if (stateDatabase.hasHistoryForLocalWrite(workspaceKey)) {
                throw LocalSnapshotRecoveryException("The current snapshot requires recovery.")
            }
        }
        evidence.futureVersion
    }

"####;

// Production policy is deliberately Android-free so its transaction, failure,
// workspace and schema boundaries run as ordinary JVM specifications.
pub const POLICY: &str = r####"

internal class LocalSnapshotSchemaException(version: Int) :
    IllegalStateException("Refusing to overwrite persisted evidence created by future schema $version.")

internal class LocalSnapshotRecoveryException(message: String) : IllegalStateException(message)

internal class NoteSavePreflightEvidence(private val supportedVersion: Int) {
    var futureVersion: Int? = null
        private set
    private var acceptedCurrent = false
    val acceptedCurrentWithoutFuture: Boolean get() = acceptedCurrent && futureVersion == null

    fun observe(source: String, rawVersion: Int?, declaredVersion: Int? = null) {
        val effective = maxOf(rawVersion ?: supportedVersion, declaredVersion ?: supportedVersion)
        if (effective > supportedVersion) {
            futureVersion = maxOf(futureVersion ?: effective, effective)
        }
        if (source == "sqlite-current" && effective <= supportedVersion) acceptedCurrent = true
    }
}

internal fun canUseCurrentOnlySaveProof(historyMetadataSafe: Boolean, verifiedCurrentRows: Long): Boolean =
    historyMetadataSafe && verifiedCurrentRows == 1L

internal fun <Stamp : Any, Result> runNoteSavePreflight(
    workspaceKey: String,
    windows: ThreadLocal<SnapshotVerificationWindow>,
    transactionActive: () -> Boolean,
    snapshotStamp: () -> Stamp,
    verifyRows: () -> Long,
    onVerificationFailure: (Throwable) -> Unit = {},
    currentOnlyVerified: () -> Boolean = { false },
    action: () -> Result
): Result {
    check(transactionActive()) { "Save preflight requires the primary transaction." }
    val previousWindow = windows.get()
    val window = SnapshotVerificationWindow()
    windows.set(window)
    try {
        val before = snapshotStamp()
        val verifiedRows = try {
            verifyRows()
        } catch (failure: Throwable) {
            onVerificationFailure(failure)
            -1L
        }
        val after = snapshotStamp()
        if (verifiedRows >= 0L && before == after) {
            if (currentOnlyVerified()) window.recordNativeCurrent(workspaceKey, after)
            else window.recordNativeHistory(workspaceKey, after)
        }
        return action()
    } finally {
        if (previousWindow == null) windows.remove() else windows.set(previousWindow)
    }
}
"####;

pub const TEST_PATH: &str = "com/ofairyo/gridtimer/data/NoteSavePreflightTest.kt";
pub const TEST_CONTENTS: &str = r####"package com.ofairyo.gridtimer.data

import org.junit.Assert.*
import org.junit.Test

class NoteSavePreflightTest {
    private val windows = ThreadLocal<SnapshotVerificationWindow>()

    private fun canSkip(evidence: NoteSavePreflightEvidence, workspace: String = "guest", stamp: Long = 7L): Boolean =
        windows.get()?.canSkipVerifiedHistory(workspace, stamp, evidence.acceptedCurrentWithoutFuture) == true

    @Test fun saveCurrentOnlyDecisionRequiresTrustworthyMetadataAndExactlyOneValidCurrent() {
        assertTrue(canUseCurrentOnlySaveProof(true, 1L))
        for (rows in listOf(-1L, 0L, 2L, 7001L)) {
            assertFalse(canUseCurrentOnlySaveProof(true, rows))
        }
        assertFalse(canUseCurrentOnlySaveProof(false, 1L))
    }

    @Test fun currentOnlySaveReceiptNeverPretendsToHaveValidatedAllHistory() {
        runNoteSavePreflight("guest", windows, { true }, { 7L }, { 1L },
            currentOnlyVerified = { true }) {
            val evidence = NoteSavePreflightEvidence(15)
            evidence.observe("sqlite-current", 15, 15)
            assertTrue(canSkip(evidence))
            assertFalse(windows.get()!!.hasFullHistoryReceipt("guest", 7L))
            assertFalse(canSkip(evidence, workspace = "account:other"))
            assertFalse(canSkip(evidence, stamp = 8L))
        }
        assertNull(windows.get())
    }

    @Test fun currentOnlyProofNeedsUnchangedTransactionalStampAndNativeSuccess() {
        var stamp = 7L
        runNoteSavePreflight("guest", windows, { true }, { stamp },
            { stamp = 8L; 1L }, currentOnlyVerified = { true }) {
            val evidence = NoteSavePreflightEvidence(15)
            evidence.observe("sqlite-current", 15, 15)
            assertFalse(canSkip(evidence, stamp = 8L))
        }
        runNoteSavePreflight("guest", windows, { true }, { 8L },
            { -1L }, currentOnlyVerified = { true }) {
            val evidence = NoteSavePreflightEvidence(15)
            evidence.observe("sqlite-current", 15, 15)
            assertFalse(canSkip(evidence, stamp = 8L))
        }
    }

    @Test fun unchangedNativeProofAcceptsCurrentAndAvoidsHistoryExpansion() {
        var expanded = 0
        runNoteSavePreflight("guest", windows, { true }, { 7L }, { 1001L }) {
            val evidence = NoteSavePreflightEvidence(15)
            evidence.observe("sqlite-current", 15, 15)
            if (!canSkip(evidence)) repeat(1000) { expanded++ }
            assertEquals(0, expanded)
            assertNull(evidence.futureVersion)
        }
        assertNull(windows.get())
    }

    @Test fun failedOrUnavailableNativeVerificationCannotReuseAnOuterReceipt() {
        val outer = SnapshotVerificationWindow().also { it.recordNativeHistory("guest", 7L) }
        windows.set(outer)
        for (failsByThrowing in listOf(false, true)) {
            var fallbackVisited = false
            runNoteSavePreflight("guest", windows, { true }, { 7L }, {
                if (failsByThrowing) error("unreadable native payload") else -1L
            }) {
                val evidence = NoteSavePreflightEvidence(15)
                evidence.observe("sqlite-current", 15, 15)
                if (!canSkip(evidence)) {
                    fallbackVisited = true
                    evidence.observe("sqlite-history:9", 16, 15)
                }
                assertTrue(fallbackVisited)
                assertEquals(16, evidence.futureVersion)
            }
            assertSame(outer, windows.get())
        }
    }

    @Test fun changedDatabaseStampRejectsNativeReceipt() {
        var stamp = 7L
        runNoteSavePreflight("guest", windows, { true }, { stamp }, { stamp = 8L; 1L }) {
            val evidence = NoteSavePreflightEvidence(15)
            evidence.observe("sqlite-current", 15, 15)
            assertFalse(canSkip(evidence, stamp = 8L))
        }
    }

    @Test fun missingCorruptOrFutureCurrentCannotSkipHistory() {
        runNoteSavePreflight("guest", windows, { true }, { 7L }, { 100L }) {
            for (source in listOf("sqlite-history:1", "sqlite-current-unverified", "sqlite-quarantine-current:1")) {
                val evidence = NoteSavePreflightEvidence(15)
                evidence.observe(source, 15, 15)
                assertFalse(canSkip(evidence))
            }
            assertFalse(canSkip(NoteSavePreflightEvidence(15)))
            for ((raw, declared) in listOf(16 to 15, 15 to 16)) {
                val evidence = NoteSavePreflightEvidence(15)
                evidence.observe("sqlite-current", raw, declared)
                assertFalse(canSkip(evidence))
                assertEquals(16, evidence.futureVersion)
            }
        }
    }

    @Test fun proofCannotCrossWorkspaceOrLaterDatabaseMutation() {
        runNoteSavePreflight("guest", windows, { true }, { 7L }, { 2L }) {
            val evidence = NoteSavePreflightEvidence(15)
            evidence.observe("sqlite-current", 15, 15)
            assertFalse(canSkip(evidence, workspace = "account:other"))
            assertFalse(canSkip(evidence, stamp = 8L))
        }
    }

    @Test fun futureQuarantineAndMirrorEvidenceStillBlockSaving() {
        for (source in listOf("sqlite-quarantine-current:1", "file", "legacy-file")) {
            runNoteSavePreflight("guest", windows, { true }, { 7L }, { 2L }) {
                val evidence = NoteSavePreflightEvidence(15)
                evidence.observe("sqlite-current", 15, 15)
                assertTrue(canSkip(evidence))
                evidence.observe(source, 16, 15)
                assertEquals(16, evidence.futureVersion)
                assertFalse(evidence.acceptedCurrentWithoutFuture)
                evidence.observe("file", 15, 15)
                assertEquals(16, evidence.futureVersion)
            }
        }
    }

    @Test fun failedActionReleasesItsReceiptAndPreservesOuterReadScope() {
        val outer = SnapshotVerificationWindow()
        windows.set(outer)
        try {
            runNoteSavePreflight("guest", windows, { true }, { 7L }, { 1L }) {
                throw IllegalStateException("mirror read failed")
            }
            fail("The failed read must propagate")
        } catch (_: IllegalStateException) {
            assertSame(outer, windows.get())
            assertFalse(outer.canSkipVerifiedHistory("guest", 7L, true))
        }
    }

    @Test fun noTransactionCannotVerifyOrPublishAReceipt() {
        var verified = false
        try {
            runNoteSavePreflight("guest", windows, { false }, { 7L }, { verified = true; 1L }) { }
            fail("Unpinned verification must fail")
        } catch (_: IllegalStateException) {
            assertFalse(verified)
            assertNull(windows.get())
        }
    }
}
"####;

#[cfg(test)]
mod generated_preflight_diagnostics_tests {
    use super::*;

    #[test]
    fn history_anomaly_guard_uses_indexes_and_detects_unsealed_and_future_rows() {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        db.execute_batch(r#"
            CREATE TABLE snapshot_history(
                workspace_key TEXT NOT NULL,
                schema_version INTEGER,
                app_data_json TEXT,
                sha256 TEXT,
                envelope_sha256 TEXT,
                storage_encoding INTEGER NOT NULL DEFAULT 0
            );
        "#).unwrap();
        db.execute_batch(&format!(
            "CREATE INDEX snapshot_history_header_guard ON snapshot_history(workspace_key, {HISTORY_GUARD_FLAGS}, schema_version);"
        )).unwrap();
        for i in 0..7200 {
            db.execute("INSERT INTO snapshot_history VALUES (?1, 15, ?2, 'digest', 'envelope', 0)",
                rusqlite::params![if i % 113 == 0 { "other" } else { "guest" }, "note-content"]).unwrap();
        }
        let seek = |projection: &str, suffix: &str| format!(
            "SELECT {projection} FROM snapshot_history INDEXED BY snapshot_history_header_guard WHERE workspace_key = ?1 AND {HISTORY_GUARD_FLAGS} {suffix}");
        let schema_null = seek("1", "IN (0,1,2,3) AND schema_version IS NULL LIMIT 1");
        let schema_future = seek("1", "IN (0,1,2,3) AND schema_version > ?2 LIMIT 1");
        let highest_future = seek("MAX(schema_version)", "IN (0,1,2,3) AND schema_version > ?2");
        let digest = seek("1", "IN (1,3) LIMIT 1");
        let envelope = seek("1", "IN (2,3) LIMIT 1");
        let unsafe_schema = |workspace: &str| -> bool {
            db.prepare(&schema_null).unwrap().exists([workspace]).unwrap() ||
                db.prepare(&schema_future).unwrap().exists(rusqlite::params![workspace, 15]).unwrap()
        };
        let unsafe_digest = |workspace: &str| -> bool {
            db.prepare(&digest).unwrap().exists([workspace]).unwrap()
        };
        let unsafe_envelope = |workspace: &str| -> bool {
            db.prepare(&envelope).unwrap().exists([workspace]).unwrap()
        };
        assert!(!unsafe_schema("guest"));
        assert!(!unsafe_digest("guest"));
        assert!(!unsafe_envelope("guest"));
        let plan = |statement: &str, args: Vec<&dyn rusqlite::ToSql>| -> String {
            let mut prepared = db.prepare(&format!("EXPLAIN QUERY PLAN {statement}")).unwrap();
            let details = prepared.query_map(args.as_slice(), |row| row.get::<_, String>(3))
                .unwrap().collect::<Result<Vec<_>, _>>().unwrap();
            details.join(" | ")
        };
        let version: &dyn rusqlite::ToSql = &15_i64;
        let workspace: &dyn rusqlite::ToSql = &"guest";
        let null_plan = plan(&schema_null, vec![workspace]);
        let schema_plan = plan(&schema_future, vec![workspace, version]);
        let highest_plan = plan(&highest_future, vec![workspace, version]);
        let digest_plan = plan(&digest, vec![workspace]);
        let envelope_plan = plan(&envelope, vec![workspace]);
        for query_plan in [&schema_plan, &highest_plan, &null_plan, &digest_plan, &envelope_plan] {
            assert!(query_plan.contains("INDEX snapshot_history_header_guard"), "{query_plan}");
            assert!(query_plan.contains("workspace_key=? AND <expr>=?"), "{query_plan}");
            assert!(!query_plan.contains("TEMP B-TREE"), "{query_plan}");
        }
        assert!(schema_plan.contains("schema_version>?"), "{schema_plan}");
        assert!(null_plan.contains("schema_version=?"), "{null_plan}");
        db.execute("INSERT INTO snapshot_history VALUES ('other', 16, 'x', 'digest', 'envelope', 0)", []).unwrap();
        assert!(!unsafe_schema("guest"));
        db.execute("INSERT INTO snapshot_history VALUES ('guest', 16, 'x', 'digest', 'envelope', 0)", []).unwrap();
        assert!(unsafe_schema("guest"));
        db.execute("INSERT INTO snapshot_history VALUES ('guest', NULL, 'x', 'digest', 'envelope', 0)", []).unwrap();
        assert!(unsafe_schema("guest"));
        db.execute("INSERT INTO snapshot_history VALUES ('guest', 15, 'x', 'digest', '', 0)", []).unwrap();
        assert!(unsafe_envelope("guest"));
        db.execute("UPDATE snapshot_history SET storage_encoding = 1 WHERE envelope_sha256 = ''", []).unwrap();
        assert!(!unsafe_envelope("guest"));
        db.execute("UPDATE snapshot_history SET storage_encoding = 0 WHERE envelope_sha256 = ''", []).unwrap();
        assert!(unsafe_envelope("guest"));
        assert!(!unsafe_digest("guest"));
        db.execute("INSERT INTO snapshot_history VALUES ('guest', 15, 'x', '', 'envelope', 0)", []).unwrap();
        assert!(unsafe_digest("guest"));
        db.execute("INSERT INTO snapshot_history VALUES ('guest', 17, 'x', '', '', 0)", []).unwrap();
        db.execute("INSERT INTO snapshot_history VALUES ('other', 18, 'x', '', '', 0)", []).unwrap();
        let guarded_version: i64 = db.query_row(&highest_future, rusqlite::params!["guest", 15], |row| row.get(0)).unwrap();
        assert_eq!(guarded_version, 17);
    }


    #[test]
    fn legacy_startup_detects_recent_missing_digest_without_optional_index() {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY, workspace_key TEXT NOT NULL, created_at_epoch_millis INTEGER NOT NULL, sha256 TEXT); CREATE INDEX snapshot_history_workspace_time ON snapshot_history(workspace_key, created_at_epoch_millis DESC, id DESC);").unwrap();
        for i in 1..=300 {
            db.execute("INSERT INTO snapshot_history VALUES (?1, 'guest', ?1, 'digest')", [i]).unwrap();
        }
        let probe = || db.prepare(RECENT_MISSING_DIGEST_QUERY).unwrap().exists(["guest"]).unwrap();
        assert!(!probe());
        db.execute_batch("INSERT INTO snapshot_history VALUES (301,'other',301,''); UPDATE snapshot_history SET sha256='' WHERE id=1;").unwrap();
        assert!(!probe(), "other workspace and rows outside the bounded window must not affect the result");
        // Replay a bad history row followed by more than 64 successful writes,
        // as can occur during the million-row emulator's burst-save workload.
        db.execute_batch("INSERT INTO snapshot_history VALUES (302,'guest',302,'');").unwrap();
        for i in 303..=370 {
            db.execute("INSERT INTO snapshot_history VALUES (?1, 'guest', ?1, 'digest')", [i]).unwrap();
        }
        let old_query = RECENT_MISSING_DIGEST_QUERY.replace("LIMIT 256)", "LIMIT 64)");
        assert_ne!(old_query, RECENT_MISSING_DIGEST_QUERY);
        assert!(!db.prepare(&old_query).unwrap().exists(["guest"]).unwrap(),
            "historical 64-row window misses the rejected row after burst saves");
        assert!(probe(), "retained late missing-digest evidence must be found without a header index");
        db.execute_batch("UPDATE snapshot_history SET sha256='digest' WHERE id=302;").unwrap();
        assert!(!probe(), "a miss must remain a miss, even with older or foreign bad rows");
        let plan = db.prepare(&format!("EXPLAIN QUERY PLAN {RECENT_MISSING_DIGEST_QUERY}")).unwrap()
            .query_map(["guest"], |row| row.get::<_, String>(3)).unwrap()
            .collect::<Result<Vec<_>, _>>().unwrap().join(" | ");
        assert!(plan.contains("INDEX snapshot_history_workspace_time"), "{plan}");
        assert!(!plan.contains("TEMP B-TREE"), "{plan}");
    }

    #[test]
    fn missing_digest_query_returns_only_bounded_workspace_row_ids() {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        db.execute_batch("
            CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY, workspace_key TEXT, created_at_epoch_millis INTEGER, sha256 TEXT);
            CREATE INDEX snapshot_history_workspace_time ON snapshot_history(workspace_key, created_at_epoch_millis DESC, id DESC);
            WITH RECURSIVE seq(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM seq WHERE i < 300)
            INSERT INTO snapshot_history SELECT i, 'guest', i, '' FROM seq;
        ").unwrap();
        db.execute_batch("
            INSERT INTO snapshot_history VALUES (301, 'other', 301, '');
            UPDATE snapshot_history SET sha256='valid' WHERE id=300;
        ").unwrap();
        let ids = || db.prepare(RECENT_MISSING_DIGEST_QUERY).unwrap()
            .query_map(["guest"], |row| row.get::<_, i64>(0)).unwrap()
            .collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(ids(), (268..=299).rev().collect::<Vec<_>>());
        db.execute("UPDATE snapshot_history SET sha256='valid' WHERE id>=268", []).unwrap();
        assert_eq!(ids(), (236..=267).rev().collect::<Vec<_>>());
    }

    #[test]
    fn portable_guard_before_copy_preserves_rows_and_legacy_query_results() {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE original(id INTEGER PRIMARY KEY, workspace_key TEXT, schema_version INTEGER, data BLOB, encoding INTEGER);
            INSERT INTO original VALUES (1,'guest',15,x'0001ff',0),(2,'guest',16,x'ff0000',1),
              (3,'guest',NULL,x'0000',0),(4,'other',4294967311,x'ff00ee',2);
            ATTACH DATABASE ':memory:' AS early; ATTACH DATABASE ':memory:' AS late;").unwrap();
        for (schema, early) in [("early", true), ("late", false)] {
            db.execute_batch(&format!("BEGIN; CREATE TABLE {schema}.snapshot_history(id INTEGER PRIMARY KEY,workspace_key TEXT,schema_version INTEGER,data BLOB,encoding INTEGER);")).unwrap();
            let ddl = format!("CREATE INDEX {schema}.snapshot_history_schema_v9 ON snapshot_history({HISTORY_SCHEMA_COLUMNS}) WHERE {HISTORY_SCHEMA_PREDICATE};");
            if early { db.execute_batch(&ddl).unwrap(); }
            db.execute_batch(&format!("INSERT INTO {schema}.snapshot_history SELECT * FROM original;
                UPDATE {schema}.snapshot_history SET data=x'fa0077', encoding=1 WHERE id=4;")).unwrap();
            if !early { db.execute_batch(&ddl).unwrap(); }
            db.execute_batch("COMMIT").unwrap();
            let forced = format!("SELECT id FROM {schema}.snapshot_history INDEXED BY snapshot_history_schema_v9 WHERE {HISTORY_SCHEMA_PREDICATE} ORDER BY id");
            let ids = || db.prepare(&forced).unwrap().query_map([], |row| row.get::<_,i64>(0)).unwrap().collect::<Result<Vec<_>,_>>().unwrap();
            assert_eq!(ids(), [2,3,4]);
            let integrity: String = db.query_row(&format!("PRAGMA {schema}.integrity_check"), [], |row| row.get(0)).unwrap();
            assert_eq!(integrity, "ok");
            db.execute_batch(&format!("BEGIN; UPDATE {schema}.snapshot_history SET schema_version=15 WHERE id=2;")).unwrap();
            assert_eq!(ids(), [3,4]);
            db.execute_batch("ROLLBACK").unwrap();
            assert_eq!(ids(), [2,3,4]);
        }
        for (a,b) in [("early","late"),("late","early")] {
            let sql = format!("SELECT COUNT(*) FROM (SELECT * FROM {a}.snapshot_history EXCEPT SELECT * FROM {b}.snapshot_history)");
            assert_eq!(db.query_row(&sql, [], |row| row.get::<_, i64>(0)).unwrap(), 0);
        }
    }

    #[test]
    fn legacy_schema_guard_blocks_unknown_and_future_rows_without_digest_index() {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE snapshot_history(workspace_key TEXT NOT NULL, schema_version INTEGER, app_data_json TEXT, sha256 TEXT, envelope_sha256 TEXT);").unwrap();
        db.execute_batch(&format!("CREATE INDEX snapshot_history_schema_v9 ON snapshot_history({HISTORY_SCHEMA_COLUMNS}) WHERE {HISTORY_SCHEMA_PREDICATE};")).unwrap();
        let highest = "SELECT MAX(schema_version) FROM snapshot_history INDEXED BY snapshot_history_schema_v9 WHERE workspace_key = ?1 AND schema_version > 15 AND schema_version > ?2";
        let unknown = "SELECT 1 FROM snapshot_history INDEXED BY snapshot_history_schema_v9 WHERE workspace_key = ?1 AND schema_version IS NULL LIMIT 1";
        db.execute_batch("INSERT INTO snapshot_history VALUES ('guest',15,'large legacy payload','',''),('other',99,'future','','');").unwrap();
        let future = || db.query_row(highest, rusqlite::params!["guest",15], |r| r.get::<_, Option<i64>>(0)).unwrap();
        assert_eq!(future(), None);
        assert!(!db.prepare(FUTURE_HISTORY_QUERY).unwrap().exists(rusqlite::params!["guest",15]).unwrap());
        assert!(!db.prepare(unknown).unwrap().exists(["guest"]).unwrap());
        db.execute_batch("INSERT INTO snapshot_history VALUES ('guest',17,'future','',''),('guest',NULL,'unknown','','');").unwrap();
        assert_eq!(future(), Some(17));
        assert!(db.prepare(FUTURE_HISTORY_QUERY).unwrap().exists(rusqlite::params!["guest",15]).unwrap());
        assert!(db.prepare(unknown).unwrap().exists(["guest"]).unwrap());
        // Advancing the supported schema must not hide still-future rows.
        assert!(!db.prepare(FUTURE_HISTORY_QUERY).unwrap().exists(rusqlite::params!["guest",17]).unwrap());
        db.execute_batch("INSERT INTO snapshot_history VALUES ('guest',4294967311,'wide schema','','');").unwrap();
        assert!(db.prepare(FUTURE_HISTORY_QUERY).unwrap().exists(rusqlite::params!["guest",17]).unwrap());
        assert_eq!(future(), Some(4294967311));
        // A future row with no digest is still a blocking schema, not an
        // unverified record that can be ignored during the local write.
        let plan: String = db.query_row(&format!("EXPLAIN QUERY PLAN {highest}"), rusqlite::params!["guest",15], |r| r.get(3)).unwrap();
        assert!(plan.contains("COVERING INDEX snapshot_history_schema_v9"), "{plan}");
        // Replay the old all-history membership query: SQLite cannot use
        // the sparse rejection guard for valid ordinary rows. The production
        // membership check is deliberately bound to the complete encoding index.
        assert!(db.prepare("SELECT 1 FROM snapshot_history INDEXED BY snapshot_history_schema_v9 WHERE workspace_key = ? LIMIT 1").is_err());
        db.execute_batch("ALTER TABLE snapshot_history ADD COLUMN storage_encoding INTEGER NOT NULL DEFAULT 0; CREATE INDEX history_encoding_queue ON snapshot_history(workspace_key,storage_encoding); INSERT INTO snapshot_history VALUES ('ordinary',15,'body','digest','envelope',0);").unwrap();
        assert!(db.prepare("SELECT 1 FROM snapshot_history INDEXED BY history_encoding_queue WHERE workspace_key = ? LIMIT 1").unwrap().exists(["ordinary"]).unwrap());
        // The new queries also accept an existing v9 full index unchanged.
        db.execute_batch(&format!("DROP INDEX snapshot_history_schema_v9; CREATE INDEX snapshot_history_schema_v9 ON snapshot_history({HISTORY_SCHEMA_COLUMNS});")).unwrap();
        assert_eq!(future(), Some(4294967311));
        assert!(db.prepare(unknown).unwrap().exists(["guest"]).unwrap());
        // Dropping the mandatory index must fail closed instead of scanning
        // or granting a current-only write proof.
        db.execute_batch("DROP INDEX snapshot_history_schema_v9").unwrap();
        assert!(db.prepare(highest).is_err());
        assert!(db.prepare(FUTURE_HISTORY_QUERY).is_err());
    }

    #[test]
    fn slow_native_verification_records_only_bounded_metrics() {
        assert!(DATABASE_PREFLIGHT.contains("withSnapshotWriteTransaction"));
        assert!(DATABASE_PREFLIGHT.contains("verifyNativeSnapshotRows(workspaceKey)"));
        assert!(DATABASE_PREFLIGHT.contains("verifyNativeSnapshotRows(workspaceKey, currentOnly = true)"));
        assert!(DATABASE_PREFLIGHT.contains("historyRequiresFullSaveVerification(workspaceKey)"));
        assert!(DATABASE_PREFLIGHT.contains("INDEXED BY snapshot_history_header_guard"));
        assert!(HISTORY_GUARD_INDEXES.contains("CREATE INDEX IF NOT EXISTS ${schemaPrefix}snapshot_history_header_guard"));
        assert!(HISTORY_GUARD_FLAGS.contains("envelope_sha256 = '' AND storage_encoding != 1"));
        assert!(HISTORY_GUARD_FLAGS.contains("sha256 IS NULL OR sha256 = ''"));
        assert!(DATABASE_PREFLIGHT.contains("schema_version IS NULL LIMIT 1"));
        assert!(DATABASE_PREFLIGHT.contains("schema_version > ? LIMIT 1"));
        assert!(DATABASE_PREFLIGHT.contains("onTransactionWait(waitMs)"));
        assert!(SCHEMA_PREFLIGHT.contains("notes.local_save.preflight"));
        assert!(REPOSITORY_CACHE_DIAGNOSTIC.contains("scope=cached"));
        assert!(DATABASE_PREFLIGHT.contains("hasCurrentOnlyReceipt"));
        assert!(DATABASE_PREFLIGHT.contains("onScope(currentProof)"));
        assert!(SCHEMA_PREFLIGHT.contains("phase=preflight_transaction_wait"));
        assert!(POLICY.contains("window.recordNativeCurrent(workspaceKey, after)"));
        assert!(POLICY.contains("window.recordNativeHistory(workspaceKey, after)"));
        assert!(DATABASE_PREFLIGHT.contains("finally {"));
        assert!(DATABASE_PREFLIGHT.contains("onNativeVerification(elapsedMs, verifiedRows)"));
        assert!(SCHEMA_PREFLIGHT.contains("phase=preflight_native_verification durationMs=$millis rows=$rows"));
        assert!(!SCHEMA_PREFLIGHT.contains("noteId="));
        assert!(!SCHEMA_PREFLIGHT.contains("workspaceKey=$"));
        assert!(SCHEMA_PREFLIGHT.contains("forEachQuarantinedCurrentSnapshot"));
        assert!(SCHEMA_PREFLIGHT.contains("observeFile(files.backup)"));
    }
}
