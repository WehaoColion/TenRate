// v3.0.2.128 - Use offline Word reading for DOCX attachments in a knowledge page.
// v3.0.2.73 - Connect ordinary knowledge blocks to typed file import and verified external open.
// v3.0.2.72 - Add a bounded, journaled generic knowledge file storage primitive.
// v2.23.2.52 - Coalesce image-import snapshot writes and hash streamed bytes.
const MEDIA: &str = "com/ofairyo/gridtimer/data/NoteMediaStore.kt";
const REPOSITORY: &str = "com/ofairyo/gridtimer/data/TimerRepository.kt";
const EDITOR: &str = "com/ofairyo/gridtimer/ui/NoteDocumentEditor.kt";

fn replace_once(source: &mut String, before: &str, after: &str) -> Result<(), String> {
    let count = source.matches(before).count();
    if count != 1 {
        return Err(format!("image import performance: expected one anchor (found {count}): {}", before.lines().next().unwrap_or("")));
    }
    *source = source.replacen(before, after, 1);
    Ok(())
}

fn section<'a>(source: &'a str, start: &str, end: &str) -> Result<&'a str, String> {
    let from = source.find(start).ok_or_else(|| format!("missing image-import start: {start}"))?;
    let to = from + source[from..].find(end).ok_or_else(|| format!("missing image-import end: {end}"))?;
    Ok(&source[from..to])
}

pub fn render(path: &str, base: &str) -> Result<String, String> {
    let mut source = base.to_owned();
    match path {
        MEDIA => {
            let old = section(&source, "    internal fun importImageIntoFile(", "    internal fun recoverablePendingImports(")?.to_owned();
            let mut updated = old.clone();
            replace_once(&mut updated,
                "        try {\n            inputStreamProvider()?.use { input ->",
                "        val digestDuringCopy = MessageDigest.getInstance(\"SHA-256\")\n        try {\n            inputStreamProvider()?.use { input ->")?;
            replace_once(&mut updated,
                "                        output.write(buffer, 0, read)",
                "                        digestDuringCopy.update(buffer, 0, read)\n                        output.write(buffer, 0, read)")?;
            replace_once(&mut updated,
                "            val digest = sha256(temporary)",
                "            // Hash the bytes as they are copied; keep the post-publish digest verification.\n            val digest = digestDuringCopy.digest().joinToString(separator = \"\") { byte ->\n                \"%02x\".format(byte.toInt() and 0xff)\n            }")?;
            replace_once(&mut source, &old, &updated)?;
            replace_once(&mut source, r####"    suspend fun importImage(
        context: Context,
        workspaceKey: String,
        noteId: String,
        sourceUri: Uri,
        now: Long = System.currentTimeMillis()
    ): NoteAttachment = withContext(Dispatchers.IO) {"####, r####"    suspend fun importImage(
        context: Context,
        workspaceKey: String,
        noteId: String,
        sourceUri: Uri,
        now: Long = System.currentTimeMillis()
    ): NoteAttachment = importAttachment(context, workspaceKey, noteId, sourceUri, now, false)

    // The knowledge picker can use this only after its repository and block
    // ownership gates are installed. Keep the existing image-only API strict.
    internal suspend fun importKnowledgeFile(
        context: Context,
        workspaceKey: String,
        noteId: String,
        sourceUri: Uri,
        now: Long = System.currentTimeMillis()
    ): NoteAttachment = importAttachment(context, workspaceKey, noteId, sourceUri, now, true)

    private suspend fun importAttachment(
        context: Context,
        workspaceKey: String,
        noteId: String,
        sourceUri: Uri,
        now: Long,
        allowNonImage: Boolean
    ): NoteAttachment = withContext(Dispatchers.IO) {
        if (allowNonImage) require(sourceUri.scheme == "content") { "Expected a document-provider URI." }"####)?;
            replace_once(&mut source, r####"        val mimeType = resolver.getType(sourceUri).orEmpty().ifBlank { "image/jpeg" }
        val extension = resolver.resolveExtension(
            mimeType = mimeType,
            preferredName = metadata.displayName
        )"####, r####"        val mimeType = if (!allowNonImage) resolver.getType(sourceUri).orEmpty().ifBlank { "image/jpeg" }
            else resolver.getType(sourceUri).orEmpty().substringBefore(';').trim()
                .lowercase(java.util.Locale.ROOT)
                .takeIf { it.length <= 128 && it.matches(Regex("[a-z0-9][a-z0-9.+_-]*/[a-z0-9][a-z0-9.+_-]*")) }
                ?: "application/octet-stream"
        val attachmentKind = if (!allowNonImage) NoteAttachmentKind.IMAGE else when {
            mimeType.startsWith("image/") -> NoteAttachmentKind.IMAGE
            mimeType.startsWith("video/") -> NoteAttachmentKind.VIDEO
            mimeType.startsWith("audio/") -> NoteAttachmentKind.AUDIO
            else -> NoteAttachmentKind.FILE
        }
        val extension = if (!allowNonImage) resolver.resolveExtension(mimeType, metadata.displayName)
            else {
                val safeExtension = Regex("[A-Za-z0-9]{1,16}")
                metadata.displayName?.substringAfterLast('.', "")?.takeIf { safeExtension.matches(it) }
                    ?: MimeTypeMap.getSingleton().getExtensionFromMimeType(mimeType)
                        ?.takeIf { safeExtension.matches(it) } ?: "bin"
            }"####)?;
            replace_once(&mut source, r####"                mimeType = mimeType,
                now = now,
                beforePublish = { attachment ->"####, r####"                mimeType = mimeType,
                now = now,
                attachmentKind = attachmentKind,
                beforePublish = { attachment ->"####)?;
            replace_once(&mut source, r####"        beforePublish: (NoteAttachment) -> Unit = {}"####, r####"        attachmentKind: NoteAttachmentKind = NoteAttachmentKind.IMAGE,
        beforePublish: (NoteAttachment) -> Unit = {}"####)?;
            replace_once(&mut source, r####"            val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            BitmapFactory.decodeFile(temporary.absolutePath, bounds)
            check(bounds.outWidth > 0 && bounds.outHeight > 0) { "Imported image could not be decoded." }
            check(
                bounds.outWidth <= MAX_IMPORTED_IMAGE_DIMENSION &&
                    bounds.outHeight <= MAX_IMPORTED_IMAGE_DIMENSION &&
                    bounds.outWidth.toLong() * bounds.outHeight.toLong() <= MAX_IMPORTED_IMAGE_PIXELS
            ) { "Imported image dimensions are too large." }"####, r####"            // Non-image files are opaque bytes: do not decode them as bitmaps.
            val bounds = if (attachmentKind == NoteAttachmentKind.IMAGE) {
                BitmapFactory.Options().apply { inJustDecodeBounds = true }.also { image ->
                    BitmapFactory.decodeFile(temporary.absolutePath, image)
                    check(image.outWidth > 0 && image.outHeight > 0) { "Imported image could not be decoded." }
                    check(
                        image.outWidth <= MAX_IMPORTED_IMAGE_DIMENSION &&
                            image.outHeight <= MAX_IMPORTED_IMAGE_DIMENSION &&
                            image.outWidth.toLong() * image.outHeight.toLong() <= MAX_IMPORTED_IMAGE_PIXELS
                    ) { "Imported image dimensions are too large." }
                }
            } else null"####)?;
            replace_once(&mut source, r####"                kind = NoteAttachmentKind.IMAGE,"####, r####"                kind = attachmentKind,"####)?;
            replace_once(&mut source, r####"                mimeType = mimeType.ifBlank { "image/jpeg" },
                width = bounds.outWidth.coerceAtLeast(0),
                height = bounds.outHeight.coerceAtLeast(0),"####, r####"                mimeType = mimeType.ifBlank {
                    if (attachmentKind == NoteAttachmentKind.IMAGE) "image/jpeg" else "application/octet-stream"
                },
                width = bounds?.outWidth?.coerceAtLeast(0) ?: 0,
                height = bounds?.outHeight?.coerceAtLeast(0) ?: 0,"####)?;
            replace_once(&mut source, r####"        check(metadata.sizeBytes == null || metadata.sizeBytes <= MAX_IMPORTED_IMAGE_BYTES) {
            "Selected image exceeds the 16 MiB import limit."
        }"####, r####"        // Retain the current cross-device protocol's 16 MiB bound.
        check(metadata.sizeBytes == null || metadata.sizeBytes <= MAX_IMPORTED_IMAGE_BYTES) {
            "Selected attachment exceeds the 16 MiB import limit."
        }"####)?;
            replace_once(&mut source, r####"            } ?: error("无法读取选择的图片。")
            check(temporary.length() > 0L) { "Imported image is empty." }"####, r####"            } ?: error("无法读取选择的文件。")
            check(temporary.length() > 0L) { "Imported attachment is empty." }"####)?;
        }
        REPOSITORY => {
            let old = section(&source, "    suspend fun importNoteImage(", "    suspend fun deleteNoteAttachment(")?.to_owned();
            let mut updated = old.clone();
            // Reuse the existing per-note Kotlin fallback without a full AppData
            // JSON/JNI roundtrip for every imported photo.
            let from = updated.find("            val attachmentJson =").ok_or("missing attachment JSON roundtrip")?;
            let to = from + updated[from..].find("            if (!attached) {").ok_or("missing attachment validation")?;
            updated.replace_range(from..to, r####"            val transformed = data.copy(
                notes = data.notes.map { note ->
                    if (note.id != noteId) {
                        note
                    } else {
                        note.withImportedImageAttachment(
                            importedAttachment = importedAttachment,
                            updatedAtEpochMillis = timestamp
                        )?.also { attached = true } ?: note
                    }
                }
            )
"####);
            replace_once(&mut updated,
                "        var durableSnapshot: AppData? = null\n        var persistFailed = false\n",
                "")?;
            replace_once(&mut updated,
                "            if (flushPersistLocked(updated)) {\n                durableSnapshot = updated\n            } else {\n                persistFailed = true\n            }",
                "            // The blob AND its recovery journal were fsynced before publication.\n            // Defer the expensive whole-workspace snapshot until the picker batch settles.\n            scheduleImageImportPersistence(workspaceKey)")?;
            let from = updated.find("        if (persistFailed) {").ok_or("missing import persistence handler")?;
            let to = from + updated[from..].find("        return importedAttachment").ok_or("missing import completion")?;
            updated.replace_range(from..to, r####"        // Journaled imports survive interrupted or failed deferred commits.
"####);
            replace_once(&mut updated, r####"    suspend fun importNoteImage(
        noteId: String,
        sourceUri: Uri,
        expectedWorkspaceKey: String
    ): NoteAttachment? {"####, r####"    suspend fun importNoteImage(
        noteId: String,
        sourceUri: Uri,
        expectedWorkspaceKey: String,
        allowNonImage: Boolean = false
    ): NoteAttachment? {"####)?;
            replace_once(&mut updated, r####"        if (currentNote == null || currentNote.isDeleted()) {"####, r####"        if (currentNote == null || currentNote.isDeleted() ||
            (allowNonImage && !currentNote.canAcceptKnowledgeFile())) {"####)?;
            replace_once(&mut updated, r####"            NoteMediaStore.importImage(
                context = appContext,
                workspaceKey = workspaceKey,
                noteId = noteId,
                sourceUri = sourceUri,
                now = now()
            )"####, r####"            if (allowNonImage) NoteMediaStore.importKnowledgeFile(appContext, workspaceKey, noteId, sourceUri, now())
            else NoteMediaStore.importImage(
                context = appContext,
                workspaceKey = workspaceKey,
                noteId = noteId,
                sourceUri = sourceUri,
                now = now()
            )"####)?;
            replace_once(&mut updated, r####"            val noteStillAvailable = data.notes.any { note -> note.id == noteId && !note.isDeleted() }"####, r####"            val noteStillAvailable = data.notes.any { note ->
                note.id == noteId && !note.isDeleted() &&
                    (!allowNonImage || note.canAcceptKnowledgeFile())
            }"####)?;
            updated.push_str(IMAGE_PERSIST);
            replace_once(&mut source, &old, &updated)?;
        }
        EDITOR => {
            // The pending attachment renders its own status: do not also place
            // that status inside the editable caption field.
            replace_once(&mut source,
                "                attachmentId = \"pending:$operationId\",\n                caption = \"正在导入图片…\"",
                "                attachmentId = \"pending:$operationId\",\n                caption = \"\"")?;
            replace_once(&mut source, r####"    fun queueImageImports(uris: List<Uri>) {
        if (uris.isEmpty()) return"####, r####"    fun queueImageImports(uris: List<Uri>, allowNonImage: Boolean = false) {
        if (uris.isEmpty()) return
        if (allowNonImage && (latestNote.encryption != null || !documentTransitionActive ||
            hierarchyHandedOff || isSavingDraft || pendingRevisionRestore != null ||
            viewModel.currentWorkspaceKey() != editorWorkspaceKey)) return
        if (allowNonImage && uris.size > 6) {
            com.ofairyo.gridtimer.i18n.localizedToast(context, "每批最多选择6个文件，请分批上传。", Toast.LENGTH_LONG).show()
            return
        }"####)?;
            replace_once(&mut source, r####"                type = NoteBlockType.IMAGE,
                attachmentId = "pending:$operationId",
                caption = """####, r####"                type = NoteBlockType.IMAGE,
                text = if (allowNonImage) "pending-file" else "",
                attachmentId = "pending:$operationId",
                caption = """####)?;
            replace_once(&mut source, r####"                uri,
                expectedWorkspaceKey = editorWorkspaceKey
            ) { attachment ->
                val pendingIndex"####, r####"                uri,
                expectedWorkspaceKey = editorWorkspaceKey,
                allowNonImage = allowNonImage
            ) { attachment ->
                if (allowNonImage && (!editorSaveCallbackActive.get() ||
                    viewModel.currentWorkspaceKey() != editorWorkspaceKey)) return@importNoteImage
                val pendingIndex"####)?;
            replace_once(&mut source, r####"                        completedBlocks[pendingIndex] = placeholder.copy(
                            attachmentId = attachment.id,"####, r####"                        completedBlocks[pendingIndex] = placeholder.copy(
                            text = "",
                            attachmentId = attachment.id,"####)?;
            // The earlier localization pass owns the toast callee. Match only
            // the invariant argument list so both raw and localized inputs work.
            replace_once(&mut source, r####"(context, "图片导入失败，请重试。", Toast.LENGTH_SHORT).show()"####, r####"(context, if (allowNonImage) "文件导入失败（单个文件限16 MiB），请检查后重试。" else "图片导入失败，请重试。", Toast.LENGTH_SHORT).show()"####)?;
            replace_once(&mut source, r####"    val mediaTranscriptionPicker = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument()
    ) { uri ->"####, r####"    val filePicker = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenMultipleDocuments()
    ) { uris -> queueImageImports(uris, allowNonImage = true) }
    val mediaTranscriptionPicker = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument()
    ) { uri ->"####)?;
            replace_once(&mut source, r####"            onTakePhoto = ::launchCameraCapture,"####, r####"            onPickFile = if (note.encryption == null) ({
                if (documentTransitionActive && !hierarchyHandedOff && !isSavingDraft &&
                    pendingRevisionRestore == null && viewModel.currentWorkspaceKey() == editorWorkspaceKey) {
                    filePicker.launch(arrayOf("*/*"))
                }
            }) else null,
            onTakePhoto = ::launchCameraCapture,"####)?;
            replace_once(&mut source, r####"    onPickImage: () -> Unit,
    onTakePhoto: () -> Unit,
    onTranscribe: () -> Unit,"####, r####"    onPickImage: () -> Unit,
    onPickFile: (() -> Unit)?,
    onTakePhoto: () -> Unit,
    onTranscribe: () -> Unit,"####)?;
            replace_once(&mut source, r####"    val commands = listOf(
        DocumentInsertCommand("text","####, r####"    val commands = listOfNotNull(
        DocumentInsertCommand("text","####)?;
            replace_once(&mut source, r####"        DocumentInsertCommand("camera", "媒体", "拍照","####, r####"        onPickFile?.let { DocumentInsertCommand("file", "媒体", "上传文件", "选择文档、视频或音频（单个16 MiB以内）", "文件 附件 Word PDF 视频 音频 Excel PPT", Icons.Rounded.Description, it) },
        DocumentInsertCommand("camera", "媒体", "拍照","####)?;
            replace_once(&mut source, r####"                                    "正在导入图片…""####, r####"                                    if (block.text == "pending-file") "正在导入文件…" else "正在导入图片…""####)?;
            // The image-insertion transform owns the complete caption field.
            // Do not rewrite its anchor before that transform consumes it.
        }
        "com/ofairyo/gridtimer/data/NoteDocuments.kt" => {
            replace_once(&mut source, r####"internal fun NoteEntry.withImportedImageAttachment(
    importedAttachment: NoteAttachment,
    updatedAtEpochMillis: Long
): NoteEntry? {
    if (isDeleted()) {"####, r####"// The legacy IMAGE block is the portable attachment-reference envelope.
// Actual presentation is selected from NoteAttachment.kind, not the envelope.
internal fun NoteEntry.canAcceptKnowledgeFile(): Boolean =
    kind == NoteEntryKind.DOCUMENT && !isDeleted() && encryption == null &&
        !requiresStructuredKnowledgeReader()

internal fun NoteEntry.withImportedImageAttachment(
    importedAttachment: NoteAttachment,
    updatedAtEpochMillis: Long
): NoteEntry? {
    if (isDeleted() || (importedAttachment.kind != NoteAttachmentKind.IMAGE && !canAcceptKnowledgeFile())) {"####)?;
        }
        "com/ofairyo/gridtimer/ui/TimerViewModel.kt" => {
            replace_once(&mut source, r####"    fun importNoteImage(
        noteId: String,
        sourceUri: Uri,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        onImported: (NoteAttachment?) -> Unit = {}
    ) {"####, r####"    fun importNoteImage(
        noteId: String,
        sourceUri: Uri,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        allowNonImage: Boolean = false,
        onImported: (NoteAttachment?) -> Unit = {}
    ) {"####)?;
            replace_once(&mut source, r####"            onImported(repository.importNoteImage(noteId, sourceUri, expectedWorkspaceKey))"####, r####"            val imported = repository.importNoteImage(noteId, sourceUri, expectedWorkspaceKey, allowNonImage)
            onImported(if (currentWorkspaceKey() == expectedWorkspaceKey) imported else null)"####)?;
        }
        "com/ofairyo/gridtimer/ui/NoteMediaUi.kt" => {
            replace_once(&mut source, r####"    val workspaceKey = LocalNoteMediaWorkspaceKey.current
    val bitmap = rememberAttachmentBitmap(workspaceKey, attachment, maxDimension = 680)"####, r####"    val workspaceKey = LocalNoteMediaWorkspaceKey.current
    if (attachment.kind != NoteAttachmentKind.IMAGE) {
        Surface(
            modifier = Modifier.width(width).let { if (onClick == null) it else it.clickable(onClick = onClick) },
            shape = RoundedCornerShape(12.dp),
            color = MaterialTheme.colorScheme.surfaceVariant
        ) {
            Row(Modifier.padding(12.dp), verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                androidx.compose.material3.Icon(Icons.Rounded.Collections, contentDescription = null)
                Column(Modifier.weight(1f)) {
                    Text(attachment.displayName, maxLines = 2, overflow = TextOverflow.Ellipsis)
                    Text(attachment.kind.name + " · " + attachment.sizeBytes + " 字节",
                        style = MaterialTheme.typography.labelSmall)
                }
            }
        }
        return
    }
    val bitmap = rememberAttachmentBitmap(workspaceKey, attachment, maxDimension = 680)"####)?;
            replace_once(&mut source, r####"                        if (bitmap != null) {
                            Image(
                                bitmap = bitmap,
                                contentDescription = attachment.displayName,
                                modifier = Modifier.fillMaxSize(),
                                contentScale = ContentScale.Fit
                            )
                        } else {
                            CircularProgressIndicator()
                        }"####, r####"                        if (attachment.kind != NoteAttachmentKind.IMAGE) {
                            Column(Modifier.padding(24.dp), horizontalAlignment = Alignment.CenterHorizontally,
                                verticalArrangement = Arrangement.spacedBy(12.dp)) {
                                Text(attachment.displayName, style = MaterialTheme.typography.titleMedium)
                                Text(attachment.mimeType)
                                if (!attachment.isKnowledgeWordDocument()) Text("使用下方打开文件按钮")
                            }
                        } else if (bitmap != null) {
                            Image(
                                bitmap = bitmap,
                                contentDescription = attachment.displayName,
                                modifier = Modifier.fillMaxSize(),
                                contentScale = ContentScale.Fit
                            )
                        } else {
                            CircularProgressIndicator()
                        }"####)?;
            replace_once(&mut source, r####"                    PhysicalButton(
                        label = "保存",
                        icon = Icons.Rounded.SaveAlt,"####, r####"                    if (currentAttachment.isKnowledgeWordDocument()) {
                        if (note != null && note.encryption == null) {
                            androidx.compose.runtime.key(workspaceKey, note.id, currentAttachment) {
                                KnowledgeWordPreviewAction(enabled = true, attachment = currentAttachment,
                                    onSaveToPage = if (readOnly) null else { original, bytes ->
                                        onSaveWordVersion(workspaceKey, note.id, original, bytes)
                                    })
                            }
                        }
                    } else if (currentAttachment.kind != NoteAttachmentKind.IMAGE) {
                        PhysicalButton(
                            label = "打开文件",
                            icon = Icons.Rounded.Collections,
                            accent = accentFor("green"),
                            filled = false,
                            modifier = Modifier.weight(1f),
                            onClick = {
                                // Do not hand protected attachments to other applications.
                                if (note?.encryption != null) return@PhysicalButton
                                scope.launch {
                                    runCatching {
                                        val file = withContext(Dispatchers.IO) {
                                            NoteMediaStore.verifiedAttachmentFile(context, workspaceKey, currentAttachment)
                                        } ?: error("文件不存在或校验失败")
                                        val uri = androidx.core.content.FileProvider.getUriForFile(
                                            context, "${context.packageName}.fileprovider", file)
                                        val intent = android.content.Intent(android.content.Intent.ACTION_VIEW).apply {
                                            setDataAndType(uri, currentAttachment.mimeType)
                                            clipData = android.content.ClipData.newRawUri(file.name, uri)
                                            addFlags(android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION or android.content.Intent.FLAG_ACTIVITY_NEW_TASK)
                                        }
                                        context.startActivity(intent)
                                    }.onFailure {
                                        com.ofairyo.gridtimer.i18n.localizedToast(context, "无法打开文件，请检查文件或安装对应应用。", Toast.LENGTH_LONG).show()
                                    }
                                }
                            }
                        )
                    } else PhysicalButton(
                        label = "保存",
                        icon = Icons.Rounded.SaveAlt,"####)?;
            replace_once(&mut source, r####"    val context = androidx.compose.ui.platform.LocalContext.current
    return produceState<ImageBitmap?>(initialValue = null, attachment.id, maxDimension) {"####, r####"    if (attachment.kind != NoteAttachmentKind.IMAGE) return null
    val context = androidx.compose.ui.platform.LocalContext.current
    return produceState<ImageBitmap?>(initialValue = null, attachment.id, maxDimension) {"####)?;
        }
        _ => {}
    }
    Ok(source)
}

const IMAGE_PERSIST: &str = r####"    // One recovery-journal cleanup per picker batch, only after a successful
    // same-workspace snapshot. Failed/superseded commits retain journals.
    private var pendingImageImportFinalizer: kotlinx.coroutines.Job? = null

    private fun scheduleImageImportPersistence(workspaceKey: String) {
        schedulePersist()
        pendingImageImportFinalizer?.cancel()
        pendingImageImportFinalizer = scope.launch {
            pendingPersistJob?.join()
            val committed = writeMutex.withLock {
                if (activeWorkspaceKey == workspaceKey && dirtySnapshot == null) {
                    lastPersistedSnapshot
                } else {
                    null
                }
            }
            if (committed != null) {
                withContext(Dispatchers.IO) {
                    runCatching {
                        NoteMediaStore.finalizeDurableImports(
                            context = appContext,
                            workspaceKey = workspaceKey,
                            durableData = committed
                        )
                    }.onFailure { failure ->
                        logDiagnosticEvent(
                            category = "notes.attachment.import.journal",
                            message = "Imported metadata committed; journal cleanup deferred.",
                            throwable = failure
                        )
                    }
                }
            }
        }
    }

"####;

#[cfg(test)]
mod tests {
    use super::*;

    fn original(path: &str) -> &'static str {
        super::super::kotlin_sources::SOURCES.iter()
            .find(|entry| entry.path == path).expect("Kotlin source template").contents
    }

    #[test]
    fn streamed_digest_retains_synced_publication_and_readback() {
        let media = render(MEDIA, original(MEDIA)).unwrap();
        let imported = section(&media, "    internal fun importImageIntoFile(", "    internal fun recoverablePendingImports(").unwrap();
        assert!(imported.contains("digestDuringCopy.update(buffer, 0, read)"));
        assert!(!imported.contains("val digest = sha256(temporary)"));
        assert!(imported.contains("output.fd.sync()"));
        assert!(imported.contains("beforePublish(attachment)"));
        assert!(imported.contains("AtomicFileStore.replaceWithSyncedFile(targetFile, temporary)"));
        assert!(imported.contains("sha256(targetFile) == digest"));
        assert!(imported.contains("MAX_IMPORTED_IMAGE_BYTES"));
    }

    #[test]
    fn metadata_is_scoped_debounced_and_crash_recoverable() {
        let repo = render(REPOSITORY, original(REPOSITORY)).unwrap();
        let imported = section(&repo, "    suspend fun importNoteImage(", "    suspend fun deleteNoteAttachment(").unwrap();
        assert!(imported.contains("withImportedImageAttachment("));
        assert!(!imported.contains("importNoteImageAttachmentAppDataJson("));
        assert!(imported.contains("writeMutex.withLock"));
        assert!(imported.contains("scheduleImageImportPersistence(workspaceKey)"));
        assert!(!imported.contains("flushPersistLocked(updated)"));
        assert!(imported.contains("pendingPersistJob?.join()"));
        assert!(imported.contains("dirtySnapshot == null"));
        assert!(imported.contains("lastPersistedSnapshot"));
        assert!(imported.contains("finalizeDurableImports("));
        assert!(imported.contains("activeWorkspaceKey == workspaceKey"));
        assert!(imported.contains("schedulePersistRetry") == false);
    }

    #[test]
    fn document_shows_only_one_import_progress_label() {
        let editor = render(EDITOR, original(EDITOR)).unwrap();
        assert!(editor.contains("attachmentId = \"pending:$operationId\",\n                caption = \"\""));
        assert!(editor.contains("\"正在导入图片…\""));
    }

    #[test]
    fn unrelated_sources_are_unchanged() {
        assert_eq!(render("other.kt", "unchanged").unwrap(), "unchanged");
    }
}
