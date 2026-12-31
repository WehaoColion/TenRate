// 3.0.3.151 - 将手动整理与进度通知绑定，暂停后让出数据库。
// 3.0.3.150 - 分批回收、暂停续做，校验历史身份和附件内容。
// 3.0.3.149 - 让重启后的手动整理优先，避免后台立即重复改写数据库。
// 3.0.3.147 - 整理结束后比较文件长度和逻辑页数
// v3.0.2.100 - Consume the upstream batch API without rewriting its body.
// v3.0.2.62 - Repository-owned storage maintenance stages and outcomes.
// v3.0.2.60 - Reclaim expired regenerable note share cache without touching user files.
// v3.0.2.59 - Keep verified history packing alive after workspace switches and transient failures.
// v3.0.2.49 - Explicit physical database reclamation without deleting recovery rows.
// v3.0.2.36 - Bounded index migration cache and forward history verification.
// v3.0.2.31 - Bound maintenance duty cycle and sample routine diagnostic logs.
// v3.0.2.30 - Skip proofless background writer and record lock duration.
// v3.0.2.26 - Prevent unbounded automatic retained-snapshot GC scans.
// v3.0.2.25 - Gate history maintenance on foreground idle.
// v3.0.2.15 - Idle history worker continues to pick up newly deferred rows.
// v2.23.2.54 - Accept upstream workspace-indexed raw snapshot scans without rewriting them twice.
// v2.23.2.48 - Accelerate safe post-start maintenance and reduce indexed scan round trips.
// v2.23.2.47 - Avoid unrelated media IO and unbounded maintenance before ready.
const MEDIA: &str = "com/ofairyo/gridtimer/data/NoteMediaStore.kt";
const REPOSITORY: &str = "com/ofairyo/gridtimer/data/TimerRepository.kt";
const DATABASE: &str = "com/ofairyo/gridtimer/data/AppStateDatabase.kt";

fn replace(source: &mut String, old: &str, new: &str) -> Result<(), String> {
    if source.matches(old).count() != 1 {
        return Err(format!("local read efficiency anchor is not unique: {old}"));
    }
    *source = source.replacen(old, new, 1);
    Ok(())
}

pub fn render(path: &str, base: &str) -> Result<String, String> {
    let mut source = base.to_owned();
    match path {
        MEDIA => {
            let start = source
                .find("    fun resolvedAttachmentHashes(")
                .ok_or("missing hash hydration")?;
            let end = start
                + source[start..]
                    .find("    fun verifiedAttachmentFile(")
                    .ok_or("missing media verifier")?;
            source.replace_range(start..end, MEDIA_HYDRATION);
            replace(&mut source,
                "    fun shareDirectory(context: Context): File {\n        return File(context.cacheDir, NOTE_SHARE_DIR).apply { mkdirs() }\n    }",
                SHARE_CACHE_POLICY)?;
            source.push_str(MEDIA_POLICY);
        }
        REPOSITORY => {
            replace(
                &mut source,
                "    private val accountBootstrapJob = scope.launch {",
                &format!(
                    "{MAINTENANCE_JOB}\n    private val accountBootstrapJob = scope.launch {{"
                ),
            )?;
            for (name, expression) in [
                ("legacyMigration", "migrateLegacyStateOnce()"),
                ("workspaceRestore", "loadPersistedData() ?: AppData.default()"),
                ("draftRecovery", "recoverJournaledNoteDrafts(activeWorkspaceKey, resolvedMicroBreaks)"),
                ("mediaRecovery", "recoverPendingNoteMediaImports(activeWorkspaceKey, recoveredDrafts.data, now())"),
                ("missingMediaHashes", "hydrateMissingAttachmentHashes(activeWorkspaceKey, recoveredMedia, now())"),
            ] {
                // Restrict instrumentation to initial loading, not account switching.
                let start = source.find("    private suspend fun loadFromDisk()").ok_or("missing disk load")?;
                let end = start + source[start..].find("    private suspend fun updateData(").ok_or("missing disk load end")?;
                let mut load = source[start..end].to_owned();
                replace(&mut load, expression, &format!("measureLocalStartup(\"{name}\") {{ {expression} }}"))?;
                source.replace_range(start..end, &load);
            }
            // Optional attachment GC previously invoked three full quarantine
            // scans (untrusted evidence, workspace discovery, retained roots).
            // Reject expensive automatic scans before touching those APIs.
            replace(&mut source,
                "    private suspend fun pruneNoteMedia(appData: AppData) {\n        runCatching {",
                "    private suspend fun pruneNoteMedia(appData: AppData) {\n        runCatching {\n            if (!withContext(Dispatchers.IO) { stateDatabase.automaticMediaScanWithinBudget() }) {\n                logDiagnosticEvent(category = \"notes.media.prune\", message = \"Deferred automatic attachment cleanup: retained snapshot scan exceeds budget; all files retained.\")\n                return@runCatching\n            }")?;
            source.push_str(STARTUP_TIMING);
            source.push_str(MAINTENANCE_POLICY);
        }
        DATABASE => {
            replace(&mut source,
                "    fun hasUntrustedQuarantineEvidence(): Boolean {",
                &format!("{}    fun hasUntrustedQuarantineEvidence(): Boolean {{",
                    MEDIA_SCAN_BUDGET.replace("__MEDIA_BUDGET_QUERY__", MEDIA_BUDGET_QUERY)))?;
            // History storage owns compactHistoryBatch and its transaction contract.
            // Do not rewrite the generated function body or the verified read path here.
            // Native verification order is independent of recovery candidate priority.
            // API 35+ walks the existing v5 encoding queue in row-id order;
            // older templates retain the workspace/time index. Never lose the
            // workspace filter or silently revert to an unrelated table scan.
            if source.contains("FROM $indexedTable WHERE workspace_key = ? ORDER BY $rowOrder") {
                if !source.contains("INDEXED BY history_encoding_queue") ||
                    !source.contains("storage_encoding ASC, id ASC") {
                    return Err("native history verification must use the workspace encoding queue in ascending row-id order".into());
                }
            } else {
                replace(&mut source, "            \"FROM $table NOT INDEXED WHERE workspace_key = ? ORDER BY rowid\"",
                    "            \"FROM $table WHERE workspace_key = ? ORDER BY \" +\n            if (table == HISTORY_TABLE) \"created_at_epoch_millis DESC, id DESC\" else \"rowid\"")?;
            }
            let start = source
                .find("    private fun visitNativeSnapshotBatches(")
                .ok_or("missing snapshot batches")?;
            let end = start
                + source[start..]
                    .find("    private fun historyPrefix(")
                    .ok_or("missing batch end")?;
            source.replace_range(start..end, INDEXED_BATCHES);
        }
        _ => {}
    }
    Ok(source)
}

// This is an admission budget, never a proof that deletion is safe. Only
// the existing complete retained-root and quarantine checks can authorize it.
// Read-only, bounded probes do not take the snapshot writer monitor.
const MEDIA_BUDGET_QUERY: &str = "SELECT COUNT(*), COALESCE(SUM(length(CAST(app_data_json AS BLOB))), 0) FROM (SELECT app_data_json FROM $table LIMIT ?)";
const MEDIA_SCAN_BUDGET: &str = r####"    fun automaticMediaScanWithinBudget(): Boolean {
        val database = readableDatabase
        var remainingRows = 128L
        var remainingBytes = 16L * 1024 * 1024
        for (table in listOf(CURRENT_TABLE, HISTORY_TABLE, QUARANTINE_TABLE)) {
            // Probe count first: a large table is rejected without reading any
            // payload pages or calling quarantineDigestMismatches.
            val limit = (remainingRows + 1L).toString()
            val count = database.rawQuery(
                "SELECT COUNT(*) FROM (SELECT 1 FROM $table LIMIT ?)", arrayOf(limit)
            ).use { cursor -> check(cursor.moveToFirst()); cursor.getLong(0) }
            if (count > remainingRows) return false
            val measured = database.rawQuery(
                "__MEDIA_BUDGET_QUERY__", arrayOf(limit)
            ).use { cursor ->
                check(cursor.moveToFirst())
                cursor.getLong(0) to cursor.getLong(1)
            }
            if (measured.first != count || measured.second < 0L ||
                measured.second > remainingBytes) return false
            remainingRows -= measured.first
            remainingBytes -= measured.second
        }
        return true
    }

"####;

// Restrict expiration to regenerable note share copies. Never traverse
// subdirectories, capture/import staging, permanent exports or media roots.
const SHARE_CACHE_POLICY: &str = r####"    fun shareDirectory(context: Context): File {
        val root = File(context.cacheDir, NOTE_SHARE_DIR).apply { mkdirs() }
        reclaimExpiredShareCache(context)
        return root
    }

    fun reclaimExpiredShareCache(context: Context): Long {
        val cache = context.cacheDir.canonicalFile
        val root = File(cache, NOTE_SHARE_DIR)
        if (!root.isDirectory || root.canonicalFile != root || root.parentFile != cache) return 0L
        val cutoff = System.currentTimeMillis() - 7L * 24L * 60L * 60L * 1_000L
        val name = Regex("note_share_[0-9]+\\.(png|html)")
        var reclaimed = 0L
        for (entry in root.listFiles().orEmpty()) {
            // Unknown times, links, directories and recent outputs are retained.
            if (!name.matches(entry.name) || !entry.isFile ||
                entry.canonicalFile != entry || entry.parentFile != root) continue
            val modified = entry.lastModified()
            if (modified <= 0L || modified >= cutoff) continue
            val bytes = entry.length()
            if (entry.delete()) reclaimed += bytes
        }
        if (reclaimed > 0L) android.util.Log.i("StorageReclaim", "expiredNoteShareBytes=$reclaimed")
        return reclaimed
    }"####;

const MEDIA_HYDRATION: &str = r####"    fun resolvedAttachmentHashes(
        context: Context,
        workspaceKey: String,
        attachments: Collection<NoteAttachment>
    ): Map<String, String> = withWorkspaceMediaLock(workspaceKey) {
        resolveMissingMediaHashes(attachments, NoteAttachment::fileName, NoteAttachment::sha256) { attachment ->
            val file = runCatching { attachmentFile(context, workspaceKey, attachment) }
                .getOrNull()?.takeIf(File::isFile)
            file?.let { sha256(it) }
        }
    }

"####;

pub const MEDIA_POLICY: &str = r####"

// Hydration only fills absent metadata. Existing hashes are verified by the
// actual reader/copy/sync paths; rehashing them here cannot repair anything.
internal fun <T> resolveMissingMediaHashes(
    attachments: Collection<T>, fileNameOf: (T) -> String,
    expectedHashOf: (T) -> String, readDigest: (T) -> String?
): Map<String, String> {
    val missing = attachments.asSequence()
        .filter { expectedHashOf(it).isBlank() }
        .map(fileNameOf).filter(String::isNotBlank).toSet()
    if (missing.isEmpty()) return emptyMap()
    val digestPattern = Regex("[0-9a-f]{64}")
    return buildMap {
        attachments.filter { fileNameOf(it) in missing }.groupBy(fileNameOf).forEach { (name, references) ->
            // A historical reference may already carry a digest for this file.
            // Check every declared digest before filling a missing reference.
            val expected = references.map(expectedHashOf).filter(String::isNotBlank)
                .map { it.trim().lowercase(java.util.Locale.ROOT) }.toSet()
            if (expected.size > 1 || expected.any { !digestPattern.matches(it) }) return@forEach
            val digest = readDigest(references.first()) ?: return@forEach
            if (digestPattern.matches(digest) && (expected.isEmpty() || digest in expected)) put(name, digest)
        }
    }
}
"####;

const MAINTENANCE_JOB: &str = r####"    private val documentEditors = DocumentEditorActivity()

    internal fun enterDocumentEditor(): () -> Unit {
        val leave = documentEditors.enter()
        return {
            recordNoteMaintenanceInteraction()
            leave()
        }
    }

    private fun historyMayStart(): Boolean =
        documentEditors.allClosed() && noteMaintenanceMayStart(5_000L)

    private val historyCompactionJob = scope.launch {
        initializationJob.join()
        // Give the first frame and initial user action priority. Every iteration
        // yields and uses tryLock. Restart resumes via the
        // persisted encoding queue; no current/history row is discarded.
        delay(2_000L)
        // Cache copies are not part of the SQLite writer transaction.
        withContext(Dispatchers.IO) {
            runCatching { NoteMediaStore.reclaimExpiredShareCache(appContext) }
                .onFailure { Log.w("StorageReclaim", "Expired note share cache cleanup deferred", it) }
        }
        var cursorWorkspace = activeWorkspaceKey
        var afterId = 0L
        var completedBatches = 0L
        var nextIdleDelay = 1_000L
        var nextAutoCheck = 0L
        var lastPhysicalCheck = 0L
        var resumedSweepAt: Long? = null
        var packing = false
        var idleProof: PersistPreflightStamp? = null
        while (true) {
            if (pauseStorage || storageThermalStatus() >= 2) {
                delay(1_000L)
                continue
            }
            if (!historyMayStart() || !writeMutex.tryLock()) {
                delay(1_000L)
                continue
            }
            val maintenanceStarted = android.os.SystemClock.elapsedRealtime()
            var idleBatch = false
            var admitted = false
            var failed = false
            val next = try {
                // Read the owner while holding the repository writer lock.
                // A workspace switch must reset the queue cursor, not permanently
                // terminate maintenance for all subsequent accounts.
                val workspaceKey = activeWorkspaceKey
                if (cursorWorkspace != workspaceKey) {
                    cursorWorkspace = workspaceKey
                    afterId = 0L
                    nextAutoCheck = 0L
                    lastPhysicalCheck = 0L
                    resumedSweepAt = null
                    packing = false
                    idleProof = null
                }
                if (!historyMayStart() || futureSchemaVersion != null ||
                    loadedFromRecoveryCandidate || persistenceWriteBlockedReason != null) null
                else withContext(Dispatchers.IO) {
                    if (explicitMaintenanceRunning() || !historyMayStart()) return@withContext null
                    if (maintenanceStarted >= nextAutoCheck) {
                        val batch = try {
                            guardedStorageStep(workspaceKey, idleProof, { idleProof = it }) {
                                if (resumedSweepAt == null) {
                                    resumedSweepAt = if (stateDatabase.hasInterruptedSweep(workspaceKey))
                                        maintenanceStarted else 0L
                                }
                                stateDatabase.packIdleHistory(workspaceKey)
                            }
                        } catch (rejected: StorageGroupNotSmaller) {
                            // The pinned transaction ended without setTransactionSuccessful.
                            // Record only the cursor, with a fresh preflight after rollback.
                            guardedStorageStep(workspaceKey, null, { idleProof = it }) {
                                stateDatabase.finishIdleGroup(workspaceKey, rejected.through)
                            }
                            idleBatch = true
                            admitted = true
                            return@withContext afterId
                        }
                        // Foreground maintenance may have started while the row
                        // transaction was finishing. Check again before taking the
                        // database-wide checkpoint, even if no rewrite is needed.
                        val finishedPacking = packing && !batch.first
                        packing = batch.first
                        if (idleReclaimDue(maintenanceStarted, checkNotNull(resumedSweepAt),
                            explicitMaintenanceRunning(), lastManualStorageEnd, lastPhysicalCheck,
                            finishedPacking) && historyMayStart() && !explicitMaintenanceRunning()) {
                            lastPhysicalCheck = maintenanceStarted
                            stateDatabase.reclaimUnusedStorage(workspaceKey, -1L, batch.second,
                                allowRewrite = !packing) { }
                        }
                        if (packing) {
                            idleBatch = true
                            admitted = true
                            return@withContext afterId
                        }
                        nextAutoCheck = maintenanceStarted + 15_000L
                    }
                    if (!historyMayStart()) return@withContext null
                    val cached = verifiedWritePreflight?.takeIf { it.first == workspaceKey }
                        ?: return@withContext null
                    // No valid workspace proof means no background writer.
                    admitted = true
                    verifiedWritePreflight = null
                    val files = workspaceFiles(workspaceKey)
                    val result = compactVerifiedHistoryBatch(
                        expected = cached?.takeIf { it.first == workspaceKey }?.second,
                        transaction = { action -> stateDatabase.withSnapshotWriteTransaction(action) },
                        stamp = { PersistPreflightStamp(stateDatabase.snapshotWriteStamp(),
                            persistFileStamp(files.state), persistFileStamp(files.backup)) },
                        mirrorsUnchanged = { before, after -> before.primary == after.primary && before.backup == after.backup },
                        compact = { stateDatabase.compactHistoryBatch(workspaceKey, afterId) }
                    )
                    // Publish after successful commit only. Packing preserves exact
                    // verified content, so it must not force another full scan on tap.
                    result.stamp?.let { verifiedWritePreflight = workspaceKey to it }
                    result.nextRow
                }
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (failure: Exception) {
                // A transient writer/read failure must not disable packing until process death.
                // Retry only after a new workspace proof is available; keep the failed row.
                failed = true
                Log.w("StartupLatency", "Deferred history packing failed; original rows retained, retry deferred", failure)
                null
            } finally {
                writeMutex.unlock()
                if (admitted) {
                    val heldMs = android.os.SystemClock.elapsedRealtime() - maintenanceStarted
                    completedBatches++
                    // Keep a low duty cycle even on slow storage. Never shorten
                    // the idle interval after an expensive writer transaction.
                    nextIdleDelay = if (idleBatch) (heldMs * 2L).coerceIn(25L, 2_000L)
                        else historyCompactionIdleDelay(heldMs)
                    if (heldMs >= 50L || completedBatches == 1L || completedBatches % 64L == 0L) {
                        Log.i("NoteSaveLatency", "maintenance=history_compaction heldMs=$heldMs batches=$completedBatches nextIdleMs=$nextIdleDelay")
                    }
                }
            }
            if (next == null) {
                // Keep the monotonic cursor: new foreground snapshots may add
                // authenticated raw rows later. Do not reprocess failed old rows.
                delay(if (failed) 60_000L else 15_000L)
                continue
            }
            afterId = next
            // Preserve bounded one-row work, but do not continually contend
            // for storage during an otherwise quiet editing session.
            delay(nextIdleDelay)
        }
    }
"####;

pub const MAINTENANCE_POLICY: &str = r####"

// A pause to read is not an opportunity to take the editor's SQLite writer.
// Transitions may overlap, so each composition owns an independent release.
internal class DocumentEditorActivity {
    private val count = java.util.concurrent.atomic.AtomicInteger()
    fun enter(): () -> Unit {
        val released = java.util.concurrent.atomic.AtomicBoolean()
        count.incrementAndGet()
        return { if (released.compareAndSet(false, true)) count.decrementAndGet() }
    }
    fun allClosed(): Boolean = count.get() == 0
}

internal fun historyCompactionIdleDelay(heldMs: Long): Long =
    (heldMs.coerceIn(0L, 3_000L) * 8L).coerceAtLeast(1_000L)

// Keep the normal first checkpoint. After an interrupted sweep or a
// manual result, give the user one retry interval before the next
// database-wide check. Small row batches are independent of this window.
internal fun idleReclaimDue(now: Long, resumedSweepAt: Long, manualRunning: Boolean,
    manualEndedAt: Long, lastPhysicalAt: Long, finishedPacking: Boolean): Boolean {
    val foreground = maxOf(resumedSweepAt, manualEndedAt)
    return !manualRunning && (foreground == 0L || now - foreground >= 60_000L) &&
        (lastPhysicalAt == 0L || finishedPacking || now - lastPhysicalAt >= 60_000L)
}

internal data class HistoryMaintenanceResult<S>(val nextRow: Long?, val stamp: S?)

internal fun <S : Any> compactVerifiedHistoryBatch(
    expected: S?,
    transaction: (() -> HistoryMaintenanceResult<S>) -> HistoryMaintenanceResult<S>,
    stamp: () -> S,
    mirrorsUnchanged: (S, S) -> Boolean,
    compact: () -> Long?
): HistoryMaintenanceResult<S> {
    if (expected == null) return HistoryMaintenanceResult(null, null)
    return transaction {
        val before = stamp()
        if (expected != before) HistoryMaintenanceResult(null, null)
        else {
            val next = compact()
            val after = stamp()
            HistoryMaintenanceResult(next, after.takeIf { mirrorsUnchanged(before, it) })
        }
    }
}
"####;

const INDEXED_BATCHES: &str = r####"    private fun visitNativeSnapshotBatches(
        database: SQLiteDatabase, table: String, columns: Array<String>,
        workspaceKey: String, action: (Cursor) -> Unit
    ) {
        check(database.inTransaction())
        val history = table == HISTORY_TABLE
        val sizedWindow = android.os.Build.VERSION.SDK_INT >= 28
        // A single 16 MiB CursorWindow can be refilled while iterating; the
        // page limit controls SQL re-execution, not the memory window size.
        // Larger indexed pages avoid repeated SELECT/seek on large histories.
        val batchSize = if (sizedWindow) 64 else 1
        var afterTime: Long? = null
        var afterId: Long? = null
        do {
            val selection = "workspace_key = ?" + if (afterId == null) "" else
                " AND (created_at_epoch_millis, id) < (?, ?)"
            val arguments = if (afterId == null) arrayOf(workspaceKey) else
                arrayOf(workspaceKey, afterTime.toString(), afterId.toString())
            val scanColumns = if (history) arrayOf("id AS scan_row_id", "created_at_epoch_millis AS scan_time", *columns)
                else columns
            val order = if (history) "created_at_epoch_millis DESC, id DESC" else null
            var rows = 0
            database.query(table, scanColumns, selection, arguments, null, null, order, batchSize.toString()).use { cursor ->
                if (sizedWindow && cursor is android.database.sqlite.SQLiteCursor) {
                    cursor.window = android.database.CursorWindow("startup-batch", 16L * 1024 * 1024)
                    cursor.setFillWindowForwardOnly(true)
                }
                while (cursor.moveToNext()) {
                    if (history) {
                        val id = cursor.getLong(cursor.getColumnIndexOrThrow("scan_row_id"))
                        val time = cursor.getLong(cursor.getColumnIndexOrThrow("scan_time"))
                        check(afterId == null || time < afterTime!! || time == afterTime && id < afterId!!) {
                            "Snapshot scan failed to advance"
                        }
                        afterTime = time
                        afterId = id
                    }
                    action(cursor)
                    rows++
                }
            }
        } while (history && rows == batchSize)
    }

"####;

const STARTUP_TIMING: &str = r####"

private inline fun <T> measureLocalStartup(stage: String, action: () -> T): T {
    val started = android.os.SystemClock.elapsedRealtime()
    try { return action() }
    finally { android.util.Log.i("StartupLatency", "stage=$stage elapsedMs=${android.os.SystemClock.elapsedRealtime() - started}") }
}
"####;

pub const TEST_PATH: &str = "com/ofairyo/gridtimer/data/MissingMediaHashesTest.kt";
pub const TEST_CONTENTS: &str = r####"package com.ofairyo.gridtimer.data

import org.junit.Assert.*
import org.junit.Test

class MissingMediaHashesTest {
    private data class Attachment(val file: String, val hash: String)
    private val digest = "a".repeat(64)

    @Test fun completeMediaDoesNotOpenAnyFilesEvenWithManyHistoricalReferences() {
        val refs = List(10_000) { Attachment("image-${it % 100}.jpg", digest) }
        val resolved = resolveMissingMediaHashes(refs, Attachment::file, Attachment::hash) {
            error("Known attachment must not be read at startup")
        }
        assertTrue(resolved.isEmpty())
    }

    @Test fun onlyMissingFilesAreReadOnceAcrossCurrentAndHistoricalReferences() {
        val reads = mutableListOf<String>()
        val refs = listOf(Attachment("known", digest), Attachment("missing", ""),
            Attachment("missing", digest.uppercase()), Attachment("missing", ""))
        val resolved = resolveMissingMediaHashes(refs, Attachment::file, Attachment::hash) {
            reads += it.file; digest
        }
        assertEquals(listOf("missing"), reads)
        assertEquals(mapOf("missing" to digest), resolved)
    }

    @Test fun changedMissingInvalidOrConflictingFilesCannotAcquireATrustedHash() {
        for (hashes in listOf(listOf("", digest), listOf("", "invalid"), listOf("", digest, "b".repeat(64)))) {
            val refs = hashes.map { Attachment("file", it) }
            assertTrue(resolveMissingMediaHashes(refs, Attachment::file, Attachment::hash) { "c".repeat(64) }.isEmpty())
        }
        val refs = listOf(Attachment("gone", ""), Attachment("", ""))
        assertTrue(resolveMissingMediaHashes(refs, Attachment::file, Attachment::hash) { null }.isEmpty())
    }

    @Test fun unhashedLegacyFilesAreHashedAndIoFailuresRemainFailures() {
        val refs = listOf(Attachment("legacy", ""))
        assertEquals(mapOf("legacy" to digest),
            resolveMissingMediaHashes(refs, Attachment::file, Attachment::hash) { digest })
        assertTrue(runCatching {
            resolveMissingMediaHashes(refs, Attachment::file, Attachment::hash) { throw java.io.IOException("unreadable") }
        }.exceptionOrNull() is java.io.IOException)
    }

    private data class Stamp(val db: Int, val mirror: Int)

    @Test fun optionalHistoryWaitsForLastEditorEvenWithRepeatedDisposal() {
        val editors = DocumentEditorActivity()
        val leaveFirst = editors.enter()
        assertFalse(editors.allClosed())
        val leaveSecond = editors.enter()
        leaveFirst()
        leaveFirst()
        assertFalse(editors.allClosed())
        leaveSecond()
        assertTrue(editors.allClosed())
    }

    @Test fun slowStorageReducesOptionalWriterDutyCycle() {
        assertEquals(1_000L, historyCompactionIdleDelay(0))
        assertEquals(1_000L, historyCompactionIdleDelay(15))
        assertEquals(4_000L, historyCompactionIdleDelay(500))
        assertEquals(24_000L, historyCompactionIdleDelay(Long.MAX_VALUE))
    }

    @Test fun maintenanceReusesProofOnlyAfterItsTransactionCommits() {
        var inTransaction = false
        var committed = false
        var current = Stamp(1, 1)
        val result = compactVerifiedHistoryBatch(current, { action ->
            inTransaction = true
            try { action().also { committed = true } } finally { inTransaction = false }
        }, { assertTrue(inTransaction); current }, { a, b -> a.mirror == b.mirror }) {
            assertTrue(inTransaction)
            current = Stamp(2, 1); 8L
        }
        assertTrue(committed)
        assertFalse(inTransaction)
        assertEquals(current, result.stamp)
        assertEquals(8L, result.nextRow)
    }

    @Test fun staleProofChangedMirrorAndCommitFailureCannotPublishMaintenanceProof() {
        val missing = compactVerifiedHistoryBatch<Stamp>(null, { error("No proof: writer must not open") },
            { error("No proof: stamp must not be read") }, { _, _ -> true }) {
            error("No proof: history must not be modified")
        }
        assertNull(missing.stamp)
        assertNull(missing.nextRow)
        for (expected in listOf(Stamp(0, 1), Stamp(1, 0))) {
            val result = compactVerifiedHistoryBatch(expected, { it() }, { Stamp(1, 1) }, { _, _ -> true }) {
                error("Unverified workspace must not be compacted")
            }
            assertNull(result.stamp)
            assertNull(result.nextRow)
        }
        var current = Stamp(1, 1)
        val changed = compactVerifiedHistoryBatch(current, { it() }, { current }, { a, b -> a.mirror == b.mirror }) {
            current = Stamp(2, 2); 1L
        }
        assertNull(changed.stamp)
        var published: Stamp? = null
        assertTrue(runCatching {
            val result = compactVerifiedHistoryBatch(current, { action -> action(); error("commit failed") },
                { current }, { _, _ -> true }, { 1L })
            published = result.stamp
        }.isFailure)
        assertNull(published)
    }
}
"####;

#[cfg(test)]
mod tests {
    use super::*;

    fn rendered_database() -> String {
        let base = super::super::android_local_startup::tests::rendered(DATABASE);
        let base = super::super::android_timer_action::render(DATABASE, &base).unwrap();
        let base = super::super::android_startup_stream::render(DATABASE, &base).unwrap();
        let base = super::super::android_history_storage::render(DATABASE, &base).unwrap();
        let base = super::super::android_note_persist_preflight::render(DATABASE, &base).unwrap();
        render(DATABASE, &base).unwrap()
    }

    #[test]
    fn composed_database_uses_forced_workspace_index_and_keeps_verification() {
        let source = rendered_database();
        assert!(source.contains("INDEXED BY history_encoding_queue"));
        assert!(source.contains("storage_encoding ASC, id ASC"));
        assert!(source.contains("FROM $indexedTable WHERE workspace_key = ? ORDER BY $rowOrder"));
        assert!(!source.contains("FROM $table NOT INDEXED WHERE workspace_key = ? ORDER BY rowid"));
        assert!(source.contains("verifyNativeSnapshotRows(workspaceKey)"));
        assert!(source.contains("onNativeVerification(elapsedMs, verifiedRows)"));
    }

    #[test]
    fn physical_reclaim_emits_only_phase_scoped_capacity_receipts() {
        let rewrite = STORAGE_DATABASE.split_once("val before = baselineBytes").unwrap().1;
        let receipt_order = [
            "checkpoint()",
            "scalar(\"freelist_count\")",
            "decision=rewrite_deferred_disk",
            "throw StorageMaintenanceInsufficientSpace()",
            "decision=rewrite_requested",
            "database.execSQL(\"VACUUM\")",
            "checkpoint()",
            "decision=rewrite_finished",
            "decision=free_pages_below_threshold",
            "finishStorageSweep(workspaceKey)",
        ];
        let mut rest = rewrite;
        for proof in receipt_order {
            rest = rest.split_once(proof).unwrap_or_else(|| panic!("missing {proof}")).1;
        }
        let diagnostic_lines: Vec<_> = rewrite.lines().filter(|line| line.contains("decision=")).collect();
        assert_eq!(diagnostic_lines.len(), 4);
        assert!(diagnostic_lines.iter().all(|line| !line.contains("$workspaceKey")
            && !line.contains("databaseFile") && !line.contains("appDataJson")));
    }

    #[test]
    fn final_database_keeps_full_verification_and_packs_only_one_row_after_startup() {
        let source = rendered_database();
        let startup = source
            .split("fun <T> withVerifiedWorkspaceReads")
            .nth(1)
            .unwrap()
            .split("private fun verifyNativeSnapshotRows")
            .next()
            .unwrap();
        assert!(!startup.contains("compactHistory"));
        assert!(startup.contains("verifyNativeSnapshotRows(workspaceKey)"));
        assert!(startup.contains("verifiedRows >= 0 && before == after"));
        let compact = source
            .split("fun compactHistoryBatch")
            .nth(1)
            .unwrap()
            .split("fun <T> withVerifiedSavePreflight")
            .next()
            .unwrap();
        assert!(compact.contains("check(database.inTransaction())"));
        assert!(compact.contains("ORDER BY id LIMIT 1"));
        assert!(!compact.contains("while (true)"));
        assert!(compact.contains("NativeSnapshotVerifier.seal(raw, prefix, digest, envelope)"));
        assert!(compact.contains("check(roundTrip == packed)"));
    }

    #[test]
    fn indexed_pages_keep_every_workspace_row_with_ties_and_out_of_order_ids() {
        use rusqlite::{params, Connection};
        let source = rendered_database();
        // Use the actual generated Kotlin query fragments in this SQLite test.
        let order = source
            .split("val order = if (history) \"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        let boundary = source
            .split("\" AND (created_at_epoch_millis, id)")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        let boundary = format!(" AND (created_at_epoch_millis, id){boundary}");
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY, workspace_key TEXT NOT NULL, created_at_epoch_millis INTEGER NOT NULL, app_data_json TEXT NOT NULL); CREATE INDEX snapshot_history_workspace_time ON snapshot_history(workspace_key, created_at_epoch_millis DESC, id DESC);").unwrap();
        for id in 1..=2048i64 {
            let workspace = if id % 3 == 0 { "active" } else { "other" };
            let time = if id % 7 == 0 { -1 } else { (id * 19) % 13 };
            db.execute(
                "INSERT INTO snapshot_history VALUES(?1, ?2, ?3, ?4)",
                params![id, workspace, time, "payload".repeat(32)],
            )
            .unwrap();
        }
        let select = "SELECT created_at_epoch_millis, id, app_data_json FROM snapshot_history WHERE workspace_key = ?1";
        let all_sql = format!("{select} ORDER BY {order}");
        let expected: Vec<(i64, i64, String)> = db
            .prepare(&all_sql)
            .unwrap()
            .query_map(["active"], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        for limit in [1, 16, 32, 64] {
            let mut found = Vec::new();
            let mut after: Option<(i64, i64)> = None;
            loop {
                let sql = format!(
                    "{select}{} ORDER BY {order} LIMIT {limit}",
                    if after.is_some() {
                        boundary.as_str()
                    } else {
                        ""
                    }
                );
                let bindings: Vec<rusqlite::types::Value> = match after {
                    Some((time, id)) => vec!["active".to_owned().into(), time.into(), id.into()],
                    None => vec!["active".to_owned().into()],
                };
                let plan: Vec<String> = db
                    .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
                    .unwrap()
                    .query_map(rusqlite::params_from_iter(&bindings), |r| r.get(3))
                    .unwrap()
                    .map(Result::unwrap)
                    .collect();
                assert!(
                    plan.iter().any(|line| line.contains(
                        "SEARCH snapshot_history USING INDEX snapshot_history_workspace_time"
                    )),
                    "{plan:?}"
                );
                assert!(
                    !plan
                        .iter()
                        .any(|line| line.contains("TEMP B-TREE") || line.starts_with("SCAN")),
                    "{plan:?}"
                );
                let rows: Vec<(i64, i64, String)> = db
                    .prepare(&sql)
                    .unwrap()
                    .query_map(rusqlite::params_from_iter(&bindings), |r| {
                        Ok((r.get(0)?, r.get(1)?, r.get(2)?))
                    })
                    .unwrap()
                    .map(Result::unwrap)
                    .collect();
                if rows.is_empty() {
                    break;
                }
                after = rows.last().map(|(time, id, _)| (*time, *id));
                found.extend(rows);
            }
            assert_eq!(found, expected);
        }
        assert_eq!(expected.len(), 682);
    }

    #[test]
    fn media_read_and_workspace_copy_verifiers_are_unchanged() {
        let base = super::super::kotlin_sources::SOURCES
            .iter()
            .find(|s| s.path == MEDIA)
            .unwrap()
            .contents;
        let source = render(MEDIA, base).unwrap();
        // The share-cache policy is deliberately outside media hydration.
        let base_without_old_share = base.replace("    fun shareDirectory(context: Context): File {\n        return File(context.cacheDir, NOTE_SHARE_DIR).apply { mkdirs() }\n    }", SHARE_CACHE_POLICY);
        let base = base_without_old_share.as_str();
        assert_eq!(
            base.split("    fun resolvedAttachmentHashes(").next(),
            source.split("    fun resolvedAttachmentHashes(").next()
        );
        assert_eq!(
            base.split("    fun verifiedAttachmentFile(")
                .nth(1)
                .unwrap(),
            source
                .split("    fun verifiedAttachmentFile(")
                .nth(1)
                .unwrap()
                .strip_suffix(MEDIA_POLICY)
                .unwrap()
        );
    }

    #[test]
    fn attachment_cleanup_budget_reads_at_most_the_admitted_snapshot_rows() {
        use rusqlite::{params, Connection};
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE snapshot_history(app_data_json TEXT NOT NULL);
            WITH RECURSIVE seq(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM seq WHERE n < 500)
            INSERT INTO snapshot_history SELECT '1234' FROM seq;").unwrap();
        let sql = MEDIA_BUDGET_QUERY.replace("$table", "snapshot_history");
        let read = |limit: i64| -> (i64, i64) {
            db.query_row(&sql, params![limit], |row| Ok((row.get(0)?, row.get(1)?))).unwrap()
        };
        assert_eq!(read(129), (129, 516));
        assert_eq!(read(1), (1, 4));
        assert_eq!(read(1000), (500, 2000));
        db.execute_batch("DELETE FROM snapshot_history;
            INSERT INTO snapshot_history VALUES ('abc'), ('abcd');").unwrap();
        assert_eq!(read(129), (2, 7));
        // Byte accounting must detect a large row even with a small count.
        db.execute("INSERT INTO snapshot_history VALUES (printf('%*s', 16777216, ''))", []).unwrap();
        assert_eq!(read(129), (3, 16777223));
    }

    #[test]
    fn maintenance_is_bounded_and_does_not_issue_proof_before_commit() {
        assert!(MAINTENANCE_JOB.contains("initializationJob.join()"));
        assert!(MAINTENANCE_JOB.contains("writeMutex.tryLock()"));
        assert!(MAINTENANCE_JOB.contains("cached?.takeIf { it.first == workspaceKey }?.second"));
        assert!(
            MAINTENANCE_JOB
                .find("val result = compactVerifiedHistoryBatch")
                .unwrap()
                < MAINTENANCE_JOB
                    .find("result.stamp?.let { verifiedWritePreflight")
                    .unwrap()
        );
        assert!(INDEXED_BATCHES.contains("(created_at_epoch_millis, id) < (?, ?)"));
        assert!(!INDEXED_BATCHES.contains("NOT INDEXED"));
        assert!(INDEXED_BATCHES.contains("val batchSize = if (sizedWindow) 64 else 1"));
        assert!(MAINTENANCE_JOB.contains("delay(nextIdleDelay)"));
        assert!(MAINTENANCE_JOB.contains("stateDatabase.compactHistoryBatch(workspaceKey, afterId)"));
        // Historical defect: switching workspace or one transient exception
        // permanently exited the only packing worker. Never let the cursor
        // from one account be reused for another account.
        assert!(MAINTENANCE_JOB.contains("if (cursorWorkspace != workspaceKey) {\n                    cursorWorkspace = workspaceKey\n                    afterId = 0L"));
        assert!(!MAINTENANCE_JOB.contains(") break"));
        assert!(MAINTENANCE_JOB.contains("delay(if (failed) 60_000L else 15_000L)"));
    }
}


// Physical maintenance is serialized with the repository writer after initialization.
#[path = "android_history_sweep.rs"]
mod history_sweep;

#[path = "android_storage_service.rs"]
mod storage_service;

pub fn finalize_storage(path: &str, source: &str) -> Result<String, String> {
    let mut output = source.to_owned();
    match path {
        DATABASE => {
            replace(&mut output, "    fun writeSnapshot(", &format!("{}{STORAGE_DATABASE}    fun writeSnapshot(", history_sweep::database_methods()))?;
        }
        REPOSITORY => {
            replace(&mut output, "    private suspend fun persistToWorkspace(", &format!("{STORAGE_REPOSITORY}    private suspend fun persistToWorkspace("))?;
            output.push_str(STORAGE_STATE);
            output.push_str(storage_service::SOURCE);
        }
        "com/ofairyo/gridtimer/ui/TimerViewModel.kt" => {
            replace(&mut output, "    private val repository = GridTimerApplication.timerRepository(application)",
                "    private val repository = GridTimerApplication.timerRepository(application)\n    internal val storageMaintenanceState = repository.storageMaintenanceState\n    internal val storageBackgroundReady = repository.storageBackgroundReady\n    internal val storageInfo = repository.storageInfo\n    internal fun refreshStorageInfo() = repository.refreshStorageInfo()\n    internal fun pauseStorageMaintenance() = repository.pauseStorageMaintenance()\n    internal fun startStorageMaintenance() = repository.startStorageMaintenance()")?;
        }
        "com/ofairyo/gridtimer/ui/GridTimerScreen.kt" => {
            replace(&mut output, "                                onLogout = viewModel::logoutSyncAccount,",
                "                                onLogout = viewModel::logoutSyncAccount,\n                                storageMaintenance = viewModel.storageMaintenanceState.collectAsState().value,\n                                storageBackgroundReady = viewModel.storageBackgroundReady.collectAsState().value,\n                                onReclaimStorage = viewModel::startStorageMaintenance,\n                                storageInfo = viewModel.storageInfo.collectAsState().value,\n                                onRefreshStorage = viewModel::refreshStorageInfo,\n                                onPauseStorage = viewModel::pauseStorageMaintenance,")?;
        }
        _ => {}
    }
    Ok(output)
}

const STORAGE_DATABASE: &str = r####"    // A summary uses the covering queue and current row only. Historical
    // bodies, secrets, titles and account identifiers never enter the UI.
    @Synchronized
    internal fun storageInfo(owner: String): LocalStorageInfo {
        val db = readableDatabase
        var all = 0L
        var shared = 0L
        var raw = 0L
        var legacyBlocks = 0L
        db.rawQuery("SELECT storage_encoding,count(*) FROM snapshot_history INDEXED BY history_encoding_queue " +
            "WHERE workspace_key=? GROUP BY storage_encoding", arrayOf(owner)).use { c ->
            while (c.moveToNext()) {
                all += c.getLong(1)
                when (c.getInt(0)) {
                    0 -> raw = c.getLong(1)
                    2 -> legacyBlocks = c.getLong(1)
                    3 -> shared = c.getLong(1)
                }
            }
        }
        fun number(sql: String) = db.rawQuery(sql, arrayOf(owner)).use { c ->
            if (c.moveToFirst()) c.getLong(0) else 0L
        }
        val current = number("SELECT length(CAST(app_data_json AS BLOB)) FROM current_snapshot WHERE workspace_key=?")
        val quarantined = number("SELECT count(*) FROM snapshot_quarantine WHERE workspace_key=?")
        val files = storageMediaFiles(owner)
        val pending = if (db.rawQuery("SELECT 1 FROM sqlite_master WHERE type='table' AND name='history_storage_sweep'",
            null).use { it.moveToFirst() }) db.rawQuery("SELECT examined,rewritten FROM history_storage_sweep WHERE owner_hash=?",
                arrayOf("blocks1:" + sha256(owner))).use {
                if (it.moveToFirst()) it.getLong(0) to it.getLong(1) else null
            } else null
        return LocalStorageInfo(owner, storageBytesOnDisk(), current, all, raw, legacyBlocks, shared,
            quarantined, files.size, files.sumOf { it.length() }, pending != null, pending?.first ?: 0L, pending?.second ?: 0L)
    }

    private fun storageMediaFiles(owner: String): List<File> {
        val root = File(maintenanceContext.filesDir, "note_media").canonicalFile
        val folder = File(root, owner).canonicalFile
        check(folder.parentFile == root)
        if (!folder.exists()) return emptyList()
        return checkNotNull(folder.listFiles()).filter { it.isFile && it.canonicalFile.parentFile == folder }
            .sortedBy { it.name }
    }

    // Hash the stable identity columns rather than serialized storage. The
    // payload itself is checked inside each transaction before publication.
    // This independent comparison also covers untouched manifests, the current
    // workspace, quarantine metadata and all regular workspace attachments.
    @Synchronized
    internal fun storageEvidence(owner: String): ByteArray {
        val db = readableDatabase
        val h = java.security.MessageDigest.getInstance("SHA-256")
        fun add(bytes: ByteArray) {
            h.update(java.nio.ByteBuffer.allocate(4).putInt(bytes.size).array())
            h.update(bytes)
        }
        for (sql in listOf(
            "SELECT schema_version,revision,item_count,updated_at_epoch_millis,sha256,envelope_sha256 FROM current_snapshot WHERE workspace_key=?",
            "SELECT id,schema_version,revision,item_count,created_at_epoch_millis,sha256,envelope_sha256 FROM snapshot_history WHERE workspace_key=? ORDER BY id",
            "SELECT id,source_table,source_row_id,stored_sha256,observed_sha256,stored_envelope_sha256,observed_envelope_sha256 FROM snapshot_quarantine WHERE workspace_key=? ORDER BY id"
        )) {
            add(sql.toByteArray())
            db.rawQuery(sql, arrayOf(owner)).use { c ->
                while (c.moveToNext()) {
                    for (i in 0 until c.columnCount) add((c.getString(i) ?: "").toByteArray())
                }
            }
        }
        val buf = ByteArray(65536)
        for (file in storageMediaFiles(owner)) {
            add(file.name.toByteArray())
            add(file.length().toString().toByteArray())
            file.inputStream().use { input ->
                while (true) {
                    val read = input.read(buf)
                    if (read < 0) break
                    h.update(buf, 0, read)
                }
            }
        }
        return h.digest()
    }

    internal fun storageDelay(status: Int, previousMs: Long, coolingMs: Long): Long =
        NativeSnapshotVerifier.storageDelay(status, previousMs, coolingMs)

    internal fun storageRemainder(owner: String, progress: StorageSweepProgress): Long =
        readableDatabase.rawQuery("SELECT count(*) FROM snapshot_history INDEXED BY history_encoding_queue " +
            "WHERE workspace_key=? AND storage_encoding IN (0,1,2) AND id>? AND id<=?",
            arrayOf(owner, progress.afterId.toString(), progress.throughId.toString())).use {
                check(it.moveToFirst())
                it.getLong(0)
            }

    // Checkpoint only between writer transactions. An incremental database can
    // return a bounded group of pages now, without a blocking database rewrite.
    internal fun storageCheckpoint(): Long = tracedSnapshotMonitor("storageCheckpoint") {
        val db = writableDatabase
        check(!db.inTransaction())
        val incremental = db.rawQuery("PRAGMA auto_vacuum", null).use { it.moveToFirst() && it.getInt(0) == 2 }
        if (incremental) db.execSQL("PRAGMA incremental_vacuum(4096)")
        db.rawQuery("PRAGMA wal_checkpoint(TRUNCATE)", null).use { it.moveToFirst() }
        storageBytesOnDisk()
    }

    // Only physical allocation changes. No logical recovery row is removed.
    internal fun reclaimUnusedStorage(workspaceKey: String, baselineBytes: Long,
        idleSavings: Long? = null, allowRewrite: Boolean = true, onStage: (StorageMaintenancePhase) -> Unit): StorageMaintenanceResult = tracedSnapshotMonitor("storageReclaim") {
        val database = writableDatabase
        check(!database.inTransaction())
        fun scalar(pragma: String): Long = database.rawQuery("PRAGMA $pragma", null).use {
            check(it.moveToFirst()); it.getLong(0)
        }
        fun checkpoint() {
            database.rawQuery("PRAGMA wal_checkpoint(TRUNCATE)", null).use {
                check(it.moveToFirst() && it.getInt(0) == 0) { "SQLite checkpoint is busy." }
            }
        }
        val before = baselineBytes.takeIf { it >= 0L } ?: storageBytesOnDisk()
        onStage(StorageMaintenancePhase.CHECKPOINT)
        checkpoint()
        onStage(StorageMaintenancePhase.MEASURING)
        val pageBytes = scalar("page_size")
        val freeBytes = scalar("freelist_count") * pageBytes
        val logical = scalar("page_count") * pageBytes
        val tail = (databaseFile.length() - logical).coerceAtLeast(0L)
        android.util.Log.i("StorageReclaim", "logicalBytes=$logical fileBytes=${databaseFile.length()} tailBytes=$tail freePageBytes=$freeBytes")
        // Smaller frames can leave partial pages that freelist_count cannot see.
        val threshold = (databaseFile.length() / 20L).coerceIn(32L * 1024L, 16L * 1024L * 1024L)
        val rewrite = if (idleSavings == null) freeBytes + tail >= 8L * 1024L * 1024L
            else allowRewrite && (freeBytes + tail >= threshold || idleSavings >= threshold)
        if (rewrite) {
            val available = android.os.StatFs(requireNotNull(databaseFile.parentFile).path).availableBytes
            val dbBytes = databaseFile.length()
            if (dbBytes > (available - 64L * 1024L * 1024L).coerceAtLeast(0L) / 2L) {
                android.util.Log.i("StorageReclaim",
                    "stage=post_checkpoint decision=rewrite_deferred_disk dbLogicalBytes=$dbBytes freePageBytes=$freeBytes volumeAvailableBytes=$available")
                throw StorageMaintenanceInsufficientSpace()
            }
            android.util.Log.i("StorageReclaim",
                "stage=post_checkpoint decision=rewrite_requested dbLogicalBytes=$dbBytes freePageBytes=$freeBytes volumeAvailableBytes=$available")
            onStage(StorageMaintenancePhase.VACUUM)
            database.execSQL("VACUUM")
            onStage(StorageMaintenancePhase.FINAL_CHECKPOINT)
            checkpoint()
            android.util.Log.i("StorageReclaim", "stage=post_rewrite_checkpoint decision=rewrite_finished")
        } else {
            android.util.Log.i("StorageReclaim", "stage=post_checkpoint decision=free_pages_below_threshold freePageBytes=$freeBytes")
        }
        if (idleSavings == null) withSnapshotWriteTransaction { finishStorageSweep(workspaceKey) }
        if (rewrite) withSnapshotWriteTransaction { acknowledgeIdleRewrite(database, workspaceKey) }
        checkpoint()
        onStage(StorageMaintenancePhase.FINAL_MEASURE)
        val after = storageBytesOnDisk()
        android.util.Log.i("StorageReclaim", "beforeBytes=$before afterBytes=$after freePageBytes=$freeBytes")
        StorageMaintenanceResult(before, after, freeBytes)
    }

"####;

const STORAGE_REPOSITORY: &str = r####"    private val mutableStorageMaintenance = MutableStateFlow(StorageMaintenanceState())
    internal val storageMaintenanceState = mutableStorageMaintenance.asStateFlow()
    private val mutableStorageBackgroundReady = MutableStateFlow(false)
    internal val storageBackgroundReady = mutableStorageBackgroundReady.asStateFlow()
    @Volatile internal var storageInvocation = 0L
        private set
    @Synchronized
    internal fun reportStorageService(token: Long, ready: Boolean) {
        if (token == storageInvocation) mutableStorageBackgroundReady.value = ready && explicitMaintenanceRunning()
    }
    @Volatile private var lastManualStorageEnd = 0L
    private fun explicitMaintenanceRunning() = mutableStorageMaintenance.value.phase.running

    // Called only while holding writeMutex. Never promote a current-only stamp
    // to a global preflight, and publish receipts only after the SQLite commit.
    private fun <T> guardedStorageStep(owner: String, previousProof: PersistPreflightStamp? = null,
        remember: (PersistPreflightStamp?) -> Unit = {}, action: () -> T): T {
        check(owner == activeWorkspaceKey && futureSchemaVersion == null &&
            persistenceWriteBlockedReason == null && !loadedFromRecoveryCandidate)
        var checkedProof: PersistPreflightStamp? = null
        val files = workspaceFiles(owner)
        fun stamp() = PersistPreflightStamp(stateDatabase.snapshotWriteStamp(),
            persistFileStamp(files.state), persistFileStamp(files.backup))
        val fullProof = verifiedWritePreflight?.takeIf { it.first == owner }?.second
        verifiedWritePreflight = null
        var nextFull: PersistPreflightStamp? = null
        val current = stateDatabase.withSnapshotWriteTransaction {
            val before = stamp()
            if (before != fullProof && before != previousProof) {
                futureSchemaVersionOnAnySurface(owner, currentOnlyForLocalWrite = true)?.let {
                    throw LocalSnapshotSchemaException(it)
                }
            }
            val batch = action()
            val after = stamp()
            val checked = after.takeIf { before.primary == it.primary && before.backup == it.backup }
            // A current-only preflight never becomes a global write receipt.
            if (before == fullProof) nextFull = checked
            checkedProof = checked
            batch
        }
        nextFull?.let { verifiedWritePreflight = owner to it }
        remember(checkedProof)
        return current
    }

    private val mutableStorageInfo = kotlinx.coroutines.flow.MutableStateFlow<LocalStorageInfo?>(null)
    internal val storageInfo = mutableStorageInfo.asStateFlow()
    // Never wait for cooling while holding writeMutex, a database monitor
    // or an SQLite transaction. The OS owns device-specific thresholds.
    @Volatile private var storageThermalAt = -5_000L
    @Volatile private var lastStorageThermal = 0
    private fun storageThermalStatus(fresh: Boolean = false): Int {
        if (android.os.Build.VERSION.SDK_INT < 29) return 0
        val now = android.os.SystemClock.elapsedRealtime()
        if (fresh || now - storageThermalAt >= 2500L) {
            lastStorageThermal = runCatching {
                val power = appContext.getSystemService(android.content.Context.POWER_SERVICE) as android.os.PowerManager
                power.currentThermalStatus
            }.getOrDefault(1)
            storageThermalAt = now
        }
        return lastStorageThermal
    }

    @Volatile private var pauseStorage = false
    internal fun pauseStorageMaintenance() {
        val phase = mutableStorageMaintenance.value.phase
        if (phase == StorageMaintenancePhase.HISTORY || phase == StorageMaintenancePhase.WAITING ||
            phase == StorageMaintenancePhase.COOLING) pauseStorage = true
    }

    internal fun refreshStorageInfo() {
        scope.launch {
            initializationJob.join()
            val owner = activeWorkspaceKey
            if (explicitMaintenanceRunning()) return@launch
            writeMutex.lock()
            try {
                if (owner == activeWorkspaceKey && !explicitMaintenanceRunning()) {
                    mutableStorageInfo.value = runCatching { stateDatabase.storageInfo(owner) }.getOrNull()
                }
            } finally { writeMutex.unlock() }
        }
    }

    @Synchronized
    internal fun startStorageMaintenance() {
        if (mutableStorageMaintenance.value.phase.running) return
        pauseStorage = false
        mutableStorageBackgroundReady.value = false
        storageInvocation = android.os.SystemClock.elapsedRealtimeNanos().coerceAtLeast(1L)
        mutableStorageMaintenance.value = StorageMaintenanceState(StorageMaintenancePhase.WAITING)
        // Only the explicit foreground button reaches this call.
        StorageMaintenanceService.watch(appContext, storageInvocation)
        val owner = activeWorkspaceKey
        scope.launch {
            var terminal = StorageMaintenanceState(StorageMaintenancePhase.FAILED)
            var progress: StorageSweepProgress? = null
            var previousProof: PersistPreflightStamp? = null
            try {
                initializationJob.join()
                var before: ByteArray? = null
                var total: Long? = null
                var checkedAt = android.os.SystemClock.elapsedRealtime()
                var displayedAt = 0L
                var lastWork = 0L
                var coolingSince: Long? = null
                while (true) {
                    if (pauseStorage) {
                        terminal = StorageMaintenanceState(StorageMaintenancePhase.PAUSED, progress = progress)
                        break
                    }
                    val tick = android.os.SystemClock.elapsedRealtime()
                    val status = storageThermalStatus()
                    val pace = stateDatabase.storageDelay(status, lastWork, tick - (coolingSince ?: tick))
                    if (pace == -1L) {
                        if (coolingSince == null) coolingSince = tick
                        mutableStorageMaintenance.value = StorageMaintenanceState(StorageMaintenancePhase.COOLING, progress = progress)
                        delay(1000L)
                        continue
                    }
                    if (pace < 0L) {
                        pauseStorage = true
                        terminal = StorageMaintenanceState(StorageMaintenancePhase.HOT, progress = progress)
                        break
                    }
                    if (coolingSince != null) {
                        displayedAt = 0L
                        coolingSince = null
                        mutableStorageMaintenance.value = StorageMaintenanceState(StorageMaintenancePhase.WAITING, progress = progress)
                    }
                    if (pace > 0L) delay(pace)
                    val workStarted = android.os.SystemClock.elapsedRealtime()
                    writeMutex.lock()
                    try {
                        if (activeWorkspaceKey != owner || futureSchemaVersion != null ||
                            persistenceWriteBlockedReason != null || loadedFromRecoveryCandidate) {
                            terminal = StorageMaintenanceState(StorageMaintenancePhase.BLOCKED)
                            break
                        }
                        if (before == null) {
                            mutableStorageInfo.value = stateDatabase.storageInfo(owner)
                            before = stateDatabase.storageEvidence(owner)
                        }
                        if (storageThermalStatus() >= 3) continue
                        if (pauseStorage) {
                            terminal = StorageMaintenanceState(StorageMaintenancePhase.PAUSED, progress = progress)
                            break
                        }
                        val current = guardedStorageStep(owner, previousProof, { previousProof = it }) {
                            stateDatabase.runStorageBatch(owner)
                        }
                        val now = android.os.SystemClock.elapsedRealtime()
                        if (total == null) total = current.examined + stateDatabase.storageRemainder(owner, current)
                        if (now - checkedAt >= 30_000L && !current.complete) {
                            stateDatabase.storageCheckpoint()
                            checkedAt = now
                        }
                        progress = current.copy(total = checkNotNull(total), bytes = stateDatabase.storageBytesOnDisk())
                        if (now - displayedAt >= 350L || current.complete) {
                            mutableStorageMaintenance.value = StorageMaintenanceState(StorageMaintenancePhase.HISTORY, progress = progress)
                            displayedAt = now
                        }
                        if (pauseStorage) {
                            terminal = StorageMaintenanceState(StorageMaintenancePhase.PAUSED, progress = progress)
                            break
                        }
                        if (current.complete) {
                            // A completed conversion cursor can still need a physical
                            // rewrite. Leave it intact until the device is cool enough.
                            if (storageThermalStatus(fresh = true) >= 3) continue
                            verifiedWritePreflight = null
                            val result = stateDatabase.reclaimUnusedStorage(owner, current.baselineBytes) { phase ->
                                mutableStorageMaintenance.value = StorageMaintenanceState(phase, progress = progress)
                            }
                            mutableStorageMaintenance.value = StorageMaintenanceState(StorageMaintenancePhase.VERIFYING, progress = progress)
                            val unchanged = checkNotNull(before).contentEquals(stateDatabase.storageEvidence(owner))
                            mutableStorageInfo.value = stateDatabase.storageInfo(owner)
                            terminal = StorageMaintenanceState(
                                if (!unchanged) StorageMaintenancePhase.CHANGED
                                else if (result.afterBytes < result.beforeBytes) StorageMaintenancePhase.DONE
                                else StorageMaintenancePhase.NO_GAIN, result, progress)
                            break
                        }
                    } finally {
                        writeMutex.unlock()
                    }
                    lastWork = android.os.SystemClock.elapsedRealtime() - workStarted
                    kotlinx.coroutines.yield()
                }
            } catch (failure: StorageMaintenanceInsufficientMemory) {
                terminal = StorageMaintenanceState(StorageMaintenancePhase.INSUFFICIENT_MEMORY, progress = progress)
            } catch (failure: StorageMaintenanceInsufficientSpace) {
                terminal = StorageMaintenanceState(StorageMaintenancePhase.INSUFFICIENT_SPACE, progress = progress)
            } catch (failure: android.database.sqlite.SQLiteFullException) {
                terminal = StorageMaintenanceState(StorageMaintenancePhase.INSUFFICIENT_SPACE, progress = progress)
            } catch (failure: LocalSnapshotSchemaException) {
                terminal = StorageMaintenanceState(StorageMaintenancePhase.BLOCKED, progress = progress)
            } catch (failure: LocalSnapshotRecoveryException) {
                terminal = StorageMaintenanceState(StorageMaintenancePhase.BLOCKED, progress = progress)
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (failure: Exception) {
                terminal = StorageMaintenanceState(StorageMaintenancePhase.FAILED, progress = progress)
                Log.w("StorageReclaim", "Storage maintenance deferred", failure)
            } finally {
                // Publish the time before the terminal phase releases idle work.
                lastManualStorageEnd = android.os.SystemClock.elapsedRealtime()
                synchronized(this@TimerRepository) {
                    mutableStorageMaintenance.value = terminal
                    mutableStorageBackgroundReady.value = false
                }
                refreshStorageInfo()
            }
        }
    }

"####;

const STORAGE_STATE: &str = r####"

internal enum class StorageMaintenancePhase(val running: Boolean) {
    IDLE(false), WAITING(true), HISTORY(true), CHECKPOINT(true), MEASURING(true),
    VACUUM(true), FINAL_CHECKPOINT(true), FINAL_MEASURE(true), VERIFYING(true),
    COOLING(true), HOT(false), PAUSED(false), CHANGED(false),
    DONE(false), NO_GAIN(false), BUSY(false), BLOCKED(false),
    INSUFFICIENT_SPACE(false), INSUFFICIENT_MEMORY(false), FAILED(false)
}

internal data class LocalStorageInfo(
    val owner: String, val bytes: Long, val current: Long, val all: Long, val raw: Long,
    val legacyBlocks: Long, val shared: Long, val quarantined: Long, val files: Int,
    val mediaBytes: Long, val pending: Boolean, val examined: Long, val rewritten: Long
)

internal data class StorageMaintenanceResult(
    val beforeBytes: Long,
    val afterBytes: Long,
    val freePageBytes: Long
)

internal data class StorageSweepProgress(
    val throughId: Long, val afterId: Long, val examined: Long, val rewritten: Long, val baselineBytes: Long,
    val total: Long = 0L, val bytes: Long = 0L
) {
    val complete: Boolean get() = afterId == throughId
}

internal data class StorageMaintenanceState(
    val phase: StorageMaintenancePhase = StorageMaintenancePhase.IDLE,
    val result: StorageMaintenanceResult? = null,
    val progress: StorageSweepProgress? = null
)

internal class StorageGroupNotSmaller(val through: Long) : IllegalStateException()
internal class StorageMaintenanceInsufficientMemory : IllegalStateException("Insufficient memory for large history packing.")
internal class StorageMaintenanceInsufficientSpace : IllegalStateException("Insufficient free space for safe SQLite compaction.")
"####;

#[cfg(test)]
mod physical_storage_regression {
    use super::*;

    #[test]
    fn vacuum_reclaims_free_pages_without_changing_recovery_rows() {
        let path = std::env::temp_dir().join(format!("tenrate-storage-{}-{}.db", std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let db = rusqlite::Connection::open(&path).unwrap();
        db.execute_batch("CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY, payload TEXT NOT NULL); CREATE TABLE current_snapshot(id TEXT PRIMARY KEY, payload TEXT NOT NULL); INSERT INTO current_snapshot VALUES('guest','current'); INSERT INTO snapshot_history VALUES(7,'retained'); CREATE TABLE fixture(payload BLOB); INSERT INTO fixture VALUES(zeroblob(16777216)); DROP TABLE fixture;").unwrap();
        let before = std::fs::metadata(&path).unwrap().len();
        db.execute_batch("VACUUM").unwrap();
        let after = std::fs::metadata(&path).unwrap().len();
        assert!(before > after + 8 * 1024 * 1024, "physical space was not reclaimed");
        assert_eq!(db.query_row("SELECT payload FROM snapshot_history WHERE id=7", [], |r| r.get::<_, String>(0)).unwrap(), "retained");
        assert_eq!(db.query_row("SELECT payload FROM current_snapshot WHERE id='guest'", [], |r| r.get::<_, String>(0)).unwrap(), "current");
        drop(db);
        std::fs::remove_file(path).unwrap();
        assert!(STORAGE_DATABASE.contains("database.execSQL(\"VACUUM\")"));
    }
}
