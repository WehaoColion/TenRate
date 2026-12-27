// v3.0.2.46 - Separate accepted Back, durable receipt and navigation diagnostics.
// v3.0.2.15 - Keep the queue alive after isolated cancellation and log active stalled operations.
// v3.0.2.15 - Bound hierarchy queue admission without cancelling accepted durable writes.
// v3.0.2.13 - Bind autosave receipts to their exact queue epoch and time durable exits.
// v2.23.2.51 - Drop interleaved stale draft writes before they reach full-snapshot IO.
// v2.23.2.35 - Hand off a committed exit before disposal can enqueue it again.
// v2.23.2.30 - Leave untouched document visits without adding a storage barrier.
// v2.23.2.27 - Complete retained document exit saves after editor disposal.
// v2.23.2.1 - Coalesce adjacent draft autosaves without crossing durable barriers.
// Android implementation and JVM state tests are authored in this Rust generator.

const VIEW_MODEL: &str = "com/ofairyo/gridtimer/ui/TimerViewModel.kt";
const EDITOR: &str = "com/ofairyo/gridtimer/ui/SmartisanNoteUi.kt";
const DOCUMENT: &str = "com/ofairyo/gridtimer/ui/NoteDocumentEditor.kt";
const REPOSITORY: &str = "com/ofairyo/gridtimer/data/TimerRepository.kt";

pub fn render(path: &str, base: &str) -> Result<String, String> {
    let mut source = base.to_owned();
    match path {
        VIEW_MODEL => {
            let start = source
                .find("internal class NoteMutationDrainController(")
                .ok_or("missing note mutation controller")?;
            let end = source[start..]
                .find("class TimerViewModel(application:")
                .map(|offset| start + offset)
                .ok_or("missing note controller end")?;
            source.replace_range(start..end, CONTROLLER);
            replace(&mut source,
                "    private val noteMutationController = NoteMutationDrainController(noteMutationScope) { throwable ->",
                "    private val noteMutationController = NoteMutationDrainController(\n        noteMutationScope,\n        reportSlowOperation = { phase, millis ->\n            Log.w(\"NoteSaveLatency\", \"phase=$phase durationMs=$millis\")\n        }\n    ) { throwable ->")?;
            replace(&mut source,
                "    fun upsertNoteAndFlush(\n",
                "    fun noteMutationEpoch(): Long = noteMutationController.mutationEpoch()\n\n    fun upsertNoteAndFlush(\n")?;
            replace(
                &mut source,
                "    fun upsertNoteAndFlush(\n",
                &format!("{AUTOSAVE}{CAPTURED_SAVE}    fun upsertNoteAndFlush(\n"),
            )?;
            replace(&mut source,
                "        val sealedBase = appData.value.notes.firstOrNull { persisted ->\n            persisted.id == baseNote.id && persisted.hasAeadCiphertextRecoveryEnvelope()\n        } ?: noteForPersistence(baseNote, workspaceKey) ?: return null",
                "        val sealedBase = draftBaseForPersistence(baseNote, workspaceKey) ?: return null")?;
        }
        EDITOR => {
            let start = source
                .find("    val autoSaveDelayMillis = if (richTextEnabled)")
                .ok_or("missing note autosave effect")?;
            let end = source[start..]
                .find("    fun persistLatestDraft(")
                .map(|offset| start + offset)
                .ok_or("missing note autosave effect end")?;
            let effect = source[start..end].to_owned();
            let mut updated = effect.clone();
            replace(
                &mut updated,
                "            viewModel.upsertNote(\n",
                "            viewModel.upsertNoteAutosave(\n",
            )?;
            source.replace_range(start..end, &updated);
            replace(&mut source,
                "    val lastDurableExitDraft = remember(note.id) { mutableStateOf<NoteEntry?>(null) }",
                "    val lastDurableExitDraft = remember(note.id) { mutableStateOf<NoteEntry?>(null) }\n    val editorSaveCallbackActive = remember(note.id, editorSessionId) { java.util.concurrent.atomic.AtomicBoolean(true) }\n    DisposableEffect(editorSaveCallbackActive) {\n        onDispose { editorSaveCallbackActive.set(false) }\n    }")?;
            let start = source
                .find("    fun persistLatestDraft(\n")
                .ok_or("missing durable draft capture")?;
            let end = source[start..]
                .find("    fun beginRichCommit(")
                .map(|offset| start + offset)
                .ok_or("missing durable draft capture end")?;
            let mut save = source[start..end].to_owned();
            replace(&mut save, "        val completePersistence: (Boolean) -> Unit = { persisted ->\n            if (persisted) {",
                "        val completePersistence: (Boolean) -> Unit = completion@ { saved ->\n            if (!editorSaveCallbackActive.get() || latestNote.id != candidate.id) return@completion\n            val persisted = saved && viewModel.currentWorkspaceKey() == editorWorkspaceKey\n            if (persisted) {")?;
            replace(&mut save,
                "        val completeNotePersistence: (com.ofairyo.gridtimer.data.NoteSaveResult) -> Unit = { result ->\n            if (result.journaledForRecovery) {",
                "        val completeNotePersistence: (com.ofairyo.gridtimer.data.NoteSaveResult) -> Unit = noteCompletion@ { result ->\n            if (!editorSaveCallbackActive.get() || latestNote.id != candidate.id) return@noteCompletion\n            if (viewModel.currentWorkspaceKey() != editorWorkspaceKey) {\n                completePersistence(false)\n                return@noteCompletion\n            }\n            if (result.journaledForRecovery) {")?;
            source.replace_range(start..end, &save);
            replace(&mut source, "        ) { created, message ->\n            versionCreationBusy = false",
                "        ) { created, message ->\n            if (!editorSaveCallbackActive.get() || viewModel.currentWorkspaceKey() != editorWorkspaceKey) {\n                return@createNextNoteVersion\n            }\n            versionCreationBusy = false")?;
        }
        DOCUMENT => {
            replace(&mut source,
                "    val titleText = mutableStateOf(initial.title)",
                "    // Keep the editor projection captured at entry; display normalization\n    // and cursor/selection state are not persisted edits.\n    val initialContentSnapshot = initial.copy(activeTextBlockId = null, selections = emptyMap())\n    val titleText = mutableStateOf(initial.title)")?;
            replace(&mut source,
                "    private var observedAttachmentIds: Set<String>? = null",
                "    fun canLeaveUnmodified(\n        current: NoteDraftState,\n        requiresBlankDeletion: Boolean,\n        workspaceMatches: Boolean\n    ): Boolean = exitSaveGate.canLeaveUnmodified(\n        entryContent = initialContentSnapshot,\n        currentContent = current.copy(activeTextBlockId = null, selections = emptyMap()),\n        editGeneration = saveRequestGeneration.value,\n        requiresBlankDeletion = requiresBlankDeletion,\n        workspaceMatches = workspaceMatches,\n        pendingRevisionRestore = pendingRevisionRestore.value != null\n    )\n\n    private var observedAttachmentIds: Set<String>? = null")?;
            // Merely opening an old/plain/empty document must not persist the
            // editable Markdown/empty-block projection produced for display.
            let autosave_start = source
                .find("    LaunchedEffect(\n        titleText,")
                .ok_or("missing document autosave")?;
            let autosave_end = source[autosave_start..]
                .find("    val editorAccent =")
                .map(|offset| autosave_start + offset)
                .ok_or("missing document autosave end")?;
            let mut autosave = source[autosave_start..autosave_end].to_owned();
            replace(&mut autosave,
                "        val document = NoteDocument(",
                "        if (editorSession.canLeaveUnmodified(\n                current = currentDraftState(),\n                requiresBlankDeletion = false,\n                workspaceMatches = viewModel.currentWorkspaceKey() == editorWorkspaceKey\n            )) return@LaunchedEffect\n        val document = NoteDocument(")?;
            source.replace_range(autosave_start..autosave_end, &autosave);
            let persistence_start = source
                .find("    fun persistLatestDraft(\n")
                .ok_or("missing document exit persistence")?;
            let persistence_end = source[persistence_start..]
                .find("    val latestExitPersistence")
                .map(|offset| persistence_start + offset)
                .ok_or("missing document exit persistence end")?;
            let mut persistence = source[persistence_start..persistence_end].to_owned();
            replace(&mut persistence,
                "        val currentBlocks = materializedTextBlocks()",
                "        // An unchanged visit owns no new write. Do not claim a durable\n        // receipt or wait for storage work owned by other callers. Any accepted\n        // edit/save/restore in this session still takes the durable path below.\n        val visitNeedsBlankDeletion = deleteBlankDraft && blankDraftDeletionEligibleAtEntry &&\n            !blankDraftDeleted.value\n        if (saveRequestGeneration == 0L && editorSession.canLeaveUnmodified(\n                current = currentDraftState(),\n                requiresBlankDeletion = visitNeedsBlankDeletion,\n                workspaceMatches = viewModel.currentWorkspaceKey() == editorWorkspaceKey\n            )) {\n            onComplete(true)\n            return\n        }\n        val currentBlocks = materializedTextBlocks()")?;
            replace(&mut persistence,
                "            content = document.toStorageContent(),",
                "            content = editorSession.documentAutosave?.contentFor(document) ?: document.toStorageContent(),")?;
            source.replace_range(persistence_start..persistence_end, &persistence);
            replace(&mut source,
                "    val isSavingDraft = mutableStateOf(false)",
                "    val isSavingDraft = mutableStateOf(false)\n    var documentAutosave: DocumentAutosaveReceipt? = null\n    val exitSaveGate = NoteEditorExitSaveGate<NoteEntry>()")?;
            replace(&mut source,
                "    DisposableEffect(lifecycleOwner, note.id) {",
                "    DisposableEffect(viewModel, editorSession) {\n        val leaveDocument = viewModel.enterDocumentEditor()\n        onDispose { leaveDocument() }\n    }\n\n    DisposableEffect(lifecycleOwner, note.id) {")?;
            replace(&mut source,
                "            viewModel.upsertNote(\n                nextNote,\n                expectedWorkspaceKey = editorWorkspaceKey,",
                "            viewModel.upsertNoteAutosave(\n                nextNote,\n                expectedWorkspaceKey = editorWorkspaceKey,")?;
            replace(&mut source,
                "    val blankDraftDeletionEligibleAtEntry = editorSession.blankDraftDeletionEligibleAtEntry",
                "    val editorSaveCallbackActive = remember(note.id, editorSession) { java.util.concurrent.atomic.AtomicBoolean(true) }\n    DisposableEffect(editorSaveCallbackActive) {\n        onDispose { editorSaveCallbackActive.set(false) }\n    }\n    val blankDraftDeletionEligibleAtEntry = editorSession.blankDraftDeletionEligibleAtEntry")?;
            replace(&mut source,
                "                    if (requestGeneration == saveRequestGeneration) {\n                        saveState = if (saved) {",
                "                    if (editorSaveCallbackActive.get() && viewModel.currentWorkspaceKey() == editorWorkspaceKey && requestGeneration == saveRequestGeneration) {\n                        saveState = if (saved) {")?;
            replace(&mut source,
                "        val completePersistence: (Boolean) -> Unit = { persisted ->\n            if (persistenceGeneration == saveRequestGeneration) {",
                "        // This callback belongs to the retained document session. Completing it\n        // must not depend on the disposed composition still being alive. UI delivery\n        // is checked by the exit request ticket after the session state is settled.\n        val completePersistence: (Boolean) -> Unit = { saved ->\n            val persisted = saved && viewModel.currentWorkspaceKey() == editorWorkspaceKey\n            if (persistenceGeneration == saveRequestGeneration) {")?;
            replace(&mut source,
                "        saveState = DocumentEditorSaveState.SAVING\n        saveRequestGeneration += 1L\n        val persistenceGeneration = saveRequestGeneration",
                "        val persistenceTicket = editorSession.exitSaveGate.beginPersistence(\n            draft = candidate,\n            requiresBlankDeletion = needsBlankDeletion,\n            queueEpoch = viewModel.noteMutationEpoch(),\n            onComplete = onComplete\n        ) ?: return\n        saveState = DocumentEditorSaveState.SAVING\n        saveRequestGeneration += 1L\n        val persistenceGeneration = saveRequestGeneration")?;
            replace(&mut source,
                "        val completePersistence: (Boolean) -> Unit = { saved ->\n            val persisted = saved && viewModel.currentWorkspaceKey() == editorWorkspaceKey\n            if (persistenceGeneration == saveRequestGeneration) {",
                "        val completePersistence: (Boolean) -> Unit = { saved ->\n            val completion = editorSession.exitSaveGate.completePersistence(\n                ticket = persistenceTicket,\n                saved = saved,\n                workspaceMatches = viewModel.currentWorkspaceKey() == editorWorkspaceKey\n            )\n            val persisted = completion.savedLocally\n            if (completion.accepted && completion.latest && persistenceGeneration == saveRequestGeneration) {")?;
            replace(&mut source,
                "            onComplete(persisted)\n        }\n        when (\n            resolveSmartisanNoteExitAction(\n                base = latestNote,",
                "            completion.deliver()\n        }\n        when (\n            resolveSmartisanNoteExitAction(\n                base = latestNote,")?;
            replace(&mut source,
                "        val alreadyDurable = committed != null &&\n            resolveSmartisanNoteExitAction(\n                base = committed,\n                candidate = candidate,\n                deleteBlankDraft = false\n            ) == SmartisanNoteExitAction.Noop\n        if (alreadyDurable && !needsBlankDeletion) {",
                "        // Compare the complete NoteEntry, including non-text blocks and\n        // protection/history metadata. A text-only projection cannot prove this\n        // captured document is durable.\n        val alreadyDurable = editorSession.exitSaveGate.canSkipDurableExit(\n            cachedDraft = committed,\n            visibleDraft = latestNote,\n            candidate = candidate,\n            queueEpoch = viewModel.noteMutationEpoch()\n        )\n        if (alreadyDurable && !needsBlankDeletion &&\n            viewModel.currentWorkspaceKey() == editorWorkspaceKey &&\n            viewModel.appData.value.notes.firstOrNull { it.id == candidate.id } == candidate) {")?;
            replace(&mut source,
                "        when (\n            resolveSmartisanNoteExitAction(\n                base = latestNote,\n                candidate = candidate,\n                deleteBlankDraft = deleteBlankDraft && blankDraftDeletionEligibleAtEntry\n            )\n        ) {",
                "        val requestedExitAction = resolveSmartisanNoteExitAction(\n            base = latestNote,\n            candidate = candidate,\n            deleteBlankDraft = deleteBlankDraft && blankDraftDeletionEligibleAtEntry\n        )\n        // A queued autosave or explicit mutation can change the repository before\n        // this request runs. Only the verified fast path above may omit a captured\n        // upsert; an uncertain Noop must never flush an unrelated predecessor.\n        val exitAction = if (requestedExitAction == SmartisanNoteExitAction.Noop)\n            SmartisanNoteExitAction.SaveAndFlush else requestedExitAction\n        when (exitAction) {")?;
            replace(&mut source,
                "                onComplete = completePersistence\n            )\n        }\n    }\n\n    val latestExitPersistence",
                "                onComplete = completePersistence\n            )\n        }\n        // Bind the actual queue epoch after dispatch. Preparation can fail\n        // synchronously, in which case the completed ticket cannot be marked.\n        editorSession.exitSaveGate.markEnqueued(persistenceTicket, viewModel.noteMutationEpoch())\n    }\n\n    val latestExitPersistence")?;
            replace(&mut source, DOCUMENT_BACK_OLD, DOCUMENT_BACK_NEW)?;
        }
        REPOSITORY => {
            replace(&mut source, "    private suspend fun persistToWorkspace(workspaceKey: String, appData: AppData) {\n        withContext(Dispatchers.IO) {",
                "    private suspend fun persistToWorkspace(workspaceKey: String, appData: AppData) {\n        withContext(Dispatchers.IO) {\n            var stageStarted = System.nanoTime()\n            fun stageFinished(stage: String) {\n                recordNoteSaveStage(stage, stageStarted)\n                stageStarted = System.nanoTime()\n            }")?;
            replace(&mut source, "            val snapshotItemCount = persistedItemCount(snapshot)\n            val committedStamp =",
                "            val snapshotItemCount = persistedItemCount(snapshot)\n            stageFinished(\"snapshot_encode\")\n            val committedStamp =")?;
            replace(&mut source, "                // Preflight and the authoritative write share one primary transaction;",
                "                stageFinished(\"snapshot_preflight\")\n                // Preflight and the authoritative write share one primary transaction;")?;
            replace(&mut source, "            // Only publish the cache after commit AND successful recovery mirrors.",
                "            stageFinished(\"sqlite_commit\")\n            // Only publish the cache after commit AND successful recovery mirrors.")?;
            replace(&mut source, "                    message = \"Primary SQLite snapshot committed; recovery mirror refresh is deferred.\",\n                    throwable = throwable\n                )\n            }\n        }\n    }",
                "                    message = \"Primary SQLite snapshot committed; recovery mirror refresh is deferred.\",\n                    throwable = throwable\n                )\n            }\n            stageFinished(\"recovery_mirror\")\n        }\n    }")?;
            replace(&mut source, "    private suspend fun persistToWorkspace(workspaceKey: String, appData: AppData) {",
                &format!("{STAGE_DIAGNOSTIC}    private suspend fun persistToWorkspace(workspaceKey: String, appData: AppData) {{"))?;
            instrument_write_wait(&mut source,
                "    suspend fun createNextNoteVersionDurably(",
                "    private suspend fun redactEncryptedNoteRecoveryCopies(",
                "        withContext(NonCancellable + Dispatchers.Default) {\n            writeMutex.withLock {",
                "        val writeWaitStarted = System.nanoTime()\n        withContext(NonCancellable + Dispatchers.Default) {\n            writeMutex.withLock {\n                recordNoteSaveStage(\"version_write_lock\", writeWaitStarted)")?;
            instrument_write_wait(&mut source,
                "    private suspend fun updateDataDetailed(",
                "    // Sanitization remains authoritative.",
                "        writeMutex.withLock {",
                "        val writeWaitStarted = System.nanoTime()\n        writeMutex.withLock {\n            if (noteMutationId != null) recordNoteSaveStage(\"draft_write_lock\", writeWaitStarted)")?;
        }
        _ => {}
    }
    Ok(source)
}

fn replace(source: &mut String, old: &str, new: &str) -> Result<(), String> {
    if source.matches(old).count() != 1 {
        return Err(format!("note save queue anchor is not unique: {old}"));
    }
    *source = source.replacen(old, new, 1);
    Ok(())
}

fn instrument_write_wait(
    source: &mut String,
    start: &str,
    end: &str,
    old: &str,
    new: &str,
) -> Result<(), String> {
    let from = source
        .find(start)
        .ok_or_else(|| format!("missing {start}"))?;
    let to = source[from..]
        .find(end)
        .map(|offset| from + offset)
        .ok_or_else(|| format!("missing {end}"))?;
    let mut section = source[from..to].to_owned();
    replace(&mut section, old, new)?;
    source.replace_range(from..to, &section);
    Ok(())
}

const STAGE_DIAGNOSTIC: &str = r####"    // Bounded slow-operation diagnostics contain only a fixed phase and duration.
    // Never record note text, note identifiers, workspace/account identity or credentials.
    private fun recordNoteSaveStage(stage: String, startedNanos: Long) {
        val elapsedMillis = ((System.nanoTime() - startedNanos).coerceAtLeast(0L) / 1_000_000L)
        if (elapsedMillis < 1_000L) return
        logDiagnosticEvent(
            category = "notes.local_save.latency",
            message = "phase=$stage durationMs=$elapsedMillis"
        )
    }

"####;

const AUTOSAVE: &str = r####"    // Only the editor debounce uses replacement semantics. Explicit saves, local
    // versions, deletion, protection transitions and lifecycle flushes stay FIFO barriers.
    internal fun enterDocumentEditor(): () -> Unit = repository.enterDocumentEditor()

    fun upsertNoteAutosave(
        note: NoteEntry,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        onDurableEpoch: ((Long) -> Unit)? = null,
        onAdmitted: ((Long) -> Unit)? = null,
        onDocumentCommit: ((NoteEntry) -> Unit)? = null,
        onComplete: (Boolean) -> Unit = {}
    ) {
        // Protected drafts must be sealed before the existing background lock can
        // revoke the session. Preserve that protection path and do not retain an
        // unsealed encrypted draft in a replaceable queue entry.
        if (note.encryption != null) {
            upsertNoteAndFlush(note, expectedWorkspaceKey, reason = "protected_document_autosave", onComplete = onComplete)
            return
        }
        var admittedEpoch: Long? = null
        val awaitOwnCommit = noteMutationController.enqueueEditorAutosave(expectedWorkspaceKey, note.id,
            onAcceptedEpoch = { admittedEpoch = it; onAdmitted?.invoke(it) }) {
            // Only a surviving draft reaches SQLite. Its UI receipt belongs to
            // this exact write, including storage and workspace failures.
            val persistedNote = noteForPersistence(note, expectedWorkspaceKey)
                ?: return@enqueueEditorAutosave NoteSaveResult.failed(NoteSaveFailure.SERIALIZATION_FAILED)
            repository.upsertNoteDurablyResult(persistedNote, expectedWorkspaceKey,
                reason = "document_autosave", onDocumentCommit = onDocumentCommit)
        }
        viewModelScope.launch {
            val saved = awaitOwnCommit() && currentWorkspaceKey() == expectedWorkspaceKey
            if (saved) admittedEpoch?.let { epoch -> onDurableEpoch?.invoke(epoch) }
            onComplete(saved)
        }
    }

"####;

const CAPTURED_SAVE: &str = r####"    private fun draftBaseForPersistence(base: NoteEntry, workspaceKey: String): NoteEntry? =
        appData.value.notes.firstOrNull { persisted ->
            persisted.id == base.id && persisted.hasAeadCiphertextRecoveryEnvelope()
        } ?: noteForPersistence(base, workspaceKey)

    fun upsertCapturedNoteAndFlushResult(
        note: NoteEntry,
        baseNote: NoteEntry,
        expectedWorkspaceKey: String,
        reason: String,
        editorSessionId: String,
        sequence: Long,
        requireCheckpoint: Boolean = true,
        draftWriteMutex: Mutex? = null,
        onComplete: (NoteSaveResult) -> Unit
    ) {
        if (currentWorkspaceKey() != expectedWorkspaceKey || note.id != baseNote.id) {
            onComplete(NoteSaveResult.failed(NoteSaveFailure.WORKSPACE_CHANGED))
            return
        }
        // Capture ciphertext before the lifecycle can revoke the unlock token.
        // The captured copy goes through the same FIFO as unprotected drafts.
        val protected = note.encryption != null
        val sealedNote = if (protected) noteForPersistence(note, expectedWorkspaceKey) else null
        val sealedBase = if (protected) draftBaseForPersistence(baseNote, expectedWorkspaceKey) else null
        if (protected && (sealedNote?.hasAeadCiphertextRecoveryEnvelope() != true || sealedBase == null)) {
            onComplete(NoteSaveResult.failed(NoteSaveFailure.FLUSH_FAILED))
            return
        }
        enqueueNoteSaveMutation(onComplete = { result ->
            if (currentWorkspaceKey() == expectedWorkspaceKey) onComplete(result)
            else onComplete(NoteSaveResult.failed(NoteSaveFailure.WORKSPACE_CHANGED))
        }) {
            if (currentWorkspaceKey() != expectedWorkspaceKey) {
                return@enqueueNoteSaveMutation NoteSaveResult.failed(NoteSaveFailure.WORKSPACE_CHANGED)
            }
            val persistedNote = sealedNote ?: noteForPersistence(note, expectedWorkspaceKey)
                ?: return@enqueueNoteSaveMutation NoteSaveResult.failed(NoteSaveFailure.SERIALIZATION_FAILED)
            val writeCheckpoint = {
                (sealedBase ?: draftBaseForPersistence(baseNote, expectedWorkspaceKey))?.let { base ->
                    repository.journalNoteDraft(expectedWorkspaceKey, base, persistedNote, editorSessionId, sequence)
                }
            }
            val checkpoint = if (draftWriteMutex == null) writeCheckpoint()
                else draftWriteMutex.withLock { writeCheckpoint() }
            val commit: suspend (NoteDraftJournalCheckpoint?) -> NoteSaveResult = { receipt ->
                repository.upsertNoteDurablyResult(
                    note = persistedNote,
                    expectedWorkspaceKey = expectedWorkspaceKey,
                    reason = reason,
                    draftCheckpoint = receipt
                )
            }
            if (requireCheckpoint) runRequiredNoteCheckpointSave({ checkpoint }, commit)
            else commit(checkpoint)
        }
    }

"####;

pub const CONTROLLER: &str = r####"internal class NoteMutationDrainController(
    private val scope: CoroutineScope,
    private val reportSlowOperation: ((String, Long) -> Unit)? = null,
    private val reportFailure: (Throwable) -> Unit
) {
    private class QueuedNoteMutation(
        var operation: suspend () -> NoteSaveResult,
        completion: CompletableDeferred<NoteSaveResult>,
        val autosaveKey: Pair<String, String>? = null
    ) {
        val completions = mutableListOf(completion)
        val queuedAtNanos = System.nanoTime()
        // Receipts move to the surviving draft; this mutation no longer owns a write.
        var supersededByNewer = false
    }

    private val lifecycleLock = Any()
    private val queue = Channel<QueuedNoteMutation>(
        capacity = Channel.BUFFERED,
        onUndeliveredElement = { settle(it, queueUnavailableResult()) }
    )
    // Only an adjacent, accepted, not-yet-started autosave can be replaced. This
    // reference is cleared by every explicit mutation and before execution starts.
    private var replaceableTail: QueuedNoteMutation? = null
    // Only queued autosaves after the last explicit barrier are eligible.
    // Keeping one pending mutation per note prevents interleaved A,B,A edits
    // from writing A's obsolete full-workspace snapshot twice.
    private val pendingAutosaves = mutableMapOf<Pair<String, String>, QueuedNoteMutation>()
    private var acceptedMutationEpoch = 0L
    fun mutationEpoch(): Long = synchronized(lifecycleLock) { acceptedMutationEpoch }
    private val shutdownRequested = AtomicBoolean(false)
    private val shutdownCompletion = CompletableDeferred<NoteSaveResult>()
    private data class RunningMutation(val kind: String, val startedNanos: Long)
    @Volatile private var runningMutation: RunningMutation? = null
    private val worker = scope.launch { runWorker() }

    private fun reportSlow(phase: String, startedNanos: Long) {
        val millis = (System.nanoTime() - startedNanos).coerceAtLeast(0L) / 1_000_000L
        if (millis >= 1_000L) reportSlowOperation?.invoke(phase, millis)
    }

    private suspend fun runWorker() {
        try {
            for (mutation in queue) {
                val operation = synchronized(lifecycleLock) {
                    if (replaceableTail === mutation) replaceableTail = null
                    mutation.autosaveKey?.let { key ->
                        if (pendingAutosaves[key] === mutation) pendingAutosaves.remove(key)
                    }
                    if (mutation.supersededByNewer) null else mutation.operation
                }
                // A superseded draft owns no independent receipt: all its waiters
                // have moved to the surviving queued draft, including on failure.
                if (operation == null) continue
                val kind = if (mutation.autosaveKey == null) "explicit" else "autosave"
                reportSlow("$kind.queue_wait", mutation.queuedAtNanos)
                val started = System.nanoTime()
                runningMutation = RunningMutation(kind, started)
                // A live stall must leave evidence even if the operation never returns.
                // Run on another dispatcher, never inside the writer or its mutex.
                val watchdog = scope.launch(kotlinx.coroutines.Dispatchers.Default) {
                    while (true) {
                        kotlinx.coroutines.delay(5_000L)
                        if (runningMutation?.startedNanos != started) break
                        reportSlow("$kind.operation_pending", started)
                    }
                }
                try {
                    val result = execute(mutation, operation)
                    reportSlow("$kind.operation", started)
                    settle(mutation, result)
                } finally {
                    runningMutation = null
                    watchdog.cancel()
                }
            }
        } finally {
            queue.close()
            synchronized(lifecycleLock) {
                replaceableTail = null
                pendingAutosaves.clear()
            }
            drainAbandonedMutations()
        }
    }

    private suspend fun execute(
        mutation: QueuedNoteMutation,
        operation: suspend () -> NoteSaveResult
    ): NoteSaveResult {
        return try {
            operation()
        } catch (cancellation: CancellationException) {
            val failed = NoteSaveResult.failed(
                NoteSaveFailure.QUEUE_UNAVAILABLE,
                "The note mutation worker was cancelled."
            )
            // A child operation may time out while the queue itself remains active.
            // Do not strand all later drafts by terminating a healthy worker.
            if (kotlinx.coroutines.currentCoroutineContext()[kotlinx.coroutines.Job]?.isActive == true) {
                reportFailure(cancellation)
                failed
            } else {
                settle(mutation, failed)
                throw cancellation
            }
        } catch (throwable: Throwable) {
            reportFailure(throwable)
            NoteSaveResult.failed(
                NoteSaveFailure.VERSION_REPAIR_FAILED,
                "${throwable::class.java.simpleName}: ${throwable.message.orEmpty()}"
            )
        }
    }

    private fun drainAbandonedMutations() {
        while (true) {
            val abandoned = queue.tryReceive().getOrNull() ?: break
            val failed = NoteSaveResult.failed(
                NoteSaveFailure.QUEUE_UNAVAILABLE,
                "The note mutation queue closed before this operation ran."
            )
            settle(abandoned, failed)
        }
    }

    private fun settle(mutation: QueuedNoteMutation, result: NoteSaveResult) {
        val completions = synchronized(lifecycleLock) {
            if (replaceableTail === mutation) replaceableTail = null
            mutation.completions.toList()
        }
        completions.forEach { it.complete(result) }
    }

    // Called under lifecycleLock. UNDISPATCHED reaches send before returning,
    // retaining the caller's order even when the bounded channel is full. Only
    // this independent IO admission job suspends; the editor never blocks or
    // drops an accepted final save because other notes are still being written.
    private fun admit(mutation: QueuedNoteMutation) {
        scope.launch(start = kotlinx.coroutines.CoroutineStart.UNDISPATCHED) {
            try {
                queue.send(mutation)
            } catch (cancellation: CancellationException) {
                settle(mutation, queueUnavailableResult())
                throw cancellation
            } catch (_: kotlinx.coroutines.channels.ClosedSendChannelException) {
                settle(mutation, queueUnavailableResult())
            } catch (throwable: Throwable) {
                settle(mutation, queueUnavailableResult())
                reportFailure(throwable)
            }
        }
    }

    fun enqueue(operation: suspend () -> NoteSaveResult): CompletableDeferred<NoteSaveResult> {
        val completion = CompletableDeferred<NoteSaveResult>()
        val queued = synchronized(lifecycleLock) {
            replaceableTail = null
            pendingAutosaves.clear() // No draft may be coalesced across this durable barrier.
            val accepted = !shutdownRequested.get() && worker.isActive
            if (accepted) {
                acceptedMutationEpoch += 1L
                admit(QueuedNoteMutation(operation = operation, completion = completion))
            }
            accepted
        }
        if (!queued) completion.complete(queueUnavailableResult())
        return completion
    }

    // A new hierarchy request has no unsaved document payload. It may expire
    // BEFORE it starts, but an admitted transaction must complete normally.
    // Keep FIFO order and leave all earlier edits untouched.
    fun enqueueHierarchy(
        maxQueueWaitMillis: Long = 10_000L,
        operation: suspend () -> NoteSaveResult
    ): CompletableDeferred<NoteSaveResult> {
        val phase = java.util.concurrent.atomic.AtomicInteger(0) // queued / running / expired
        val result = CompletableDeferred<NoteSaveResult>()
        val expired = NoteSaveResult.failed(NoteSaveFailure.QUEUE_UNAVAILABLE,
            "Hierarchy request expired before its transaction started.")
        val queuedAt = System.nanoTime()
        val queued = enqueue {
            if (!phase.compareAndSet(0, 1)) expired else operation()
        }
        val watchdog = scope.launch(kotlinx.coroutines.Dispatchers.Default) {
            kotlinx.coroutines.delay(maxQueueWaitMillis)
            if (phase.compareAndSet(0, 2)) {
                reportSlow("hierarchy.queue_deadline", queuedAt)
                runningMutation?.let { running ->
                    reportSlow("hierarchy.blocked_by.${running.kind}", running.startedNanos)
                }
                result.complete(expired)
            }
        }
        scope.launch {
            try {
                result.complete(queued.await())
            } finally {
                watchdog.cancel()
                if (!result.isCompleted) result.complete(queueUnavailableResult())
            }
        }.invokeOnCompletion {
            watchdog.cancel()
            if (!result.isCompleted) result.complete(queueUnavailableResult())
        }
        return result
    }

    // Queue waiters intentionally follow a replacement. An editor's "saved"
    // label and exit receipt, however, belong only to its own durable write.
    // Admit synchronously to preserve barrier ordering; no extra worker or IO.
    fun enqueueEditorAutosave(
        workspaceKey: String,
        noteId: String,
        onAcceptedEpoch: ((Long) -> Unit)? = null,
        operation: suspend () -> NoteSaveResult
    ): suspend () -> Boolean {
        val ownCommit = AtomicBoolean(false)
        val shared = enqueueAutosave(workspaceKey, noteId, onAcceptedEpoch) {
            operation().also { ownCommit.set(it.committed) }
        }
        return { shared.await().committed && ownCommit.get() }
    }

    fun enqueueAutosave(
        workspaceKey: String,
        noteId: String,
        onAcceptedEpoch: ((Long) -> Unit)? = null,
        operation: suspend () -> NoteSaveResult
    ): CompletableDeferred<NoteSaveResult> {
        val completion = CompletableDeferred<NoteSaveResult>()
        val key = workspaceKey to noteId
        val accepted = synchronized(lifecycleLock) {
            val admitted = if (shutdownRequested.get() || !worker.isActive || workspaceKey.isBlank() || noteId.isBlank()) {
                false
            } else {
                val previous = replaceableTail
                if (previous != null && previous.autosaveKey == key) {
                    previous.operation = operation
                    previous.completions.add(completion)
                    true
                } else {
                    val candidate = QueuedNoteMutation(operation, completion, key)
                    // Other notes' queued autosaves are not ordering barriers.
                    // Supersede only work which has not begun execution. FIFO
                    // stays intact for explicit save/version/delete/protection.
                    pendingAutosaves.remove(key)?.let { stale ->
                        stale.supersededByNewer = true
                        stale.operation = { queueUnavailableResult() } // Release captured stale draft.
                        candidate.completions.addAll(0, stale.completions)
                        stale.completions.clear()
                    }
                    pendingAutosaves[key] = candidate
                    replaceableTail = candidate
                    admit(candidate)
                    true
                }
            }
            if (admitted) acceptedMutationEpoch += 1L
            if (admitted) onAcceptedEpoch?.invoke(acceptedMutationEpoch)
            admitted
        }
        if (!accepted) completion.complete(queueUnavailableResult())
        return completion
    }

    private fun queueUnavailableResult(): NoteSaveResult = NoteSaveResult.failed(
        NoteSaveFailure.QUEUE_UNAVAILABLE,
        "The note mutation queue is closing, closed, or cancelled."
    )

    private suspend fun finishShutdown(
        flushOperation: suspend () -> NoteSaveResult,
        afterClosed: () -> Unit
    ) {
        var terminalResult = queueUnavailableResult()
        try {
            terminalResult = runFlushBarrier(flushOperation)
        } catch (cancellation: CancellationException) {
            throw cancellation
        } catch (throwable: Throwable) {
            reportFailure(throwable)
        } finally {
            withContext(NonCancellable + Dispatchers.IO) {
                queue.close()
                worker.join()
                runCatching(afterClosed).onFailure(reportFailure)
                shutdownCompletion.complete(terminalResult)
            }
        }
    }

    private suspend fun runFlushBarrier(
        flushOperation: suspend () -> NoteSaveResult
    ): NoteSaveResult {
        val flushCompletion = CompletableDeferred<NoteSaveResult>()
        queue.send(QueuedNoteMutation(flushOperation, flushCompletion))
        return flushCompletion.await()
    }

    fun shutdownAfterDrain(
        afterClosed: () -> Unit = {},
        flushOperation: suspend () -> NoteSaveResult
    ): CompletableDeferred<NoteSaveResult> {
        val shouldStart = synchronized(lifecycleLock) {
            replaceableTail = null
            pendingAutosaves.clear()
            shutdownRequested.compareAndSet(false, true)
        }
        if (shouldStart) {
            // Enter the cleanup try/finally even if the owner was already
            // cancelled. Cleanup still waits for the worker before closing its
            // repository; cancellation must never manufacture a successful flush.
            scope.launch(start = kotlinx.coroutines.CoroutineStart.UNDISPATCHED) {
                finishShutdown(flushOperation, afterClosed)
            }.invokeOnCompletion {
                if (!shutdownCompletion.isCompleted) {
                    shutdownCompletion.complete(queueUnavailableResult())
                }
            }
        }
        return shutdownCompletion
    }

    fun isAcceptingMutations(): Boolean = !shutdownRequested.get()
}

// A failed recovery checkpoint must keep the editor open. The commit callback
// is unreachable until the exact captured draft has a durable recovery receipt.
internal suspend fun <T : Any> runRequiredNoteCheckpointSave(
    checkpoint: suspend () -> T?,
    commit: suspend (T) -> NoteSaveResult
): NoteSaveResult {
    val receipt = checkpoint() ?: return NoteSaveResult.failed(NoteSaveFailure.FLUSH_FAILED)
    return commit(receipt)
}

"####;

pub const TEST_PATH: &str = "com/ofairyo/gridtimer/ui/NoteSaveQueueTest.kt";
pub const TEST_CONTENTS: &str = r####"package com.ofairyo.gridtimer.ui

import com.ofairyo.gridtimer.data.NoteSaveFailure
import com.ofairyo.gridtimer.data.NoteSaveResult
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.*
import org.junit.Test

class NoteSaveQueueTest {
    @Test fun editorReceiptsBelongOnlyToTheirOwnDurableWrite() = runBlocking {
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
        val controller = NoteMutationDrainController(scope) { throw it }
        val started = CompletableDeferred<Unit>()
        val release = CompletableDeferred<Unit>()
        try {
            controller.enqueue { started.complete(Unit); release.await(); NoteSaveResult.committed() }
            withTimeout(5_000L) { started.await() }
            val events = mutableListOf<String>()
            fun save(id: String, body: String, failWrite: Boolean = false) =
                controller.enqueueEditorAutosave("w", id) {
                    events.add(body)
                    if (failWrite) NoteSaveResult.failed(NoteSaveFailure.DATABASE_WRITE_FAILED)
                    else NoteSaveResult.committed()
                }
            val adjacent = save("A", "never-written-1")
            val interleaved = save("A", "never-written-2")
            val other = save("B", "B-body")
            val beforeBarrier = save("A", "A-body-1")
            val barrier = controller.enqueue { events.add("barrier"); NoteSaveResult.committed() }
            val afterBarrier = save("A", "A-body-2")
            val failed = save("C", "C-attempt", failWrite = true)
            release.complete(Unit)
            withTimeout(5_000L) {
                assertFalse(adjacent())
                assertFalse(interleaved())
                assertTrue(other())
                assertTrue(beforeBarrier())
                assertTrue(barrier.await().committed)
                assertTrue(afterBarrier())
                assertFalse(failed())
            }
            assertEquals(listOf("B-body", "A-body-1", "barrier", "A-body-2", "C-attempt"), events)
        } finally { release.complete(Unit); scope.cancel() }
    }

    @Test fun shutdownAfterOwnerCancellationClosesOnceAndReturnsFailure() = runBlocking {
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
        scope.cancel()
        val controller = NoteMutationDrainController(scope) { throw it }
        var closes = 0
        val shutdown = controller.shutdownAfterDrain(afterClosed = { closes++ }) {
            fail("cancelled owner must not execute a flush"); NoteSaveResult.committed()
        }
        val result = withTimeout(5_000L) { shutdown.await() }
        assertEquals(NoteSaveFailure.QUEUE_UNAVAILABLE, result.failure)
        assertFalse(result.savedLocally)
        assertEquals(1, closes)
        assertSame(shutdown, controller.shutdownAfterDrain(afterClosed = {
            fail("repository closed twice")
        }) { fail("second shutdown flushed"); NoteSaveResult.committed() })
        assertEquals(1, closes)
    }

    @Test fun cancelledChildOperationDoesNotStrandLaterDurableSave() = runBlocking {
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
        val errors = java.util.concurrent.atomic.AtomicInteger(0)
        val controller = NoteMutationDrainController(scope) { errors.incrementAndGet() }
        try {
            val child = controller.enqueue {
                throw kotlinx.coroutines.CancellationException("operation cancelled")
            }
            val later = controller.enqueue { NoteSaveResult.committed() }
            assertFalse(withTimeout(5_000L) { child.await() }.savedLocally)
            assertTrue(withTimeout(5_000L) { later.await() }.savedLocally)
            assertEquals(1, errors.get())
        } finally { scope.cancel() }
    }

    @Test fun expiredHierarchyNeverCreatesAfterRetryAndPredecessorStillCommits() = runBlocking {
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
        val controller = NoteMutationDrainController(scope) { throw it }
        val started = CompletableDeferred<Unit>()
        val release = CompletableDeferred<Unit>()
        val writes = java.util.concurrent.atomic.AtomicInteger(0)
        try {
            val predecessor = controller.enqueue {
                started.complete(Unit)
                release.await()
                NoteSaveResult.committed()
            }
            withTimeout(5_000L) { started.await() }
            val expired = controller.enqueueHierarchy(maxQueueWaitMillis = 25L) {
                writes.incrementAndGet()
                NoteSaveResult.committed()
            }
            assertFalse(withTimeout(5_000L) { expired.await() }.savedLocally)
            assertFalse(predecessor.isCompleted)
            val retry = controller.enqueueHierarchy(maxQueueWaitMillis = 5_000L) {
                writes.incrementAndGet()
                NoteSaveResult.committed()
            }
            release.complete(Unit)
            assertTrue(withTimeout(5_000L) { predecessor.await() }.savedLocally)
            assertTrue(withTimeout(5_000L) { retry.await() }.savedLocally)
            assertEquals(1, writes.get())
        } finally {
            release.complete(Unit)
            scope.cancel()
        }
    }

    @Test fun startedHierarchyIsNotCancelledByQueueDeadline() = runBlocking {
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
        val controller = NoteMutationDrainController(scope) { throw it }
        val started = CompletableDeferred<Unit>()
        val release = CompletableDeferred<Unit>()
        try {
            val request = controller.enqueueHierarchy(maxQueueWaitMillis = 500L) {
                started.complete(Unit)
                release.await()
                NoteSaveResult.committed()
            }
            withTimeout(5_000L) { started.await() }
            kotlinx.coroutines.delay(650L)
            assertFalse(request.isCompleted)
            release.complete(Unit)
            assertTrue(withTimeout(5_000L) { request.await() }.savedLocally)
        } finally {
            release.complete(Unit)
            scope.cancel()
        }
    }

    @Test fun saturatedBoundedQueuePreservesFinalSaveOrderAndShutdownBarrier() = runBlocking {
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
        val release = CompletableDeferred<Unit>()
        val started = CompletableDeferred<Unit>()
        val events = mutableListOf<String>()
        val controller = NoteMutationDrainController(scope) { throw it }
        try {
            val running = controller.enqueue {
                started.complete(Unit); release.await(); events += "running"
                NoteSaveResult.committed()
            }
            withTimeout(5_000L) { started.await() }
            // More than Channel.BUFFERED's 64 slots. Every request must wait,
            // retain its position, and receive its actual storage result.
            val preceding = (1..96).map { index -> controller.enqueue {
                events += "prior-$index"; NoteSaveResult.committed()
            } }
            val superseded = controller.enqueueAutosave("workspace", "note") {
                fail("superseded draft ran"); NoteSaveResult.committed()
            }
            val latest = controller.enqueueAutosave("workspace", "note") {
                events += "latest-draft"; NoteSaveResult.committed()
            }
            val exit = controller.enqueue {
                events += "exit"; NoteSaveResult.failed(NoteSaveFailure.STORAGE_FULL)
            }
            val shutdown = controller.shutdownAfterDrain {
                events += "flush"; NoteSaveResult.committed()
            }
            val late = controller.enqueue {
                fail("request accepted after shutdown"); NoteSaveResult.committed()
            }
            assertTrue(preceding.none { it.isCompleted })
            assertFalse(superseded.isCompleted)
            assertFalse(latest.isCompleted)
            assertFalse(exit.isCompleted)
            assertFalse(shutdown.isCompleted)
            assertEquals(NoteSaveFailure.QUEUE_UNAVAILABLE, late.await().failure)
            release.complete(Unit)
            withTimeout(5_000L) {
                assertTrue(running.await().committed)
                preceding.forEach { assertTrue(it.await().committed) }
                assertTrue(superseded.await().committed)
                assertTrue(latest.await().committed)
                assertEquals(NoteSaveFailure.STORAGE_FULL, exit.await().failure)
                assertFalse(exit.await().savedLocally)
                assertTrue(shutdown.await().committed)
            }
            assertEquals(listOf("running") + (1..96).map { "prior-$it" } +
                listOf("latest-draft", "exit", "flush"), events)
        } finally { release.complete(Unit); scope.cancel() }
    }

    @Test fun cancellingSaturatedQueueSettlesRunningBufferedAndAdmissionReceipts() = runBlocking {
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
        val release = CompletableDeferred<Unit>()
        val started = CompletableDeferred<Unit>()
        val controller = NoteMutationDrainController(scope) { throw it }
        try {
            val running = controller.enqueue {
                started.complete(Unit); release.await(); NoteSaveResult.committed()
            }
            withTimeout(5_000L) { started.await() }
            val pending = (1..96).map { controller.enqueue {
                fail("cancelled queued operation ran"); NoteSaveResult.committed()
            } }
            val superseded = controller.enqueueAutosave("workspace", "note") {
                fail("cancelled autosave ran"); NoteSaveResult.committed()
            }
            val latest = controller.enqueueAutosave("workspace", "note") {
                fail("cancelled replacement ran"); NoteSaveResult.committed()
            }
            scope.cancel()
            withTimeout(5_000L) {
                (listOf(running) + pending + listOf(superseded, latest)).forEach { receipt ->
                    val result = receipt.await()
                    assertEquals(NoteSaveFailure.QUEUE_UNAVAILABLE, result.failure)
                    assertFalse(result.savedLocally)
                }
            }
            assertEquals(NoteSaveFailure.QUEUE_UNAVAILABLE,
                controller.enqueue { fail("cancelled controller accepted a write"); NoteSaveResult.committed() }
                    .await().failure)
        } finally { scope.cancel() }
    }

    @Test fun untouchedVisitDoesNotQueueBehindUnrelatedSlowWrite() = runBlocking {
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
        val blocker = CompletableDeferred<Unit>()
        val started = CompletableDeferred<Unit>()
        val controller = NoteMutationDrainController(scope) { throw it }
        val visit = NoteEditorExitSaveGate<String>()
        var writes = 0
        try {
            val unrelated = controller.enqueue {
                started.complete(Unit); blocker.await(); NoteSaveResult.committed()
            }
            withTimeout(5_000L) { started.await() }
            val epoch = controller.mutationEpoch()
            // Exercise the same no-edit decision used before editor dispatch.
            val finished = if (visit.canLeaveUnmodified("entry", "entry", 0L, false, true, false)) {
                true
            } else {
                controller.enqueue { writes++; NoteSaveResult.committed() }.isCompleted
            }
            assertTrue(finished)
            assertEquals(0, writes)
            assertEquals(epoch, controller.mutationEpoch())
            assertFalse(unrelated.isCompleted)
        } finally { blocker.complete(Unit); scope.cancel() }
    }

    @Test fun slowWriteKeepsOnlyLatestAdjacentAutosaveBeforeExplicitSave() = runBlocking {
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
        val gate = CompletableDeferred<Unit>()
        val started = CompletableDeferred<Unit>()
        val events = mutableListOf<String>()
        val controller = NoteMutationDrainController(scope) { throw it }
        try {
            val blocking = controller.enqueue { started.complete(Unit); gate.await(); NoteSaveResult.committed() }
            withTimeout(5_000L) { started.await() }
            val drafts = (1..100).map { revision ->
                controller.enqueueAutosave("workspace-a", "note-a") {
                    events += "draft-$revision"
                    NoteSaveResult.committed()
                }
            }
            val explicit = controller.enqueue { events += "version"; NoteSaveResult.committed() }
            assertFalse(explicit.isCompleted)
            assertTrue(drafts.none { it.isCompleted })
            gate.complete(Unit)
            withTimeout(5_000L) {
                assertTrue(blocking.await().committed)
                drafts.forEach { assertTrue(it.await().committed) }
                assertTrue(explicit.await().committed)
            }
            assertEquals(listOf("draft-100", "version"), events)
        } finally { scope.cancel() }
    }

    @Test fun explicitBarrierWorkspaceAndNoteIdentityCannotBeCrossed() = runBlocking {
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
        val gate = CompletableDeferred<Unit>()
        val started = CompletableDeferred<Unit>()
        val events = mutableListOf<String>()
        val controller = NoteMutationDrainController(scope) { throw it }
        try {
            controller.enqueue { started.complete(Unit); gate.await(); NoteSaveResult.committed() }
            withTimeout(5_000L) { started.await() }
            controller.enqueueAutosave("w-a", "note-a") { events += "a-before"; NoteSaveResult.committed() }
            controller.enqueue { events += "protection-barrier"; NoteSaveResult.committed() }
            controller.enqueueAutosave("w-a", "note-a") { events += "a-after"; NoteSaveResult.committed() }
            controller.enqueueAutosave("w-b", "note-a") { events += "b"; NoteSaveResult.committed() }
            controller.enqueueAutosave("w-b", "note-b") { events += "b-other-note"; NoteSaveResult.committed() }
            val shutdown = controller.shutdownAfterDrain { events += "flush"; NoteSaveResult.committed() }
            val refused = controller.enqueueAutosave("w-b", "note-b") { fail("late draft ran"); NoteSaveResult.committed() }
            assertEquals(NoteSaveFailure.QUEUE_UNAVAILABLE, refused.await().failure)
            gate.complete(Unit)
            assertTrue(withTimeout(5_000L) { shutdown.await() }.committed)
            assertEquals(listOf("a-before", "protection-barrier", "a-after", "b", "b-other-note", "flush"), events)
        } finally { scope.cancel() }
    }

    @Test fun replacementCannotMutateRunningWriteAndFailureIsNeverReportedAsSaved() = runBlocking {
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
        val gate = CompletableDeferred<Unit>()
        val started = CompletableDeferred<Unit>()
        val events = mutableListOf<String>()
        val controller = NoteMutationDrainController(scope) { throw it }
        try {
            val running = controller.enqueueAutosave("w", "note") {
                started.complete(Unit); gate.await(); events += "running"
                NoteSaveResult.failed(NoteSaveFailure.DATABASE_WRITE_FAILED)
            }
            withTimeout(5_000L) { started.await() }
            val old = controller.enqueueAutosave("w", "note") { fail("superseded draft ran"); NoteSaveResult.committed() }
            val latest = controller.enqueueAutosave("w", "note") {
                events += "latest"; NoteSaveResult.failed(NoteSaveFailure.READ_ONLY_PROTECTION)
            }
            gate.complete(Unit)
            withTimeout(5_000L) {
                assertEquals(NoteSaveFailure.DATABASE_WRITE_FAILED, running.await().failure)
                assertEquals(NoteSaveFailure.READ_ONLY_PROTECTION, old.await().failure)
                assertEquals(NoteSaveFailure.READ_ONLY_PROTECTION, latest.await().failure)
            }
            assertEquals(listOf("running", "latest"), events)
        } finally { scope.cancel() }
    }

    @Test fun interleavedQueuedDraftsKeepOneWritePerNoteAndLatestReceipts() = runBlocking {
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
        val blocker = CompletableDeferred<Unit>()
        val started = CompletableDeferred<Unit>()
        val events = mutableListOf<String>()
        val controller = NoteMutationDrainController(scope) { throw it }
        try {
            val running = controller.enqueue {
                started.complete(Unit); blocker.await(); NoteSaveResult.committed()
            }
            withTimeout(5_000L) { started.await() }
            val a1 = controller.enqueueAutosave("workspace", "note-a") {
                fail("obsolete a1 performed a snapshot write"); NoteSaveResult.committed()
            }
            val b1 = controller.enqueueAutosave("workspace", "note-b") {
                events += "b1"; NoteSaveResult.committed()
            }
            val a2 = controller.enqueueAutosave("workspace", "note-a") {
                events += "a2"; NoteSaveResult.committed()
            }
            val b2 = controller.enqueueAutosave("workspace", "note-b") {
                events += "b2"; NoteSaveResult.committed()
            }
            assertTrue(listOf(a1, b1, a2, b2).none { it.isCompleted })
            blocker.complete(Unit)
            withTimeout(5_000L) {
                assertTrue(running.await().committed)
                listOf(a1, b1, a2, b2).forEach { assertTrue(it.await().committed) }
            }
            assertEquals(listOf("a2", "b2"), events)
        } finally { blocker.complete(Unit); scope.cancel() }
    }

    @Test fun interleavedReplacementPropagatesFailureAndCannotCrossAnExplicitBarrier() = runBlocking {
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
        val blocker = CompletableDeferred<Unit>()
        val started = CompletableDeferred<Unit>()
        val events = mutableListOf<String>()
        val controller = NoteMutationDrainController(scope) { throw it }
        try {
            controller.enqueue { started.complete(Unit); blocker.await(); NoteSaveResult.committed() }
            withTimeout(5_000L) { started.await() }
            val a1 = controller.enqueueAutosave("w", "a") {
                fail("superseded draft must not write"); NoteSaveResult.committed()
            }
            val b = controller.enqueueAutosave("w", "b") {
                events += "b"; NoteSaveResult.committed()
            }
            val a2 = controller.enqueueAutosave("w", "a") {
                events += "a2"; NoteSaveResult.failed(NoteSaveFailure.STORAGE_FULL)
            }
            val explicit = controller.enqueue { events += "explicit"; NoteSaveResult.committed() }
            val a3 = controller.enqueueAutosave("w", "a") {
                events += "a3"; NoteSaveResult.committed()
            }
            blocker.complete(Unit)
            withTimeout(5_000L) {
                assertEquals(NoteSaveFailure.STORAGE_FULL, a1.await().failure)
                assertFalse(a1.await().savedLocally)
                assertEquals(NoteSaveFailure.STORAGE_FULL, a2.await().failure)
                assertTrue(b.await().committed)
                assertTrue(explicit.await().committed)
                assertTrue(a3.await().committed)
            }
            assertEquals(listOf("b", "a2", "explicit", "a3"), events)
        } finally { blocker.complete(Unit); scope.cancel() }
    }

    @Test fun failedCheckpointCannotEnterCommitAndReceiptPrecedesDurableCommit() = runBlocking {
        val events = mutableListOf<String>()
        val failed = runRequiredNoteCheckpointSave<String>(
            checkpoint = { events += "failed-checkpoint"; null },
            commit = { fail("commit must not run without a checkpoint"); NoteSaveResult.committed() }
        )
        assertFalse(failed.savedLocally)
        assertEquals(NoteSaveFailure.FLUSH_FAILED, failed.failure)
        val saved = runRequiredNoteCheckpointSave(
            checkpoint = { events += "durable-checkpoint"; "exact-receipt" },
            commit = { receipt ->
                assertEquals("exact-receipt", receipt)
                events += "durable-commit"
                NoteSaveResult.committed()
            }
        )
        assertTrue(saved.committed)
        assertEquals(listOf("failed-checkpoint", "durable-checkpoint", "durable-commit"), events)
    }

    @Test fun acceptedQueueMutationsAdvanceFenceIncludingCoalescedAutosaves() = runBlocking {
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
        val gate = CompletableDeferred<Unit>()
        val started = CompletableDeferred<Unit>()
        val controller = NoteMutationDrainController(scope) { throw it }
        try {
            assertEquals(0L, controller.mutationEpoch())
            controller.enqueue { started.complete(Unit); gate.await(); NoteSaveResult.committed() }
            withTimeout(5_000L) { started.await() }
            assertEquals(1L, controller.mutationEpoch())
            controller.enqueueAutosave("w", "note") { NoteSaveResult.committed() }
            assertEquals(2L, controller.mutationEpoch())
            controller.enqueueAutosave("w", "note") { NoteSaveResult.committed() }
            assertEquals(3L, controller.mutationEpoch())
            controller.enqueue { NoteSaveResult.committed() }
            assertEquals(4L, controller.mutationEpoch())
            controller.enqueueAutosave("", "note") { fail("invalid draft admitted"); NoteSaveResult.committed() }
            assertEquals(4L, controller.mutationEpoch())
        } finally { gate.complete(Unit); scope.cancel() }
    }

}
"####;

pub const EXIT_SAVE_GATE_PATH: &str = "com/ofairyo/gridtimer/ui/NoteEditorExitSaveGate.kt";
pub const EXIT_SAVE_GATE_CONTENTS: &str = r####"package com.ofairyo.gridtimer.ui

import com.ofairyo.gridtimer.data.NoteEntry
import com.ofairyo.gridtimer.data.NoteEntryKind

// One editor submission, one FIFO position and its actual post-commit row.
// Timestamps and revision stacks are assigned by storage. Never infer a
// successful save by comparing only the visible text or reading a later row.
internal class DocumentAutosaveReceipt(
    private val workspace: String,
    private val submitted: NoteEntry
) {
    private var epoch: Long? = null
    @Volatile private var committed: NoteEntry? = null

    fun admitted(value: Long) { epoch = value }

    fun record(row: NoteEntry) {
        if (submitted.kind != NoteEntryKind.DOCUMENT || submitted.encryption != null ||
            submitted.deletedAtEpochMillis != null || submitted.encryptionUnlocked) return
        if (submitted.copy(updatedAtEpochMillis = row.updatedAtEpochMillis,
                revisions = row.revisions, versions = row.versions,
                latestVersionId = row.latestVersionId) == row) committed = row
    }

    fun durableRow(): NoteEntry? = committed

    fun contentFor(document: com.ofairyo.gridtimer.data.NoteDocument): String? =
        if (submitted.document == document) submitted.content else null

    // Capture admission on the UI thread. The FIFO worker reads the result
    // only after the autosave has finished, even if Back raced its callback.
    fun forExit(owner: String, queueEpoch: Long, draft: NoteEntry): ((NoteEntry?) -> Boolean)? {
        if (workspace != owner || epoch != queueEpoch) return null
        return { current ->
            val saved = committed
            saved != null && current == saved && (draft == submitted || draft == saved)
        }
    }
}

// An accepted exit belongs to the retained draft session, rather than a single
// composition. Disposing its UI cannot abandon its eventual storage result.
internal class NoteEditorExitSaveGate<D> {
    class Ticket internal constructor()

    data class Completion(
        val accepted: Boolean,
        val savedLocally: Boolean,
        val notifyUi: Boolean
    )

    class PersistenceTicket<D> internal constructor(
        internal val draft: D,
        internal val requiresBlankDeletion: Boolean,
        internal val callbacks: MutableList<(Boolean) -> Unit>
    ) {
        internal var enqueuedEpoch: Long? = null
    }

    class PersistenceCompletion internal constructor(
        val accepted: Boolean,
        val latest: Boolean,
        val savedLocally: Boolean,
        private val callbacks: List<(Boolean) -> Unit>
    ) {
        fun deliver() = callbacks.forEach { it(savedLocally) }
    }

    private val pendingPersistence = mutableListOf<PersistenceTicket<D>>()
    private var latestPersistence: PersistenceTicket<D>? = null
    private var durableEpoch: Long? = null
    private var current: Ticket? = null

    @Synchronized
    fun beginPersistence(
        draft: D,
        requiresBlankDeletion: Boolean,
        queueEpoch: Long = 0L,
        onComplete: (Boolean) -> Unit
    ): PersistenceTicket<D>? {
        // Only join the latest accepted persistence. Looking through older
        // requests would reorder A -> B -> A into A -> B and lose the final A.
        val pending = latestPersistence?.takeIf {
            it.enqueuedEpoch == queueEpoch &&
                it.draft == draft && (it.requiresBlankDeletion || !requiresBlankDeletion)
        }
        if (pending != null) {
            pending.callbacks += onComplete
            return null
        }
        return PersistenceTicket(draft, requiresBlankDeletion, mutableListOf(onComplete)).also {
            pendingPersistence += it
            latestPersistence = it
        }
    }

    @Synchronized
    fun markEnqueued(ticket: PersistenceTicket<D>, queueEpoch: Long): Boolean {
        if (ticket !in pendingPersistence) return false
        ticket.enqueuedEpoch = queueEpoch
        return true
    }

    // Only exact receipts for the current queue epoch can participate in the
    // existing full-entry equality exit fast path. A pending explicit save
    // owns its own receipt and must never be replaced by an autosave.
    @Synchronized
    fun recordAutosaveReceipt(receiptEpoch: Long, currentEpoch: Long): Boolean {
        if (receiptEpoch != currentEpoch || pendingPersistence.isNotEmpty()) return false
        durableEpoch = receiptEpoch
        return true
    }

    @Synchronized
    fun isDurableAtEpoch(queueEpoch: Long): Boolean =
        durableEpoch != null && durableEpoch == queueEpoch

    @Synchronized
    fun canSkipDurableExit(
        cachedDraft: D?,
        visibleDraft: D,
        candidate: D,
        queueEpoch: Long
    ): Boolean = cachedDraft != null &&
        candidate == cachedDraft && candidate == visibleDraft &&
        pendingPersistence.isEmpty() && isDurableAtEpoch(queueEpoch)

    // This is permission to leave an untouched visit, not proof that another
    // caller's queued data is durable. Never reuse it after this session accepted
    // a mutation, even if undo has restored the entry content.
    @Synchronized
    fun <C> canLeaveUnmodified(
        entryContent: C,
        currentContent: C,
        editGeneration: Long,
        requiresBlankDeletion: Boolean,
        workspaceMatches: Boolean,
        pendingRevisionRestore: Boolean
    ): Boolean = workspaceMatches && !pendingRevisionRestore && !requiresBlankDeletion &&
        editGeneration == 0L && entryContent == currentContent && pendingPersistence.isEmpty()

    @Synchronized
    fun hasPendingPersistence(): Boolean = pendingPersistence.isNotEmpty()

    @Synchronized
    fun completePersistence(
        ticket: PersistenceTicket<D>,
        saved: Boolean,
        workspaceMatches: Boolean
    ): PersistenceCompletion {
        if (!pendingPersistence.remove(ticket)) {
            return PersistenceCompletion(false, false, false, emptyList())
        }
        val latest = latestPersistence === ticket
        if (latest) {
            latestPersistence = null
            durableEpoch = ticket.enqueuedEpoch.takeIf { saved && workspaceMatches }
        }
        return PersistenceCompletion(true, latest, saved && workspaceMatches, ticket.callbacks.toList())
    }

    @Synchronized
    fun begin(): Ticket? {
        if (current != null) return null
        return Ticket().also { current = it }
    }

    @Synchronized
    fun isSaving(): Boolean = current != null

    @Synchronized
    fun complete(
        ticket: Ticket,
        saved: Boolean,
        uiIsCurrent: Boolean,
        workspaceMatches: Boolean
    ): Completion {
        if (current !== ticket) return Completion(false, false, false)
        current = null
        return Completion(
            accepted = true,
            savedLocally = saved && workspaceMatches,
            notifyUi = uiIsCurrent && workspaceMatches
        )
    }
}
"####;

const DOCUMENT_BACK_OLD: &str = r####"    fun handleBack() {
        if (isSavingDraft) {
            return
        }
        saveRequestGeneration += 1L
        isSavingDraft = true
        persistLatestDraft(
            reason = "document_note_editor_back",
            deleteBlankDraft = true
        ) { persisted ->
            isSavingDraft = false
            if (persisted) {
                editorSessionViewModel.clear(note.id, editorWorkspaceKey, editorSession)
                onBack()
            } else {
                Toast.makeText(context, "保存失败，笔记仍留在编辑页。", Toast.LENGTH_LONG).show()
            }
        }
    }"####;

const DOCUMENT_BACK_NEW: &str = r####"    fun handleBack() {
        val exitTicket = editorSession.exitSaveGate.begin() ?: return
        val exitStartedNanos = System.nanoTime()
        android.util.Log.i("NoteSaveLatency", "phase=document_exit_requested")
        isSavingDraft = true
        persistLatestDraft(
            reason = "document_note_editor_back",
            deleteBlankDraft = true
        ) exitCompletion@ { persisted ->
            val completion = editorSession.exitSaveGate.complete(
                ticket = exitTicket,
                saved = persisted,
                uiIsCurrent = editorSaveCallbackActive.get() && latestNote.id == note.id,
                workspaceMatches = viewModel.currentWorkspaceKey() == editorWorkspaceKey
            )
            if (!completion.accepted) return@exitCompletion
            // Release the retained busy state even when this editor was recreated
            // or removed. An old callback may never navigate the replacement UI.
            isSavingDraft = false
            if (!completion.notifyUi) return@exitCompletion
            if (completion.savedLocally) {
                android.util.Log.i("NoteSaveLatency", "phase=document_exit_receipt durationMs=${(System.nanoTime() - exitStartedNanos) / 1_000_000L}")
                hierarchyHandedOff = true
                editorSessionViewModel.clear(note.id, editorWorkspaceKey, editorSession)
                onBack()
                android.util.Log.i("NoteSaveLatency", "phase=document_exit_navigation durationMs=${(System.nanoTime() - exitStartedNanos) / 1_000_000L}")
            } else {
                android.util.Log.w("NoteSaveLatency", "phase=document_exit_failed")
                Toast.makeText(context, "保存失败，笔记仍留在编辑页。", Toast.LENGTH_LONG).show()
            }
        }
    }"####;

pub const EXIT_SAVE_GATE_TEST_PATH: &str = "com/ofairyo/gridtimer/ui/NoteEditorExitSaveGateTest.kt";
pub const EXIT_SAVE_GATE_TEST_CONTENTS: &str = r####"package com.ofairyo.gridtimer.ui

import com.ofairyo.gridtimer.data.NoteEntry
import com.ofairyo.gridtimer.data.NoteEntryKind
import org.junit.Assert.*
import org.junit.Test

class NoteEditorExitSaveGateTest {
    @Test fun racingBackReusesOnlyItsOwnCommittedDocument() {
        val draft = NoteEntry(id = "page", kind = NoteEntryKind.DOCUMENT, title = "entry")
        val row = draft.copy(updatedAtEpochMillis = 42L, latestVersionId = "v1")
        val proof = DocumentAutosaveReceipt("w", draft)
        assertNull(proof.forExit("w", 1L, draft))
        proof.admitted(1L)
        assertEquals(draft.content, proof.contentFor(draft.document))
        assertNull(proof.contentFor(draft.document.copy(markdownEnabled = !draft.document.markdownEnabled)))
        val waiting = checkNotNull(proof.forExit("w", 1L, draft))
        assertFalse(waiting(row))
        proof.record(row)
        assertTrue(waiting(row))
        assertTrue(checkNotNull(proof.forExit("w", 1L, row))(row))
        assertNull(proof.forExit("other", 1L, row))
        assertNull(proof.forExit("w", 2L, row))
        assertFalse(waiting(null))
        assertFalse(waiting(row.copy(protectionStateRevision = 2L)))
        assertFalse(waiting(row.copy(latestVersionId = "v2")))
        assertFalse(checkNotNull(proof.forExit("w", 1L, draft.copy(content = "last input")))(row))
        val changed = DocumentAutosaveReceipt("w", draft)
        changed.record(row.copy(pinned = true))
        assertNull(changed.durableRow())
    }

    @Test fun untouchedBlankVisitAvoidsIOButExplicitDeletionMustNotBeSkipped() {
        val gate = NoteEditorExitSaveGate<String>()
        // New and already persisted untouched blanks pass requiresBlankDeletion=false.
        assertTrue(gate.canLeaveUnmodified("blank", "blank", 0L, false, true, false))
        // An explicit deletion still requires a real write, never a fake receipt.
        assertFalse(gate.canLeaveUnmodified("blank", "blank", 0L, true, true, false))
        assertFalse(gate.canLeaveUnmodified("blank", "edited", 0L, false, true, false))
        assertFalse(gate.canLeaveUnmodified("blank", "blank", 1L, false, true, false))
    }

    @Test fun unmodifiedFirstVisitNeedsNoDurableReceipt() {
        val gate = NoteEditorExitSaveGate<String>()
        assertFalse(gate.isDurableAtEpoch(100L))
        assertTrue(gate.canLeaveUnmodified("entry", "entry", 0L, false, true, false))
        // Lifecycle stop and disposal must not enqueue a second read-only write.
        assertTrue(gate.canLeaveUnmodified("entry", "entry", 0L, false, true, false))
        assertFalse(gate.hasPendingPersistence())
    }

    @Test fun changedContentCannotUseReadOnlyExit() {
        val original = CompleteDocumentPayload("text", "contact", "call", listOf("image"), 4L)
        val gate = NoteEditorExitSaveGate<CompleteDocumentPayload>()
        for (changed in listOf(
            original.copy(text = "edited"), original.copy(contactCaption = "edited"),
            original.copy(callSummary = "edited"), original.copy(attachments = emptyList()),
            original.copy(protectionRevision = 5L)
        )) assertFalse(gate.canLeaveUnmodified(original, changed, 0L, false, true, false))
    }

    @Test fun editedThenRevertedStillRequiresPersistence() {
        val gate = NoteEditorExitSaveGate<String>()
        for (generation in listOf(1L, 2L, 100L)) {
            assertFalse(gate.canLeaveUnmodified("entry", "entry", generation, false, true, false))
        }
    }

    @Test fun blankDeletionWorkspaceRestoreAndPendingWriteCannotUseReadOnlyExit() {
        val gate = NoteEditorExitSaveGate<String>()
        assertFalse(gate.canLeaveUnmodified("", "", 0L, true, true, false))
        assertFalse(gate.canLeaveUnmodified("entry", "entry", 0L, false, false, false))
        assertFalse(gate.canLeaveUnmodified("entry", "entry", 0L, false, true, true))
        gate.beginPersistence("entry", false) {}
        assertFalse(gate.canLeaveUnmodified("entry", "entry", 0L, false, true, false))
    }

    @Test fun successfulCurrentSaveClearsBusyAndAllowsNavigation() {
        val gate = NoteEditorExitSaveGate<String>()
        val ticket = checkNotNull(gate.begin())
        assertTrue(gate.isSaving())
        val completion = gate.complete(ticket, saved = true, uiIsCurrent = true, workspaceMatches = true)
        assertTrue(completion.accepted)
        assertTrue(completion.savedLocally)
        assertTrue(completion.notifyUi)
        assertFalse(gate.isSaving())
    }

    @Test fun failedSaveClearsBusyAndAllowsRetryWithoutClaimingSuccess() {
        val gate = NoteEditorExitSaveGate<String>()
        val ticket = checkNotNull(gate.begin())
        val completion = gate.complete(ticket, saved = false, uiIsCurrent = true, workspaceMatches = true)
        assertTrue(completion.accepted)
        assertFalse(completion.savedLocally)
        assertTrue(completion.notifyUi)
        assertFalse(gate.isSaving())
        assertNotNull(gate.begin())
    }

    @Test fun disposedEditorStillSettlesRetainedSaveWithoutNavigatingReplacement() {
        val gate = NoteEditorExitSaveGate<String>()
        val ticket = checkNotNull(gate.begin())
        val completion = gate.complete(ticket, saved = true, uiIsCurrent = false, workspaceMatches = true)
        assertTrue(completion.accepted)
        assertTrue(completion.savedLocally)
        assertFalse(completion.notifyUi)
        assertFalse(gate.isSaving())
        assertNotNull(gate.begin())
    }

    @Test fun workspaceChangeSettlesOldBusyWithoutSuccessOrNavigation() {
        val gate = NoteEditorExitSaveGate<String>()
        val ticket = checkNotNull(gate.begin())
        val completion = gate.complete(ticket, saved = true, uiIsCurrent = true, workspaceMatches = false)
        assertTrue(completion.accepted)
        assertFalse(completion.savedLocally)
        assertFalse(completion.notifyUi)
        assertFalse(gate.isSaving())
    }

    @Test fun duplicateBackDoesNotAcceptAnotherInFlightExit() {
        val gate = NoteEditorExitSaveGate<String>()
        checkNotNull(gate.begin())
        assertNull(gate.begin())
        assertTrue(gate.isSaving())
    }

    @Test fun staleCompletionCannotReleaseNewerExit() {
        val gate = NoteEditorExitSaveGate<String>()
        val old = checkNotNull(gate.begin())
        gate.complete(old, saved = false, uiIsCurrent = true, workspaceMatches = true)
        val fresh = checkNotNull(gate.begin())
        val stale = gate.complete(old, saved = true, uiIsCurrent = true, workspaceMatches = true)
        assertFalse(stale.accepted)
        assertFalse(stale.savedLocally)
        assertFalse(stale.notifyUi)
        assertTrue(gate.isSaving())
        assertTrue(gate.complete(fresh, saved = true, uiIsCurrent = true, workspaceMatches = true).accepted)
    }

    @Test fun duplicateCompletionCannotNavigateTwice() {
        val gate = NoteEditorExitSaveGate<String>()
        val ticket = checkNotNull(gate.begin())
        gate.complete(ticket, saved = true, uiIsCurrent = true, workspaceMatches = true)
        val duplicate = gate.complete(ticket, saved = true, uiIsCurrent = true, workspaceMatches = true)
        assertFalse(duplicate.accepted)
        assertFalse(duplicate.notifyUi)
        assertFalse(gate.isSaving())
    }

    @Test fun sameDraftLifecycleRequestsJoinOnePersistenceAndAllReceiveResult() {
        val gate = NoteEditorExitSaveGate<String>()
        val delivered = mutableListOf<Boolean>()
        val first = checkNotNull(gate.beginPersistence("draft", false) { delivered += it })
        assertTrue(gate.markEnqueued(first, 0L))
        assertNull(gate.beginPersistence("draft", false) { delivered += it })
        val completion = gate.completePersistence(first, saved = true, workspaceMatches = true)
        assertTrue(completion.accepted)
        assertTrue(completion.latest)
        completion.deliver()
        assertEquals(listOf(true, true), delivered)
    }

    @Test fun blankDeletionCannotJoinWeakerPendingPersistence() {
        val gate = NoteEditorExitSaveGate<String>()
        val weak = checkNotNull(gate.beginPersistence("blank", false) {})
        assertTrue(gate.markEnqueued(weak, 0L))
        val acceptedStrong = gate.beginPersistence("blank", true) {}
        assertNotNull(acceptedStrong)
        val strong = checkNotNull(acceptedStrong)
        val old = gate.completePersistence(weak, saved = true, workspaceMatches = true)
        assertFalse(old.latest)
        assertTrue(gate.completePersistence(strong, saved = true, workspaceMatches = true).latest)
    }

    @Test fun differentDraftCannotJoinOrOverwriteLatestSessionCompletion() {
        val gate = NoteEditorExitSaveGate<String>()
        val old = checkNotNull(gate.beginPersistence("old", false) {})
        val fresh = checkNotNull(gate.beginPersistence("fresh", false) {})
        assertFalse(gate.completePersistence(old, saved = true, workspaceMatches = true).latest)
        assertTrue(gate.completePersistence(fresh, saved = true, workspaceMatches = true).latest)
    }

    @Test fun failureAndWorkspaceRejectionReachAllJoinedCallbacksAsFailure() {
        for (workspaceMatches in listOf(false, true)) {
            val gate = NoteEditorExitSaveGate<String>()
            val delivered = mutableListOf<Boolean>()
            val first = checkNotNull(gate.beginPersistence("draft", false) { delivered += it })
            assertTrue(gate.markEnqueued(first, 0L))
            assertNull(gate.beginPersistence("draft", false) { delivered += it })
            val completion = gate.completePersistence(first, saved = !workspaceMatches, workspaceMatches = workspaceMatches)
            assertFalse(completion.savedLocally)
            completion.deliver()
            assertEquals(listOf(false, false), delivered)
            assertNotNull(gate.beginPersistence("draft", false) {})
        }
    }

    @Test fun duplicatePersistenceCompletionCannotDeliverCallbacksAgain() {
        val gate = NoteEditorExitSaveGate<String>()
        var calls = 0
        val ticket = checkNotNull(gate.beginPersistence("draft", false) { calls++ })
        gate.completePersistence(ticket, saved = true, workspaceMatches = true).deliver()
        val duplicate = gate.completePersistence(ticket, saved = true, workspaceMatches = true)
        assertFalse(duplicate.accepted)
        duplicate.deliver()
        assertEquals(1, calls)
    }


    @Test fun sameDraftCannotJoinAcrossAnotherAcceptedDraft() {
        val gate = NoteEditorExitSaveGate<String>()
        val events = mutableListOf<String>()
        val firstA = checkNotNull(gate.beginPersistence("A", false) { events += "first-A" })
        assertTrue(gate.markEnqueued(firstA, 0L))
        val middleB = checkNotNull(gate.beginPersistence("B", false) { events += "B" })
        assertTrue(gate.markEnqueued(middleB, 0L))
        val acceptedFinalA = gate.beginPersistence("A", false) { events += "last-A" }
        assertNotNull(acceptedFinalA)
        val finalA = checkNotNull(acceptedFinalA)
        assertFalse(gate.completePersistence(firstA, true, true).latest)
        gate.completePersistence(middleB, true, true).deliver()
        val finalCompletion = gate.completePersistence(finalA, true, true)
        assertTrue(finalCompletion.latest)
        finalCompletion.deliver()
        assertEquals(listOf("B", "last-A"), events)
    }



    @Test fun pendingBlankDeletionAlsoSatisfiesWeakerLifecycleSave() {
        val gate = NoteEditorExitSaveGate<String>()
        val callbacks = mutableListOf<String>()
        val deletion = checkNotNull(gate.beginPersistence("blank", true) { callbacks += "back-delete" })
        assertTrue(gate.markEnqueued(deletion, 0L))
        assertNull(gate.beginPersistence("blank", false) { callbacks += "stop" })
        assertNull(gate.beginPersistence("blank", false) { callbacks += "dispose" })
        val completion = gate.completePersistence(deletion, true, true)
        completion.deliver()
        assertEquals(listOf("back-delete", "stop", "dispose"), callbacks)
        assertFalse(gate.hasPendingPersistence())
    }


    @Test fun interveningQueueBarrierPreventsJoiningOlderLifecycleWrite() {
        val gate = NoteEditorExitSaveGate<String>()
        val beforeRestore = checkNotNull(gate.beginPersistence("draft", false, 1L) {})
        assertTrue(gate.markEnqueued(beforeRestore, 2L))
        val afterRestore = gate.beginPersistence("draft", false, 3L) {}
        assertNotNull(afterRestore)
    }

    @Test fun actualBoundEpochAllowsJoinButLaterAutosaveEpochForcesNewSave() {
        val gate = NoteEditorExitSaveGate<String>()
        val ticket = checkNotNull(gate.beginPersistence("draft", false, 5L) {})
        assertTrue(gate.markEnqueued(ticket, 6L))
        assertNull(gate.beginPersistence("draft", false, 6L) {})
        assertNotNull(gate.beginPersistence("draft", false, 7L) {})
    }

    @Test fun unmarkedOrAlreadyCompletedTicketCannotRepresentAcceptedQueueTail() {
        val gate = NoteEditorExitSaveGate<String>()
        val first = checkNotNull(gate.beginPersistence("draft", false, 8L) {})
        assertNotNull(gate.beginPersistence("draft", false, 8L) {})
        gate.completePersistence(first, false, true)
        assertFalse(gate.markEnqueued(first, 9L))
    }


    @Test fun completedDurableProofExpiresWhenAnotherQueueMutationIsAccepted() {
        val gate = NoteEditorExitSaveGate<String>()
        val ticket = checkNotNull(gate.beginPersistence("A", false, 10L) {})
        assertTrue(gate.markEnqueued(ticket, 11L))
        gate.completePersistence(ticket, true, true)
        assertTrue(gate.isDurableAtEpoch(11L))
        assertFalse(gate.isDurableAtEpoch(12L))
        assertFalse(gate.hasPendingPersistence())
    }

    @Test fun failedUnmarkedOrWrongWorkspacePersistenceCannotCreateDurableProof() {
        for (mode in 0..2) {
            val gate = NoteEditorExitSaveGate<String>()
            val ticket = checkNotNull(gate.beginPersistence("draft", false, 4L) {})
            if (mode != 0) gate.markEnqueued(ticket, 5L)
            gate.completePersistence(ticket, saved = mode != 1, workspaceMatches = mode != 2)
            assertFalse(gate.isDurableAtEpoch(5L))
        }
    }


    private data class CompleteDocumentPayload(
        val text: String,
        val contactCaption: String,
        val callSummary: String,
        val attachments: List<String>,
        val protectionRevision: Long
    )

    @Test fun autosaveReceiptMustMatchAdmissionEpochAndCannotReplaceExplicitPersistence() {
        val gate = NoteEditorExitSaveGate<String>()
        assertFalse(gate.recordAutosaveReceipt(2L, 3L))
        assertFalse(gate.canSkipDurableExit("draft", "draft", "draft", 3L))
        assertTrue(gate.recordAutosaveReceipt(3L, 3L))
        assertTrue(gate.canSkipDurableExit("draft", "draft", "draft", 3L))
        assertFalse(gate.canSkipDurableExit("draft", "draft", "changed", 3L))
        assertFalse(gate.canSkipDurableExit("draft", "draft", "draft", 4L))
        gate.beginPersistence("changed", false, 4L) {}
        assertFalse(gate.recordAutosaveReceipt(4L, 4L))
        assertFalse(gate.canSkipDurableExit("draft", "draft", "draft", 4L))
    }

    @Test fun equalTextWithChangedNonTextPayloadCannotSkipDurableExit() {
        val cached = CompleteDocumentPayload("same text", "old contact", "old call", listOf("image"), 4L)
        val gate = NoteEditorExitSaveGate<CompleteDocumentPayload>()
        val ticket = checkNotNull(gate.beginPersistence(cached, false, 1L) {})
        gate.markEnqueued(ticket, 2L)
        gate.completePersistence(ticket, true, true)
        assertTrue(gate.canSkipDurableExit(cached, cached, cached, 2L))
        for (changed in listOf(
            cached.copy(contactCaption = "new contact"),
            cached.copy(callSummary = "new call"),
            cached.copy(attachments = listOf("image", "document")),
            cached.copy(protectionRevision = 5L)
        )) {
            assertEquals(cached.text, changed.text)
            assertFalse(gate.canSkipDurableExit(cached, cached, changed, 2L))
            assertFalse(gate.canSkipDurableExit(cached, changed, cached, 2L))
        }
        assertFalse(gate.canSkipDurableExit(cached, cached, cached, 3L))
        gate.beginPersistence(cached, false, 2L) {}
        assertFalse(gate.canSkipDurableExit(cached, cached, cached, 2L))
    }

}
"####;
