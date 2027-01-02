// 3.0.3.153 - 纯黑模式保留封面书脊与纸面层次。
// 3.0.3.152 - 统一知识目录与文档子项的纸页、文件夹和触控区域。
// 3.0.3.149 - 文件夹改名时保留超限插入位置之后的原文。
// v3.0.3.31 - Preserve Push/Pop direction for nested knowledge-page transitions.
// v3.0.2.131 - Resolve PDF share localization during composition, never in the click callback.
// v3.0.2.129 - Preview generated Word PDFs in-process before saving or sharing.
// v3.0.2.128 - Open verified Word attachments from the owning knowledge page.
// v3.0.2.126 - Retain the directory surface and title layer across folder changes.
// v3.0.2.124 - Group the archive actions by priority and localize the utility row.
// v3.0.2.123 - Expose stable Word action targets for the signed APK acceptance probe.
// v3.0.2.122 - Edit supported Word paragraphs in a new copy of the source package.
// v3.0.2.121 - Translate the directory title during drawing and retain the outer viewport across navigation.
// v3.0.2.115 - Draw ordinary archive row chrome in the row draw scope, without a separate Surface clip layer.
// v3.0.2.109 - Do not read or render auxiliary sorting state for a directory with fewer than two children.
// v3.0.2.108 - Keep directory action controls and archive chrome stationary; animate only the bounded identity row.
// v3.0.2.97 - Remove per-inline-row animated render nodes from document navigation.
// v3.0.2.69 - Eliminate nested material surfaces from ordinary archive rows.
// v3.0.2.64 - Avoid forced offscreen target for translation-only archive card.
// v3.0.2.57 - Cache directory motion in one bounded offscreen archive-card layer.
// v3.0.2.47 - Bound directory navigation motion to the archive card, retain stationary list geometry.
// v3.0.2.42 - Reduce archive glyph draw passes after measured slow draw commands.
// v3.0.2.41 - Reuse directory hierarchy only for the same live data snapshot.
// v3.0.2.32 - Move exclusion reads off Main and remove redundant directory row layers.
// v3.0.2.21 - Preserve row/header geometry during auxiliary order reads.
// v3.0.2.20 - Avoid competing order-load animation during directory navigation.
// v3.0.2.17 - Avoid snapshot invalidation from navigation bookkeeping and layout coordinates.
// v3.0.2.15 - Render one directory surface with layer-only motion and indexed row actions.
// v3.0.2.15 - Keep hierarchy inputs on bounded pre-admission failure; do not cancel a running transaction.
// v3.0.2.15 - Real directional directory navigation, spring disclosure and tactile feedback.
// v3.0.2.9 - Preserve full hierarchy creation and report the failed save stage.
// v2.13.5.12 - Unified paper and archival surface design on Android knowledge screens.
// v2.13.5.11 - Consistent tactile rows, hierarchy disclosure and contextual entry motion.
// v2.13.5.10 - Prioritize knowledge creation and nest management/legal settings by intent.
// v2.23.4 - Diagnose hierarchy save stages without changing durable write barriers.
// v2.23.3 - Show complete, compact inline child lists in the mobile knowledge page.
// Workspace-local sibling dragging in the full directory; page dates and shared data stay intact.
// Compact page controls while preserving hierarchy navigation and durable handoff.
// v2.23.2.32 - Use the knowledge hierarchy as the single page-location source.
// v2.23.2.30 - Preserve hierarchy handoff and blank-child guards on untouched exits.
// v2.23.2.29 - Navigate and edit knowledge containers without replacing page content.
#[path = "android_word_pdf.rs"]
mod android_word_pdf;

const STUDIO: &str = "com/ofairyo/gridtimer/ui/NoteStudioSheet.kt";
const EDITOR: &str = "com/ofairyo/gridtimer/ui/NoteDocumentEditor.kt";
pub const PATH: &str = "com/ofairyo/gridtimer/ui/KnowledgeHierarchyUi.kt";

fn replace(source: &mut String, old: &str, new: &str) -> Result<(), String> {
    if source.matches(old).count() != 1 {
        return Err(format!(
            "hierarchy anchor is missing or repeated: {}",
            old.lines().next().unwrap_or("")
        ));
    }
    *source = source.replacen(old, new, 1);
    Ok(())
}
fn imports(source: &mut String) {
    let package = source
        .lines()
        .find(|line| line.starts_with("package "))
        .unwrap_or("")
        .to_owned();
    *source = source.replacen(&package, &format!("{package}\nimport com.ofairyo.gridtimer.data.KnowledgeHierarchyIssue\nimport com.ofairyo.gridtimer.data.KnowledgeLocation\nimport com.ofairyo.gridtimer.data.knowledgeHierarchy\nimport com.ofairyo.gridtimer.data.isKnowledgeFolder\nimport com.ofairyo.gridtimer.data.requiresStructuredKnowledgeReader"),1);
}
pub fn render(path: &str, base: &str) -> Result<String, String> {
    let mut source = base.to_owned();
    if path == PATH {
        replace(&mut source, "__WORD_PDF_DRAWING__", android_word_pdf::DRAW)?;
    } else if path.ends_with("/NativeOptimizerBridge.kt") {
        replace(
            &mut source,
            "    fun createNoteFolderAppDataJson(",
            &format!("{BRIDGE}\n    fun createNoteFolderAppDataJson("),
        )?;
    } else if path.ends_with("/TimerRepository.kt") {
        replace(
            &mut source,
            "    suspend fun createNoteFolder(",
            &format!("{REPOSITORY}\n    suspend fun createNoteFolder("),
        )?;
    } else if path.ends_with("/TimerViewModel.kt") {
        replace(
            &mut source,
            "    fun createNoteFolder(",
            &format!("{VIEW_MODEL}\n    fun createNoteFolder("),
        )?;
    } else if path == STUDIO {
        imports(&mut source);
        let from = source
            .find("internal fun NoteStudioSheet(")
            .ok_or("hierarchy studio missing")?;
        let to = source[from..]
            .find("internal fun StickyNoteStudioSheet(")
            .map(|i| i + from)
            .ok_or("hierarchy studio boundary missing")?;
        let mut studio = source[from..to].to_owned();
        replace(
            &mut studio,
            "    val scope = rememberCoroutineScope()",
            &format!("    val scope = rememberCoroutineScope()\n{STUDIO_STATE}"),
        )?;
        // Earlier source transformations can rewrite the pending draft's
        // initializer. Insert at the stable boundary before folder selection
        // instead, and verify both captured editor states are already declared.
        let navigation_anchor = studio
            .find("    val selectedFolderId =")
            .ok_or("hierarchy editor state boundary missing")?;
        let selected_declaration = studio
            .find("    var selectedNoteId ")
            .ok_or("hierarchy selected note state missing")?;
        let pending_declaration = studio
            .find("    var pendingCreatedNote ")
            .ok_or("hierarchy pending draft state missing")?;
        if navigation_anchor <= selected_declaration || navigation_anchor <= pending_declaration {
            return Err("hierarchy navigation functions must follow editor state declarations".into());
        }
        studio.insert_str(navigation_anchor, STUDIO_NAVIGATION);
        replace(&mut studio, "            if (frame == null) {\n                NoteCollectionContent(", &format!("            if (frame == null) {{\n                if (hierarchyVisible) {{\n                    androidx.compose.runtime.CompositionLocalProvider(LocalDocumentTransitionActive provides interactiveFrame) {{\n{HIERARCHY_BROWSER}\n                    }}\n                }} else NoteCollectionContent("))?;
        replace(&mut studio, "                    onManageFolders = { if (isCurrentFrame()) folderManagerVisible = true },", "                    onManageFolders = { if (isCurrentFrame()) { hierarchyVisible = true; hierarchyParentId = null } },")?;
        replace(&mut studio,"                    note = documentNote,", "                    note = documentNote,\n                    hierarchyLocation = hierarchyIndex.location(documentNote.id),\n                    hasHierarchyChildren = hierarchyIndex.children(documentNote.id).isNotEmpty(),\n                    hierarchyContent = { rawNavigate ->\n                        val navigate: (() -> Unit) -> Unit = { action ->\n                            if (isCurrentFrame() && frameAccess.mayInteract()) rawNavigate {\n                                if (isCurrentFrame() && frameAccess.mayInteract()) action()\n                            }\n                        }\n                        KnowledgeHierarchyPanel(index = hierarchyIndex, parentId = documentNote.id,\n                            busy = hierarchyBusy, onBrowse = { parent -> navigate {\n                                pushKnowledgeReturn(); hierarchyParentId = parent; hierarchyVisible = true; selectedNoteId = null; pendingCreatedNote = null\n                            } }, onOpen = { node -> navigate {\n                                if (node.isFolder) { pushKnowledgeReturn(); hierarchyParentId = node.id; hierarchyVisible = true; selectedNoteId = null }\n                                else node.note?.let { child ->\n                                    if (child.isEncryptionLocked()) { pushKnowledgeReturn(); hierarchyParentId = documentNote.id; hierarchyVisible = true; selectedNoteId = null; pendingCreatedNote = null; unlockedNote = null; unlockTarget = child; unlockError = \"\"; pendingUnlockRoute = \"child\" }\n                                    else { pushKnowledgeReturn(); hierarchyVisible = false; selectedNoteId = child.id; pendingCreatedNote = null; unlockedNote = null }\n                                }\n                            } }, onRequest = { request -> navigate { pushKnowledgeReturn(); hierarchyRequest = request; hierarchyParentId = documentNote.id; hierarchyVisible = true; selectedNoteId = null; pendingCreatedNote = null } })\n                    },\n                    onHierarchyLocationChosen = { _ ->\n                        if (isCurrentFrame() && frameAccess.mayInteract()) {\n                            val currentLocation = viewModel.appData.value.knowledgeHierarchy().location(documentNote.id)\n                            pushKnowledgeReturn(); hierarchyRequest = KnowledgeHierarchyRequest(\"move\", documentNote.id, currentLocation.parentId); hierarchyParentId = documentNote.id; hierarchyVisible = true; selectedNoteId = null; pendingCreatedNote = null\n                        }\n                    },")?;
        replace(&mut studio,
            "                    hierarchyLocation = hierarchyIndex.location(documentNote.id),",
            "                    hierarchyLocation = hierarchyIndex.location(documentNote.id),\n                    onDuplicatePage = {\n                        if (isCurrentFrame() && frameAccess.mayInteract() && !hierarchyBusy) {\n                            val sourceId = documentNote.id\n                            val copyId = java.util.UUID.randomUUID().toString()\n                            hierarchyBusy = true; hierarchyMessage = \"\"\n                            pushKnowledgeReturn()\n                            hierarchyParentId = hierarchyIndex.parentOf(sourceId)\n                            hierarchyVisible = true; selectedNoteId = null; pendingCreatedNote = null\n                            viewModel.knowledgeContainerAction(\"duplicate_page\", copyId, sourceId, \"\", workspaceKey) { ok, detail ->\n                                if (hierarchyCallbacksAlive.get() && viewModel.currentWorkspaceKey() == workspaceKey) {\n                                    hierarchyBusy = false\n                                    if (ok) {\n                                        hierarchyVisible = false\n                                        selectedNoteId = copyId; hierarchyMessage = \"\"\n                                    } else hierarchyMessage = detail\n                                }\n                            }\n                        }\n                    },",
        )?;
        replace(&mut studio,
            "                        unlockedNote = null\n                        selectedNoteId = null\n                        pendingCreatedNote = null\n                    },",
            "                        unlockedNote = null\n                        if (!restoreKnowledgeReturn()) { selectedNoteId = null; hierarchyVisible = false; hierarchyParentId = null }\n                        pendingCreatedNote = null\n                    },")?;
        replace(&mut studio,
            "                    onOpenNote = open@ { note ->\n                        if (!isCurrentFrame()) return@open",
            "                    onOpenNote = open@ { note ->\n                        if (!isCurrentFrame()) return@open\n                        knowledgeBackStack = arrayListOf()\n                        knowledgeNavigationBackward = false\n                        hierarchyVisible = false; hierarchyParentId = null; pendingUnlockRoute = null")?;
        replace(&mut studio,
            "                        selectedNoteId = unlocked.id\n                        searchLocateQuery = null",
            "                        if (pendingUnlockRoute == \"browser\") pushKnowledgeReturn()\n                        if (pendingUnlockRoute != null) hierarchyVisible = false\n                        pendingUnlockRoute = null\n                        selectedNoteId = unlocked.id\n                        searchLocateQuery = null")?;
        replace(&mut studio,
            "                    unlockTarget = null\n                    unlockError = \"\"",
            "                    unlockTarget = null\n                    unlockError = \"\"\n                    if (pendingUnlockRoute == \"child\") restoreKnowledgeReturn()\n                    pendingUnlockRoute = null")?;
        // The request owns a workspace-scoped callback. A stale callback cannot select another account's page.
        let end = "    unlockTarget?.let { target ->";
        replace(&mut studio, end, &format!("{STUDIO_DIALOG}\n{end}"))?;
        source.replace_range(from..to, &studio);
    } else if path == EDITOR {
        imports(&mut source);
        replace(
            &mut source,
            "    if (note.hasStructuredKnowledge()) {",
            "    if (note.requiresStructuredKnowledgeReader()) {",
        )?;
        replace(&mut source,"    onAskKnowledge: (NoteEntry) -> Unit = {}", "    onAskKnowledge: (NoteEntry) -> Unit = {},\n    hierarchyContent: @Composable ((() -> Unit) -> Unit) -> Unit = {},\n    onHierarchyLocationChosen: (String?) -> Unit = {},\n    hierarchyLocation: KnowledgeLocation? = null,\n    hasHierarchyChildren: Boolean = false,\n    onDuplicatePage: () -> Unit = {}")?;
        replace(&mut source,"        }, onPreviewImage = onRequestPreviewAttachment)", "        }, onPreviewImage = onRequestPreviewAttachment, hierarchyContent = hierarchyContent)")?;
        replace(&mut source, "    val documentTransitionActive = LocalDocumentTransitionActive.current", "    val documentTransitionActive = LocalDocumentTransitionActive.current\n    var hierarchyHandedOff by remember(note.id, LocalNoteMediaWorkspaceKey.current) { mutableStateOf(false) }")?;
        replace(&mut source, "        if (isSavingDraft || pendingRevisionRestore != null) return@LaunchedEffect", "        if (hierarchyHandedOff || isSavingDraft || pendingRevisionRestore != null) return@LaunchedEffect")?;
        replace(&mut source, "    ) {\n        // An unchanged visit owns no new write.", "    ) {\n        if (hierarchyHandedOff) { onComplete(true); return }\n        // An unchanged visit owns no new write.")?;
        replace(&mut source, "        val visitNeedsBlankDeletion = deleteBlankDraft && blankDraftDeletionEligibleAtEntry &&", "        val visitNeedsBlankDeletion = deleteBlankDraft && blankDraftDeletionEligibleAtEntry && !hasHierarchyChildren && latestNote.document.knowledge == null &&")?;
        replace(&mut source, "            blankDraftDeletionEligibleAtEntry = note.isBlankDraft()", "            blankDraftDeletionEligibleAtEntry = note.isBlankDraft() && note.document.knowledge == null && !hasHierarchyChildren")?;
        replace(&mut source, "        val needsBlankDeletion = deleteBlankDraft &&", "        val needsBlankDeletion = deleteBlankDraft && !hasHierarchyChildren && candidate.document.knowledge == null &&")?;
        replace(&mut source, "            deleteBlankDraft = deleteBlankDraft && blankDraftDeletionEligibleAtEntry", "            deleteBlankDraft = deleteBlankDraft && blankDraftDeletionEligibleAtEntry && !hasHierarchyChildren && candidate.document.knowledge == null")?;
        // Every regular-editor snapshot retains rich/knowledge metadata from the authoritative record.
        // This covers autosave, cancelled imports, preview and durable navigation.
        source = source.replace(
            "val document = NoteDocument(",
            "val document = latestNote.document.copy(",
        );
        replace(
            &mut source,
            "    fun undoDraft() {",
            &format!("{EDITOR_NAVIGATION}\n    fun undoDraft() {{"),
        )?;
        replace(&mut source,"        item(key = \"document-editor-properties\") {", "        item(key = \"document-editor-hierarchy\") { hierarchyContent(::navigateHierarchy) }\n        item(key = \"document-editor-properties\") {")?;
        replace(
            &mut source,
            "                if (previewNote.encryption == null) encryptDialogVisible = true",
            r####"                if (previewNote.encryption == null && folders.any { it.id == previewNote.id }) {
                    localizedToast(context, "从旧文件夹转换的记录暂不支持加密，原内容已保留。", Toast.LENGTH_LONG).show()
                } else if (previewNote.encryption == null && (previewNote.isKnowledgeFolder() || hasHierarchyChildren ||
                    (previewNote.document.knowledge?.get("parentId") as? kotlinx.serialization.json.JsonPrimitive)?.content.orEmpty().isNotBlank())) {
                    localizedToast(context, "先将子项移出、转为页面并移到知识目录根级，再加密。", Toast.LENGTH_LONG).show()
                } else if (previewNote.encryption == null) encryptDialogVisible = true"####,
        )?;
        // Folder selection now commits through the hierarchy action. Text edits must
        // retain the current repository location if another device moved the page.
        let location_anchor =
            "                pinned = pinned,\n                folderId = folderId";
        let other_location_anchor = "            pinned = pinned,\n            folderId = folderId";
        if source.matches(location_anchor).count() + source.matches(other_location_anchor).count()
            != 4
        {
            return Err("hierarchy editor snapshot locations missing".into());
        }
        source = source
            .replace(
                location_anchor,
                "                pinned = pinned,\n                folderId = latestNote.folderId",
            )
            .replace(
                other_location_anchor,
                "            pinned = pinned,\n            folderId = latestNote.folderId",
            );
        // The breadcrumb is the sole location summary. The properties dialog opens
        // the complete hierarchy picker instead of maintaining a second legacy list.
        replace(&mut source,
            "                folderLabel = folders.firstOrNull { it.id == folderId }?.name ?: \"不放文件夹\",\n",
            "                enabled = documentTransitionActive && !isSavingDraft && pendingRevisionRestore == null,\n")?;
        replace(
            &mut source,
            "private fun DocumentPropertyStrip(\n    folderLabel: String,",
            "private fun DocumentPropertyStrip(\n    enabled: Boolean,",
        )?;
        replace(
            &mut source,
            "        DocumentMetaChip(folderLabel, accent, onOpenProperties)\n",
            "",
        )?;
        replace(&mut source,
            "        DocumentMetaChip(\"＋ 属性\", MaterialTheme.colorScheme.onSurface.copy(alpha = 0.68f), onOpenProperties)",
            "        androidx.compose.material3.OutlinedButton(enabled = enabled, onClick = onOpenProperties, modifier = Modifier.heightIn(min = 48.dp)) { Text(\"属性\") }")?;
        replace(&mut source,
            "            folders = folders,\n            folderId = folderId,\n            accentSeed = accentSeed,",
            "            location = hierarchyLocation,\n            canChangeLocation = documentTransitionActive && !isSavingDraft && pendingRevisionRestore == null && hierarchyLocation?.canMove == true,\n            accentSeed = accentSeed,")?;
        replace(&mut source,
            "            onFolderChange = { recordChange(currentDraftState().copy(folderId = it)) },",
            "            onChangeLocation = {\n                val location = hierarchyLocation\n                if (location?.canMove == true && documentTransitionActive && !isSavingDraft && pendingRevisionRestore == null) {\n                    documentPropertiesVisible = false\n                    navigateHierarchy { onHierarchyLocationChosen(location.parentId) }\n                }\n            },")?;
        replace(&mut source,
            "private fun DocumentPropertyDialog(\n    folders: List<NoteFolder>,\n    folderId: String?,",
            "private fun DocumentPropertyDialog(\n    location: KnowledgeLocation?,\n    canChangeLocation: Boolean,")?;
        replace(&mut source,
            "    onFolderChange: (String?) -> Unit,\n    onAccentChange: (String) -> Unit\n) {\n    Dialog(onDismissRequest = onDismiss)",
            "    onChangeLocation: () -> Unit,\n    onAccentChange: (String) -> Unit\n) {\n    Dialog(onDismissRequest = onDismiss)")?;
        replace(&mut source, LEGACY_LOCATION_PROPERTY, LOCATION_PROPERTY)?;
        replace(
            &mut source,
            "\"属性\", \"文件夹与页面色调\"",
            "\"属性\", \"位置与页面色调\"",
        )?;
        // The menu duplicates only after the draft is durably saved. A failed
        // save leaves the original editor visible and does not create a copy.
        replace(&mut source,
            "            onCaptureRevision = {\n                documentMoreVisible = false",
            "            onDuplicatePage = {\n                documentMoreVisible = false\n                if (documentTransitionActive && !isSavingDraft && pendingRevisionRestore == null) {\n                    navigateHierarchy { onDuplicatePage() }\n                }\n            },\n            onCaptureRevision = {\n                documentMoreVisible = false",
        )?;
        let menu_start = source.find("private fun DocumentMoreDialog(")
            .ok_or("document more dialog is missing")?;
        let menu_end = source[menu_start..].find("private fun DocumentShareExportDialog(")
            .map(|offset| menu_start + offset)
            .ok_or("document more dialog end is missing")?;
        let mut menu = source[menu_start..menu_end].to_owned();
        replace(&mut menu,
            "    onCaptureRevision: () -> Unit,",
            "    onDuplicatePage: () -> Unit,\n    onCaptureRevision: () -> Unit,")?;
        replace(&mut menu,
            "                DocumentMenuRow(Icons.Rounded.Save, \"创建命名版本\", \"保留当前完整稿\", accentFor(\"amber\"), onClick = onCaptureRevision)",
            "                DocumentMenuRow(Icons.Rounded.Save, \"创建命名版本\", \"保留当前完整稿\", accentFor(\"amber\"), onClick = onCaptureRevision)\n                DocumentMenuRow(Icons.Rounded.ContentCopy, \"创建副本\", \"在原位置创建独立的同级页面\", accentFor(\"blue\"), onClick = onDuplicatePage)")?;
        source.replace_range(menu_start..menu_end, &menu);
        source.push_str(LOCATION_PRESENTATION);
        compact_editor_toolbar(&mut source)?;
    } else if path.ends_with("/StructuredKnowledgeReader.kt") {
        replace(&mut source,"    onPreviewImage: (String) -> Unit\n", "    hierarchyContent: @Composable ((() -> Unit) -> Unit) -> Unit = {},\n    onPreviewImage: (String) -> Unit\n")?;
        replace(&mut source,"            item(key = \"structured_header\") {", "            item(key = \"structured_hierarchy\") { hierarchyContent { action ->\n                if (transitionActive && !saving && draft == null && !insertOpen && latestWorkspace == workspace) action()\n            } }\n            item(key = \"structured_header\") {")?;
        replace(&mut source,"                    (page?.get(\"properties\") as? JsonObject)?.forEach { (key, value) ->", "                    (page?.get(\"properties\") as? JsonObject)?.filterKeys { it !in setOf(\"__tenrate_container_kind\", \"__tenrate_legacy_folder\") }?.forEach { (key, value) ->")?;
    }
    Ok(source)
}

fn compact_editor_toolbar(source: &mut String) -> Result<(), String> {
    replace(source,
        "                enabled = documentTransitionActive && !isSavingDraft && pendingRevisionRestore == null,\n                pinned = pinned,",
        "                enabled = documentTransitionActive && !isSavingDraft && pendingRevisionRestore == null,\n                hasPreviewSwitch = markdownPreviewAvailable,\n                showingPreview = showingMarkdownPreview,\n                onEdit = { if (documentTransitionActive && !isSavingDraft && pendingRevisionRestore == null) beginEditing(requestBodyFocus = true) },\n                onPreview = { if (documentTransitionActive && !isSavingDraft && pendingRevisionRestore == null) beginMarkdownPreview() },\n                pinned = pinned,")?;
    let preview_start = source.find("        if (markdownPreviewAvailable) {\n            item(key = \"document-editor-preview-switch\") {")
        .ok_or("compact editor preview switch missing")?;
    let preview_end = source[preview_start..]
        .find("        if (showingMarkdownPreview) {")
        .map(|offset| preview_start + offset)
        .ok_or("compact editor preview boundary missing")?;
    source.replace_range(preview_start..preview_end, "");
    let strip_start = source
        .find("@Composable\nprivate fun DocumentPropertyStrip(")
        .ok_or("compact property strip missing")?;
    let strip_end = source[strip_start..]
        .find("@Composable\nprivate fun DocumentMetaChip(")
        .map(|offset| strip_start + offset)
        .ok_or("compact property strip boundary missing")?;
    source.replace_range(strip_start..strip_end, COMPACT_PROPERTY_STRIP);
    Ok(())
}

const COMPACT_PROPERTY_STRIP: &str = r####"@Composable
private fun DocumentPropertyStrip(
    enabled: Boolean,
    hasPreviewSwitch: Boolean,
    showingPreview: Boolean,
    onEdit: () -> Unit,
    onPreview: () -> Unit,
    pinned: Boolean,
    encrypted: Boolean,
    accent: Color,
    onOpenProperties: () -> Unit
) {
    Row(
        modifier = Modifier.fillMaxWidth().perforatedRule(MaterialTheme.colorScheme.outlineVariant)
            .horizontalScroll(rememberScrollState()).padding(bottom = 3.dp),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        androidx.compose.material3.TextButton(enabled = enabled, onClick = onOpenProperties,
            modifier = Modifier.heightIn(min = 48.dp)) { Text("属性", maxLines = 1, softWrap = false) }
        if (hasPreviewSwitch) {
            androidx.compose.material3.FilterChip(selected = !showingPreview, enabled = enabled,
                onClick = onEdit, modifier = Modifier.heightIn(min = 48.dp),
                colors = androidx.compose.material3.FilterChipDefaults.filterChipColors(
                    selectedContainerColor = MaterialTheme.colorScheme.primary,
                    selectedLabelColor = MaterialTheme.colorScheme.onPrimary),
                label = { Text("编辑原文", maxLines = 1, softWrap = false) })
            androidx.compose.material3.FilterChip(selected = showingPreview, enabled = enabled,
                onClick = onPreview, modifier = Modifier.heightIn(min = 48.dp),
                colors = androidx.compose.material3.FilterChipDefaults.filterChipColors(
                    selectedContainerColor = MaterialTheme.colorScheme.primary,
                    selectedLabelColor = MaterialTheme.colorScheme.onPrimary),
                label = { Text("公式预览", maxLines = 1, softWrap = false) })
        }
        if (pinned) Text("已置顶", modifier = Modifier.padding(horizontal = 6.dp),
            style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        if (encrypted) Text("已加密", modifier = Modifier.padding(horizontal = 6.dp),
            style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

"####;

const BRIDGE: &str = r####"    fun knowledgeContainerActionAppDataJson(raw: String, action: String, id: String,
        parentId: String, title: String, now: Long): String? {
        if (!nativeAvailable) return null
        return runCatching { nativeKnowledgeContainerActionAppDataJson(raw, action, id, parentId, title, now) }.getOrNull()
    }
    private external fun nativeKnowledgeContainerActionAppDataJson(raw: String, action: String,
        id: String, parentId: String, title: String, now: Long): String?
    fun knowledgeContainerCreateNoteJson(raw: String, action: String, id: String,
        parentId: String, title: String, now: Long): String? {
        if (!nativeAvailable) return null
        return runCatching { nativeKnowledgeContainerCreateNoteJson(raw, action, id, parentId, title, now) }.getOrNull()
    }
    private external fun nativeKnowledgeContainerCreateNoteJson(raw: String, action: String,
        id: String, parentId: String, title: String, now: Long): String?
"####;
const REPOSITORY: &str = r####"    internal suspend fun knowledgeContainerAction(action: String, id: String, parentId: String,
        title: String, expectedWorkspaceKey: String): Pair<Boolean, String> {
        awaitInitialized()
        var applied = false
        var transformEntered = false
        var nativeFailure = "not_run"
        val creating = action == "create_page" || action == "create_folder"
        val operationStarted = System.nanoTime()
        fun recordHierarchyStage(phase: String, started: Long) {
            val elapsedMs = (System.nanoTime() - started).coerceAtLeast(0L) / 1_000_000L
            if (elapsedMs >= 1_000L) {
                // Fixed phase names only. Never write a title, note ID or workspace identity.
                logDiagnosticEvent(
                    category = "notes.local_save.latency",
                    message = "phase=$phase durationMs=$elapsedMs"
                )
            }
        }
        try {
            val attempt = withContext(NonCancellable) {
                updateDataDetailed(expectedWorkspaceKey = expectedWorkspaceKey,
                    hierarchyCreateNoteId = if (creating) id else null,
                    persistImmediately = true, publishAfterDurable = true) { data ->
                    transformEntered = true
                    val encodeStarted = System.nanoTime()
                    // Only ancestors and their legacy projections are serialized to the Rust
                    // create validator. Unrelated old records cannot reject this legal insertion.
                    val createContext = if (creating) data.knowledgeCreationContext(id, parentId) else null
                    val scopedJson = createContext?.let { json.encodeToString(it) }
                    recordHierarchyStage("hierarchy_encode", encodeStarted)
                    val mutationAt = now()
                    val fastStarted = System.nanoTime()
                    val newNodeJson = scopedJson?.let { raw ->
                        NativeOptimizerBridge.knowledgeContainerCreateNoteJson(
                            raw, action, id, parentId, title, mutationAt)
                    }
                    recordHierarchyStage("hierarchy_fast_create", fastStarted)
                    val createDelta = newNodeJson?.let { rawDelta ->
                        runCatching {
                            val patch = json.parseToJsonElement(rawDelta) as?
                                kotlinx.serialization.json.JsonObject
                            val position = patch?.get("position")?.toString()?.toIntOrNull()
                            val note = patch?.get("note")?.let {
                                json.decodeFromString(NoteEntry.serializer(), it.toString())
                            }
                            if (position != null && position in 0..data.notes.size &&
                                note != null && note.id == id) position to note else null
                        }.getOrNull()
                    }
                    if (createDelta != null) {
                        applied = true
                        // A scoped Rust position refers only to ancestor notes. Insert the
                        // new node without moving or serializing unrelated existing notes.
                        val notes = data.notes.toMutableList().apply {
                            add(createDelta.second)
                        }
                        data.copy(notes = notes)
                    } else {
                        // Dangling descendants or an unrecognized/corrupt result must
                        // take the original lossless full-tree path, never a partial write.
                        val nativeStarted = System.nanoTime()
                        // Finance can pair amountMinor=1..99 with the default amount=0.
                        // Rust requires the explicit zero on the wire. Use the same
                        // lossless encoding as the durable snapshot; leave its guard intact.
                        val originalJson = strictPersistedJson.encodeToString(data)
                        val mutatedJson = NativeOptimizerBridge.knowledgeContainerActionAppDataJson(
                            originalJson, action, id, parentId, title, mutationAt)
                        recordHierarchyStage("hierarchy_rust_mutation", nativeStarted)
                        val decodeStarted = System.nanoTime()
                        val decoded = mutatedJson?.let { decodeNativeAppData(it) }
                        nativeFailure = when {
                            mutatedJson == null -> "native_return_none"
                            decoded == null -> "strict_decode_rejected"
                            else -> "none"
                        }
                        recordHierarchyStage("hierarchy_decode", decodeStarted)
                        decoded?.also { applied = true } ?: data
                    }
                }
            }
            val committed = applied && attempt.succeeded
            val failureStage = when {
                committed -> "committed"
                !transformEntered -> "before_mutation"
                !applied -> "native_validation"
                else -> "durable_write"
            }
            if (!committed) logDiagnosticEvent(
                category = "notes.local_save.hierarchy_failure",
                // Only a fixed phase code. Never log the action's operands or raw JSON.
                message = if (failureStage == "native_validation") "stage=$failureStage result=$nativeFailure"
                    else "stage=$failureStage"
            )
            val detail = when (failureStage) {
                "committed" -> "本地已保存"
                "before_mutation" -> "本地资料暂不可写，或工作区已变化。请保留输入并导出诊断日志。"
                "native_validation" -> "目录结构或本地资料校验未通过。请保留输入并导出诊断日志。"
                else -> "本地保存未完成。请重试；若仍失败，请导出诊断日志。"
            }
            return committed to detail
        } finally {
            recordHierarchyStage("hierarchy_action_total", operationStarted)
        }
    }
"####;
const VIEW_MODEL: &str = r####"    internal fun knowledgeContainerAction(action: String, id: String, parentId: String,
        title: String, expectedWorkspaceKey: String = currentWorkspaceKey(),
        onStage: (String) -> Unit = {}, onComplete: (Boolean, String) -> Unit) {
        var detail = "前序保存尚未完成，本次操作没有写入。已保留输入，可稍后重试。"
        val completion = noteMutationController.enqueueHierarchy {
            if (currentWorkspaceKey() != expectedWorkspaceKey) {
                detail = "工作区已变化，本次操作没有写入。"
                return@enqueueHierarchy com.ofairyo.gridtimer.data.NoteSaveResult.failed(
                    com.ofairyo.gridtimer.data.NoteSaveFailure.WORKSPACE_CHANGED)
            }
            withContext(kotlinx.coroutines.Dispatchers.Main.immediate) { onStage("writing") }
            detail = "本地写入未完成，请保留输入并导出诊断日志。"
            val result = repository.knowledgeContainerAction(action, id, parentId, title, expectedWorkspaceKey)
            detail = result.second
            if (result.first) com.ofairyo.gridtimer.data.NoteSaveResult.committed()
            else com.ofairyo.gridtimer.data.NoteSaveResult.failed(com.ofairyo.gridtimer.data.NoteSaveFailure.QUEUE_UNAVAILABLE)
        }
        viewModelScope.launch {
            val result = completion.await()
            val sameWorkspace = currentWorkspaceKey() == expectedWorkspaceKey
            val ok = sameWorkspace && result.committed
            onComplete(ok, if (!sameWorkspace) "工作区已变化。" else if (ok) "本地已保存" else detail)
        }
    }
"####;
const STUDIO_STATE: &str = r####"    val hierarchyIndex = remember(appData.notes, appData.noteFolders) { appData.knowledgeHierarchy() }
    val hierarchyMoveHistoryContext = androidx.compose.ui.platform.LocalContext.current
    var hierarchyVisible by rememberSaveable(workspaceKey) { mutableStateOf(false) }
    var hierarchyParentId by rememberSaveable(workspaceKey) { mutableStateOf<String?>(null) }
    var hierarchyRequest by remember(workspaceKey) { mutableStateOf<KnowledgeHierarchyRequest?>(null) }
    var hierarchyBusy by remember(workspaceKey) { mutableStateOf(false) }
    var hierarchyStage by remember(workspaceKey) { mutableStateOf("waiting") }
    var hierarchyMessage by remember(workspaceKey) { mutableStateOf("") }
    val hierarchyCallbacksAlive = remember(workspaceKey) { java.util.concurrent.atomic.AtomicBoolean(true) }
    DisposableEffect(hierarchyCallbacksAlive) { onDispose { hierarchyCallbacksAlive.set(false) } }
    LaunchedEffect(hierarchyIndex, hierarchyParentId) {
        if (hierarchyParentId != null && !hierarchyIndex.nodes.containsKey(hierarchyParentId)) hierarchyParentId = null
    }

    // Record view and location separately from the visible editor selection.
    // Store four saved-state-safe strings per frame without touching the note data.
    var knowledgeBackStack by rememberSaveable(workspaceKey) { mutableStateOf(arrayListOf<String>()) }
    var knowledgeNavigationBackward by rememberSaveable(workspaceKey) { mutableStateOf(false) }
    var pendingUnlockRoute by remember(workspaceKey) { mutableStateOf<String?>(null) }

"####;
const STUDIO_NAVIGATION: &str = r####"    fun pushKnowledgeReturn() {
        knowledgeNavigationBackward = false
        knowledgeBackStack = ArrayList(knowledgeBackStack).apply {
            add(when { selectedNoteId != null -> "document"; hierarchyVisible -> "directory"; else -> "collection" })
            add(selectedNoteId.orEmpty())
            add(if (hierarchyVisible) "1" else "0")
            add(hierarchyParentId.orEmpty())
        }
    }
    fun restoreKnowledgeReturn(): Boolean {
        while (knowledgeBackStack.size >= 4) {
            val frame = knowledgeBackStack.takeLast(4)
            knowledgeBackStack = ArrayList(knowledgeBackStack.dropLast(4))
            val noteId = frame[1].takeIf { it.isNotEmpty() }
            if (frame[0] == "document") {
                val source = noteId?.let(hierarchyIndex.nodes::get)?.note
                if (source == null || source.isDeleted() || source.isEncryptionLocked()) continue
            }
            knowledgeNavigationBackward = true
            hierarchyVisible = frame[2] == "1"
            hierarchyParentId = frame[3].takeIf { it.isNotEmpty() && hierarchyIndex.nodes.containsKey(it) }
            selectedNoteId = if (frame[0] == "document") noteId else null
            pendingCreatedNote = null
            return true
        }
        return false
    }
    fun knowledgeReturnIsDocument(id: String?): Boolean {
        val frame = knowledgeBackStack
        return id != null && frame.size >= 4 && frame[frame.size - 4] == "document" &&
            frame[frame.size - 3] == id
    }
"####;
const HIERARCHY_BROWSER: &str = r####"                    KnowledgeHierarchyBrowser(index = hierarchyIndex, parentId = hierarchyParentId,
                        currentScope = { renderedIndex, renderedScope, renderedInteractive ->
                            if (!hierarchyCallbacksAlive.get() || !isCurrentFrame() || !hierarchyVisible) null
                            else {
                                // Navigation and drag validation both run on Main. Reuse the
                                // already rendered index only when it describes the exact live
                                // immutable snapshot; a newer snapshot must still be validated.
                                val liveData = viewModel.appData.value
                                val liveIndex = if (liveData === appData) hierarchyIndex else liveData.knowledgeHierarchy()
                                val liveWorkspace = viewModel.currentWorkspaceKey()
                                val liveParent = hierarchyParentId
                                val interactive = com.ofairyo.gridtimer.data.knowledgeDirectoryCollectionMayInteract(
                                    currentFrame = isCurrentFrame(), collectionFrame = frame == null,
                                    visible = hierarchyVisible, busy = hierarchyBusy || hierarchyRequest != null)
                                if (liveData === appData && liveIndex === renderedIndex && renderedScope != null &&
                                    renderedScope.workspaceKey == liveWorkspace && renderedScope.parentId == liveParent &&
                                    renderedInteractive == interactive) renderedScope
                                else com.ofairyo.gridtimer.data.knowledgeDirectoryOrderScope(
                                    liveIndex, liveWorkspace, liveParent, canInteract = interactive)
                            }
                        },
                        busy = hierarchyBusy, message = hierarchyMessage, onBack = {
                            if (isCurrentFrame() && !hierarchyBusy) {
                                val parent = hierarchyParentId?.let(hierarchyIndex::parentOf)
                                if (knowledgeReturnIsDocument(hierarchyParentId) || knowledgeReturnIsDocument(parent)) {
                                    restoreKnowledgeReturn()
                                } else if (hierarchyParentId != null) hierarchyParentId = parent
                                else if (!restoreKnowledgeReturn()) hierarchyVisible = false
                            }
                        }, onBrowse = { if (isCurrentFrame() && !hierarchyBusy) {
                            if (knowledgeReturnIsDocument(it)) restoreKnowledgeReturn() else hierarchyParentId = it
                        } }, onOpen = { node ->
                            if (isCurrentFrame() && !hierarchyBusy && hierarchyIndex.issues[node.id] != KnowledgeHierarchyIssue.IDENTITY_CONFLICT) node.note?.let { note ->
                                if (note.isEncryptionLocked()) { unlockTarget = note; unlockError = ""; pendingUnlockRoute = "browser" }
                                else { pushKnowledgeReturn(); hierarchyVisible = false; pendingCreatedNote = null; unlockedNote = null; selectedNoteId = note.id; searchLocateQuery = null }
                            }
                        }, onRequest = { if (isCurrentFrame() && !hierarchyBusy) hierarchyRequest = it })
"####;
const STUDIO_DIALOG: &str = r####"    // A document and the directory manager are mutually exclusive routes.
    // This also handles unlocked documents and restored editor selections.
    hierarchyRequest?.let { request ->
        val requestLocation = request.id?.let(hierarchyIndex::location)
        // Preserve the identity of a creation when its confirmation is retried.
        val operationId = remember(request, workspaceKey) { request.id ?: java.util.UUID.randomUUID().toString() }
        KnowledgeHierarchyActionDialog(request = request, index = hierarchyIndex, workspaceKey = workspaceKey, busy = hierarchyBusy, stage = hierarchyStage,
            error = hierarchyMessage, onDismiss = { if (!hierarchyBusy) { hierarchyRequest = null; hierarchyMessage = "" } },
            onSubmit = submit@ { parent, title ->
                if (!hierarchyBusy && hierarchyCallbacksAlive.get() && viewModel.currentWorkspaceKey() == workspaceKey) {
                    if (request.action == "move") {
                        val currentIndex = viewModel.appData.value.knowledgeHierarchy()
                        val currentLocation = currentIndex.location(request.id.orEmpty())
                        if (currentLocation.parentId != requestLocation?.parentId || currentLocation.issue != requestLocation?.issue ||
                            currentLocation.ancestors.map { it.id } != requestLocation?.ancestors?.map { it.id } ||
                            !currentIndex.canMoveTo(request.id.orEmpty(), parent)) {
                            hierarchyMessage = "页面位置或权限已变化，请重新选择位置。"
                            return@submit
                        }
                    }
                    hierarchyBusy = true; hierarchyStage = "waiting"; hierarchyMessage = ""
                    val id = operationId
                    viewModel.knowledgeContainerAction(request.action, id, parent.orEmpty(), title, workspaceKey,
                        onStage = { phase -> if (hierarchyCallbacksAlive.get() && viewModel.currentWorkspaceKey() == workspaceKey) hierarchyStage = phase }) { ok, detail ->
                        if (hierarchyCallbacksAlive.get() && viewModel.currentWorkspaceKey() == workspaceKey) {
                            hierarchyBusy = false
                            if (ok) {
                                if (request.action == "move") runCatching {
                                    recordKnowledgeMoveDestination(hierarchyMoveHistoryContext, workspaceKey, parent)
                                }
                                hierarchyRequest = null
                                if (request.action == "create_page") {
                                    if (!knowledgeReturnIsDocument(parent)) pushKnowledgeReturn()
                                    hierarchyVisible = false; selectedNoteId = id
                                }
                                if (request.action == "create_folder" || request.action == "to_folder") {
                                    hierarchyVisible = true; hierarchyParentId = id; selectedNoteId = null; pendingCreatedNote = null
                                }
                                if (request.action == "to_page") {
                                    hierarchyParentId = parent; pushKnowledgeReturn()
                                    hierarchyVisible = false; selectedNoteId = id
                                }
                            } else hierarchyMessage = detail
                        }
                    }
                }
            })
    }
"####;
const EDITOR_NAVIGATION: &str = r####"    fun navigateHierarchy(action: () -> Unit) {
        if (!documentTransitionActive || isSavingDraft || pendingRevisionRestore != null) return
        focusManager.clearFocus(force = true); exitKeyboard?.hide()
        isSavingDraft = true
        persistLatestDraft("knowledge_hierarchy_navigation", deleteBlankDraft = false) { saved ->
            isSavingDraft = false
            if (!editorSaveCallbackActive.get() || viewModel.currentWorkspaceKey() != editorWorkspaceKey) return@persistLatestDraft
            if (saved) {
                hierarchyHandedOff = true
                editorSessionViewModel.clear(note.id, editorWorkspaceKey, editorSession)
                action()
            }
            else localizedToast(context, "尚未保存成功，保留当前页面，请重试。", Toast.LENGTH_LONG).show()
        }
    }
"####;

const LEGACY_LOCATION_PROPERTY: &str = r####"                Text("文件夹", style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.SemiBold))
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    FlowusDocChip("不放文件夹", folderId == null, accent) { onFolderChange(null) }
                    folders.forEach { folder ->
                        FlowusDocChip(folder.name, folderId == folder.id, accentFor("blue")) {
                            onFolderChange(folder.id)
                        }
                    }
                }"####;

const LOCATION_PROPERTY: &str = r####"                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("当前位置", style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.SemiBold))
                    Text(knowledgeLocationPath(location), style = MaterialTheme.typography.bodyMedium)
                    knowledgeLocationMessage(location)?.let { detail ->
                        Text(detail, style = MaterialTheme.typography.bodySmall,
                            color = if (location?.issue != null) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    if (!canChangeLocation && location?.canMove == true) {
                        Text("正在处理当前页面，请稍后更改位置。", style = MaterialTheme.typography.bodySmall)
                    }
                    androidx.compose.material3.OutlinedButton(
                        enabled = canChangeLocation,
                        onClick = onChangeLocation,
                        modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)
                    ) { Text("更改位置") }
                }"####;

const LOCATION_PRESENTATION: &str = r####"

internal fun knowledgeLocationPath(location: KnowledgeLocation?): String = when {
    location == null || !location.available -> "位置尚未载入"
    location.issue != null -> "上级位置待核对"
    else -> (listOf("知识目录") + location.ancestors.map { it.title.ifBlank { "无标题" } }).joinToString(" / ")
}

internal fun knowledgeLocationMessage(location: KnowledgeLocation?): String? = when {
    location == null || !location.available -> "页面位置暂不可用，请返回目录后重新打开。"
    location.issue == KnowledgeHierarchyIssue.MISSING_PARENT -> if (location.canMove) "原上级已不存在，请重新选择位置。" else "原上级已不存在；当前页面只读，暂不能更改位置。"
    location.issue == KnowledgeHierarchyIssue.INACCESSIBLE_PARENT -> if (location.canMove) "原上级当前不可访问，请重新选择位置。" else "原上级不可访问；当前页面只读，暂不能更改位置。"
    location.issue == KnowledgeHierarchyIssue.CYCLE -> if (location.canMove) "目录关系存在循环，请重新选择位置。" else "目录关系存在循环；当前页面只读，暂不能更改位置。"
    location.issue == KnowledgeHierarchyIssue.IDENTITY_CONFLICT -> if (location.canMove) "上级目录存在编号冲突，请重新选择位置。" else "记录编号冲突，暂不能更改位置。"
    !location.canMove -> "当前页面为只读、已加密或暂不支持修改，不能更改位置。"
    else -> null
}
"####;

pub const CONTENTS: &str = r####"package com.ofairyo.gridtimer.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.Image
import androidx.compose.foundation.clickable
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.awaitLongPressOrCancellation
import androidx.compose.foundation.gestures.drag
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.animation.expandVertically
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.*
import androidx.compose.material3.Text as MaterialText
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Modifier
import androidx.compose.ui.Alignment
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.changedToUp
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.testTag
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.compose.ui.text.style.TextAlign
import com.ofairyo.gridtimer.i18n.localizedUiText
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import com.ofairyo.gridtimer.data.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.collect
import kotlinx.coroutines.launch
import kotlin.math.abs
import kotlin.math.roundToInt

internal data class KnowledgeHierarchyRequest(val action: String, val id: String? = null, val parentId: String? = null)


internal data class KnowledgeArchivePalette(
    val paper: Color, val desk: Color, val edge: Color, val ink: Color, val muted: Color,
    val cover: Color, val binding: Color, val foil: Color, val action: Color, val actionInk: Color,
    val ribbon: Color
)

private val dayArchive = KnowledgeArchivePalette(
    paper = Color(0xFFFFFEF9), desk = Color(0xFFF2F0E9), edge = Color(0xFFD9D5C8),
    ink = Color(0xFF242C2A), muted = Color(0xFF5F6864),
    cover = Color(0xFF285951), binding = Color(0xFF153E39), foil = Color(0xFFFFF3D6),
    action = Color(0xFF20574D), actionInk = Color(0xFFFFFBF2), ribbon = Color(0xFFB04731)
)
private val nightArchive = KnowledgeArchivePalette(
    paper = Color(0xFF262D2C), desk = Color(0xFF181D1C), edge = Color(0xFF404A47),
    ink = Color(0xFFF3F1E8), muted = Color(0xFFB3BDB7),
    cover = Color(0xFF234A45), binding = Color(0xFF132F2B), foil = Color(0xFFFFF2D2),
    action = Color(0xFFA9D6C6), actionInk = Color(0xFF143E35), ribbon = Color(0xFFFF9975)
)

private val oledArchive = nightArchive.copy(
    desk = Color.Black, paper = Color(0xFF101413), edge = Color(0xFF343C39),
    cover = Color(0xFF163C36), binding = Color(0xFF081C18)
)

@Composable
internal fun knowledgeArchivePalette(): KnowledgeArchivePalette = when {
    LocalOledTheme.current -> oledArchive
    MaterialTheme.colorScheme.background.luminance() < 0.5f -> nightArchive
    else -> dayArchive
}

// One bevel and a recessed hinge on the cover. The page stack stays still
// while the directory's independently retained identity moves over it.
internal fun Modifier.notebookCover(archive: KnowledgeArchivePalette, joined: Boolean) = drawWithCache {
    val r = 13.dp.toPx().coerceAtMost(size.minDimension / 2)
    val bottom = if (joined) 0f else r
    val outline = Path().apply {
        addRoundRect(androidx.compose.ui.geometry.RoundRect(
            0f, 0f, size.width, size.height, CornerRadius(r), CornerRadius(r),
            CornerRadius(bottom), CornerRadius(bottom)))
    }
    val spine = 11.dp.toPx()
    val bevel = 1.dp.toPx()
    val grain = androidx.compose.ui.graphics.Brush.verticalGradient(
        listOf(archive.cover, archive.binding), endY = size.height * 1.25f)
    onDrawWithContent {
        clipPath(outline) {
            drawRect(grain)
            drawRect(Color.White.copy(alpha = 0.10f), size = Size(size.width, bevel))
            drawRect(Color.Black.copy(alpha = 0.22f), Offset(spine, 0f), Size(1.5f * bevel, size.height))
            drawRect(Color.White.copy(alpha = 0.15f), Offset(spine + 1.5f * bevel, 0f), Size(bevel, size.height))
            drawRect(Color.Black.copy(alpha = 0.17f), Offset(0f, size.height - bevel), Size(size.width, bevel))
            this@onDrawWithContent.drawContent()
        }
    }
}

internal enum class ArchiveMark { FOLDER, EMPTY_FOLDER, PAGE, STACK, CANVAS, LINKS, CHAT, TEMPLATES }

// Shared by Compose and the title SurfaceView. Paths and paints are local to
// the visible glyph, contain no document data and use a 32-unit optical grid.
private class ArchiveDrawing(private val mark: ArchiveMark, private val dark: Boolean) {
    private val paint = android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG)
    private val face = android.graphics.Path()
    private val fold = android.graphics.Path()
    init {
        when (mark) {
            ArchiveMark.FOLDER, ArchiveMark.EMPTY_FOLDER -> face.apply {
                moveTo(2f, 22f); lineTo(2f, 7f); quadTo(2f, 4.5f, 4.5f, 4.5f)
                lineTo(11f, 4.5f); quadTo(12f, 4.5f, 13f, 5.5f)
                lineTo(15.5f, 8f); lineTo(27.5f, 8f); quadTo(30f, 8f, 30f, 10.5f)
                lineTo(30f, 22f); close()
            }
            ArchiveMark.PAGE, ArchiveMark.STACK -> {
                face.moveTo(8f, 2.5f); face.lineTo(20f, 2.5f); face.lineTo(26f, 8.5f)
                face.lineTo(26f, 27f); face.quadTo(26f, 29f, 24f, 29f)
                face.lineTo(8f, 29f); face.quadTo(6f, 29f, 6f, 27f)
                face.lineTo(6f, 4.5f); face.quadTo(6f, 2.5f, 8f, 2.5f); face.close()
                fold.moveTo(20f, 2.5f); fold.lineTo(20f, 7f)
                fold.quadTo(20f, 9f, 22f, 9f); fold.lineTo(26f, 9f); fold.close()
            }
            ArchiveMark.CHAT -> face.apply {
                moveTo(8f, 23f); lineTo(7f, 29f); lineTo(16f, 23f); close()
            }
            else -> Unit
        }
    }

    fun draw(c: android.graphics.Canvas, side: Float, top: Float) {
        c.save()
        try {
            c.translate(0f, top)
            c.scale(side / 32f, side / 32f)
            paint.style = android.graphics.Paint.Style.FILL
            val cream = 0xFFFFFCED.toInt()
            val green = if (dark) 0xFF76B6A3.toInt() else 0xFF347569.toInt()
            val blue = if (dark) 0xFF98B8D4.toInt() else 0xFF416887.toInt()
            val gold = if (dark) 0xFFF0AF59.toInt() else 0xFFDF8D2F.toInt()
            fun rect(color: Int, x: Float, y: Float, w: Float, h: Float, radius: Float) {
                paint.color = color
                c.drawRoundRect(x, y, x+w, y+h, radius, radius, paint)
            }
            when (mark) {
                ArchiveMark.FOLDER, ArchiveMark.EMPTY_FOLDER -> {
                    paint.color = if (dark) 0xFFB57932.toInt() else 0xFFB36A24.toInt()
                    c.drawPath(face, paint)
                    if (mark == ArchiveMark.FOLDER) {
                        rect(cream, 4f, 9.5f, 24f, 10f, 1.4f)
                        rect(0xFFDED3BA.toInt(), 4f, 12f, 24f, 5f, 1f)
                    }
                    rect(0xFFA55F20.toInt(), 1.5f, 14.5f, 29f, 13.5f, 2.5f)
                    rect(0xFFFFDA83.toInt(), 1.5f, 13f, 29f, 13.5f, 2.5f)
                    rect(if (dark) gold else 0xFFF4B854.toInt(), 1.5f, 14f, 29f, 12.5f, 2.5f)
                    rect(cream, 5f, 17.5f, 10f, 3f, 0.75f)
                }
                ArchiveMark.PAGE, ArchiveMark.STACK -> {
                    if (mark == ArchiveMark.STACK) rect(green, 3f, 6f, 20f, 25f, 2f)
                    paint.color = if (dark) 0xFFDFE3DD.toInt() else 0xFFFFFFFF.toInt()
                    c.drawPath(face, paint)
                    paint.style = android.graphics.Paint.Style.STROKE
                    paint.strokeWidth = 1.1f
                    paint.color = if (dark) 0xFFBECBC6.toInt() else 0xFFA9B5B1.toInt()
                    c.drawPath(face, paint)
                    paint.style = android.graphics.Paint.Style.FILL
                    c.drawPath(fold, paint)
                    rect(0xFF356C61.toInt(), 9.5f, 11f, 9f, 2f, 0.75f)
                    rect(0xFF889995.toInt(), 9.5f, 16f, 13f, 1.4f, 0.6f)
                    rect(0xFF889995.toInt(), 9.5f, 20f, 10f, 1.4f, 0.6f)
                }
                ArchiveMark.CANVAS -> {
                    paint.color = blue; paint.strokeWidth = 1.8f
                    c.drawLine(8f, 9f, 23f, 14f, paint); c.drawLine(23f, 14f, 11f, 24f, paint)
                    rect(blue, 2f, 3f, 12f, 10f, 2.5f)
                    rect(gold, 18f, 9f, 12f, 10f, 2.5f)
                    rect(green, 5f, 19f, 12f, 10f, 2.5f)
                    rect(cream, 4.5f, 6f, 7f, 1.5f, 0.5f)
                }
                ArchiveMark.LINKS -> {
                    c.rotate(-42f, 16f, 16f)
                    paint.style = android.graphics.Paint.Style.STROKE; paint.strokeWidth = 3.2f
                    rect(blue, 0.5f, 10.5f, 17f, 11f, 5.5f)
                    rect(gold, 14.5f, 10.5f, 17f, 11f, 5.5f)
                    paint.style = android.graphics.Paint.Style.FILL
                    rect(blue, 15.9f, 14f, 3.2f, 4f, 0.5f)
                }
                ArchiveMark.CHAT -> {
                    paint.color = green; c.drawPath(face, paint)
                    rect(green, 2f, 4f, 28f, 20f, 7f)
                    val dot = if (dark) 0xFF143E35.toInt() else cream
                    for (i in 0..2) rect(dot, 8.5f + 6f*i, 12.5f, 3f, 3f, 1.5f)
                }
                ArchiveMark.TEMPLATES -> {
                    rect(blue, 8f, 3f, 20f, 23f, 2.5f)
                    rect(if (dark) 0xFFFFBE9B.toInt() else 0xFFBC6245.toInt(), 4f, 7f, 20f, 22f, 2.5f)
                    val print = if (dark) 0xFF733822.toInt() else cream
                    rect(print, 7.5f, 11f, 13f, 4f, 1f)
                    rect(print, 7.5f, 17f, 5f, 8f, 1f)
                    rect(print, 14.5f, 17f, 6f, 8f, 1f)
                }
            }
        } finally { c.restore() }
    }
}

@Composable
internal fun KnowledgeObjectGlyph(mark: ArchiveMark, modifier: Modifier = Modifier) {
    val dark = knowledgeArchivePalette() === nightArchive
    val drawing = remember(mark, dark) { ArchiveDrawing(mark, dark) }
    Canvas(modifier.size(32.dp)) {
        drawIntoCanvas { drawing.draw(it.nativeCanvas, size.minDimension, (size.height - size.minDimension) / 2f) }
    }
}

private fun childMark(folder: Boolean, hasChildren: Boolean) = when {
    folder -> if (hasChildren) ArchiveMark.FOLDER else ArchiveMark.EMPTY_FOLDER
    hasChildren -> ArchiveMark.STACK
    else -> ArchiveMark.PAGE
}

// The title direction and the breadcrumb strip consume one route snapshot.
// ancestors() already guards against dangling parents and cycles.
private class DirectoryRoute(index: KnowledgeHierarchy, val id: String?) {
    val parents = id?.let { index.ancestors(it).asReversed() }.orEmpty()
    val depth = parents.size + if (id != null && id in index.nodes) 1 else 0
}

@Composable
private fun KnowledgeBreadcrumbs(route: DirectoryRoute, onBrowse: (String?) -> Unit) {
    val workspace = LocalNoteMediaWorkspaceKey.current
    val spacing = Arrangement.spacedBy(4.dp)
    val parents = route.parents
    @Composable fun crumb(node: KnowledgeHierarchyNode?) {
        TextButton(onClick = { onBrowse(node?.id) }) {
            if (node == null) Text("全部资料")
            else Text("› " + node.title.ifBlank { "无标题" })
        }
    }
    // Keep short paths in one layout. A deeply nested import must not
    // compose thousands of off-screen buttons on the navigation frame.
    if (parents.size <= 3) {
        val scroll = key(workspace, route.id) { rememberScrollState() }
        Row(Modifier.fillMaxWidth().horizontalScroll(scroll), horizontalArrangement = spacing) {
            crumb(null)
            parents.forEach { crumb(it) }
        }
    } else {
        val scroll = key(workspace, route.id) { rememberLazyListState() }
        LazyRow(Modifier.fillMaxWidth(), state = scroll, horizontalArrangement = spacing) {
            item(key = 0L) { crumb(null) }
            items(parents, key = { it.id }) { crumb(it) }
        }
    }
}

// Each LazyColumn item paints just its section of the same sheet. The clip
// follows the current order, including when a row crosses either end.
private fun Modifier.archiveRowChrome(archive: KnowledgeArchivePalette, first: Boolean, last: Boolean,
    ruleStart: Int = 58): Modifier = drawWithCache {
    val radius = 12.dp.toPx().coerceAtMost(size.minDimension / 2f)
    val top = CornerRadius(if (first) radius else 0f)
    val bottom = CornerRadius(if (last) radius else 0f)
    val outline = Path().apply {
        addRoundRect(androidx.compose.ui.geometry.RoundRect(0f, 0f, size.width, size.height, top, top, bottom, bottom))
    }
    val width = 0.75.dp.toPx().coerceAtLeast(1f)
    val inset = ruleStart.dp.toPx().coerceAtMost(size.width)
    onDrawWithContent {
        drawPath(outline, archive.paper)
        if (!last) {
            val lineY = size.height - width / 2f
            drawLine(archive.edge, Offset(inset, lineY), Offset(size.width, lineY), width)
        }
        clipPath(outline) { this@onDrawWithContent.drawContent() }
    }
}

@Composable
private fun hierarchyItemCount(count: Int): String =
    if (count == 1) localizedUiText("1 个子项") else count.toString() + " " + localizedUiText("个子项")

@Composable
internal fun ArchiveDisclosure(label: String, expanded: Boolean, ink: Color) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text(label, color = ink, maxLines = 1)
        Spacer(Modifier.width(4.dp))
        Spacer(Modifier.size(9.dp).drawWithCache {
            val base = if (expanded) size.height * 0.75f else size.height * 0.25f
            val triangle = Path().apply {
                moveTo(0f, base)
                lineTo(size.width, base)
                lineTo(size.width * 0.5f, size.height - base)
                close()
            }
            onDrawBehind { drawPath(triangle, ink) }
        })
    }
}

@Composable
private fun ArchiveGrip(available: Boolean) {
    val ink = knowledgeArchivePalette().muted.copy(alpha = if (available) 0.82f else 0.36f)
    Canvas(Modifier.size(20.dp)) {
        val shift = size.width * 0.14f
        for (column in 0..1) for (y in -1..1) {
            drawCircle(ink, size.width * 0.073f, center + Offset(if (column == 0) -shift else shift, y * 2f * shift))
        }
    }
}

@Composable
private fun KnowledgeHierarchyRow(node: KnowledgeHierarchyNode, index: KnowledgeHierarchy,
    modifier: Modifier = Modifier, enabled: Boolean = true, first: Boolean = true, last: Boolean = true,
    trailing: (@Composable () -> Unit)? = null, onOpen: () -> Unit) {
    val archive = knowledgeArchivePalette()
    val issue = index.issues[node.id]
    val count = index.children(node.id).size
    val type = localizedUiText(if (node.isFolder) "文件夹" else "页面")
    val supporting = when {
        issue == KnowledgeHierarchyIssue.IDENTITY_CONFLICT -> "记录编号冲突，已保护原页面和旧文件夹，暂停修改"
        node.note?.encryption != null -> localizedUiText("点按后输入密码解锁")
        issue != null -> "上级不可用，已放在目录中"
        !node.writable -> localizedUiText("只读") + if (count > 0) " · " + hierarchyItemCount(count) else ""
        count > 0 -> hierarchyItemCount(count)
        node.isFolder -> localizedUiText("空文件夹")
        else -> null
    }
    Row(modifier.fillMaxWidth()
        .archiveRowChrome(archive, first, last)
        .heightIn(min = 64.dp)
        .clickable(enabled = enabled && issue != KnowledgeHierarchyIssue.IDENTITY_CONFLICT, onClick = onOpen)
        .padding(start = 12.dp, end = 2.dp, top = 4.dp, bottom = 4.dp),
        verticalAlignment = Alignment.CenterVertically) {
        KnowledgeObjectGlyph(childMark(node.isFolder, count > 0),
            Modifier.size(34.dp).semantics { contentDescription = type })
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            MaterialText(if (node.note?.encryption != null) localizedUiText("已加密笔记") else node.title.ifBlank { localizedUiText("无标题") }, maxLines = 2,
                overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis,
                fontWeight = if (node.isFolder) FontWeight.SemiBold else FontWeight.Medium,
                style = MaterialTheme.typography.bodyLarge, color = archive.ink)
            if (supporting != null) Text(supporting, style = MaterialTheme.typography.bodySmall,
                color = if (issue != null) MaterialTheme.colorScheme.error else archive.muted)
        }
        if (trailing != null) trailing()
    }
}

// The inline list belongs to the document's own scroll surface. Keep entries
// compact and avoid an independently scrolling list inside the document editor.
@Composable
private fun KnowledgeHierarchyInlineRow(
    node: KnowledgeHierarchyNode,
    index: KnowledgeHierarchy,
    enabled: Boolean,
    onOpen: () -> Unit
) {
    val issue = index.issues[node.id]
    val archive = knowledgeArchivePalette()
    // The parent document already animates as one navigation surface.
    // A per-row spring retains another animated RenderNode for every child
    // and may continue drawing after navigation. Use the native bounded
    // ripple, as ordinary directory rows do, without a second scale layer.
    val descendantCount = index.children(node.id).size
    val supporting = when {
        issue == KnowledgeHierarchyIssue.IDENTITY_CONFLICT -> "记录编号冲突，暂不能打开"
        node.note?.encryption != null -> localizedUiText("点按后输入密码解锁")
        issue != null -> "上级不可用，已放在目录中"
        !node.writable -> localizedUiText("只读") +
            if (descendantCount > 0) " · " + hierarchyItemCount(descendantCount) else ""
        descendantCount > 0 -> hierarchyItemCount(descendantCount)
        else -> null
    }
    Row(
        modifier = Modifier.fillMaxWidth()
            .archiveRowChrome(archive, first = false, last = false, ruleStart = 52)
            .heightIn(min = 52.dp)
            .clickable(
                enabled = enabled && issue != KnowledgeHierarchyIssue.IDENTITY_CONFLICT,
                onClick = onOpen)
            .padding(horizontal = 12.dp, vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        KnowledgeObjectGlyph(childMark(node.isFolder, descendantCount > 0), Modifier.size(28.dp))
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            MaterialText(if (node.note?.encryption != null) localizedUiText("已加密笔记") else node.title.ifBlank { localizedUiText("无标题") }, maxLines = 2,
                overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis,
                style = MaterialTheme.typography.bodyMedium, color = archive.ink)
            if (supporting != null) {
                Text(supporting, style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
        Spacer(Modifier.width(8.dp))
        KnowledgeLegalExclusionAction(LocalNoteMediaWorkspaceKey.current, node.id, node.title, index, compact = true)
    }
}

__WORD_PDF_DRAWING__

// Offline Word work scoped to the current directory.
private object KnowledgeWordPreviewBridge {
    private val available by lazy {
        runCatching { System.loadLibrary("gridtimer_native") }.isSuccess
    }
    @JvmStatic private external fun nativePreview(input: ByteArray, attachmentSha256: String?): String?
    @JvmStatic private external fun nativeCreateTextCopy(input: ByteArray): ByteArray?
    @JvmStatic private external fun nativeCreateTextPdf(input: ByteArray): ByteArray?
    @JvmStatic private external fun nativeRestorePdfCharacters(pdf: ByteArray, characters: ByteArray): ByteArray?
    @JvmStatic private external fun nativeCreateFormattedCopy(source: ByteArray, changes: ByteArray): ByteArray?
    fun preview(input: ByteArray, attachmentSha256: String?): String? =
        if (available) nativePreview(input, attachmentSha256) else null
    fun createTextCopy(input: ByteArray): ByteArray? =
        if (available) nativeCreateTextCopy(input) else null
    fun createTextPdf(input: ByteArray): ByteArray? =
        if (available) nativeCreateTextPdf(input) else null
    fun restorePdfCharacters(pdf: ByteArray, characters: java.util.BitSet): ByteArray =
        if (available && !characters.isEmpty()) nativeRestorePdfCharacters(pdf, characters.toByteArray()) ?: pdf else pdf
    fun createFormattedCopy(source: ByteArray, changes: ByteArray): ByteArray? =
        if (available) nativeCreateFormattedCopy(source, changes) else null
}

private const val KNOWLEDGE_WORD_MIME = "application/vnd.openxmlformats-officedocument.wordprocessingml.document"

internal fun NoteAttachment.isKnowledgeWordDocument(): Boolean =
    kind == NoteAttachmentKind.FILE && (mimeType.equals(KNOWLEDGE_WORD_MIME, ignoreCase = true) ||
        displayName.endsWith(".docx", ignoreCase = true))

private data class KnowledgeWordDocument(
    val uri: android.net.Uri?,
    val paragraphs: List<String>,
    val layoutHtml: String,
    val layoutLimits: Set<String>,
    val editable: Set<Int>,
    val packageBytes: ByteArray
)

@OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class)
private fun Modifier.wordDocumentTarget(id: String): Modifier = semantics {
    testTagsAsResourceId = true
    testTag = id
}

@Composable
private fun KnowledgeWordLayoutPreview(html: String, modifier: Modifier = Modifier) {
    androidx.compose.ui.viewinterop.AndroidView(
        modifier = modifier.wordDocumentTarget("word_layout_preview"),
        factory = { context -> android.webkit.WebView(context).apply {
            settings.javaScriptEnabled = false
            settings.allowFileAccess = false
            settings.allowContentAccess = false
            settings.blockNetworkLoads = true
            settings.domStorageEnabled = false
            settings.setSupportZoom(true)
            settings.builtInZoomControls = true
            settings.displayZoomControls = false
            webViewClient = object : android.webkit.WebViewClient() {
                override fun shouldOverrideUrlLoading(view: android.webkit.WebView?, request: android.webkit.WebResourceRequest?): Boolean = true
            }
        } },
        update = { view ->
            if (view.tag != html) {
                view.tag = html
                view.loadDataWithBaseURL(null, html, "text/html", "UTF-8", null)
            }
        },
        onRelease = { view -> view.stopLoading(); view.destroy() }
    )
}

private data class KnowledgeWordPdfPage(
    val index: Int,
    val count: Int,
    val image: androidx.compose.ui.graphics.ImageBitmap
)

private fun openGeneratedWordPdf(context: android.content.Context, bytes: ByteArray): android.graphics.pdf.PdfRenderer {
    val temporary = java.io.File.createTempFile("word-preview-", ".pdf", context.cacheDir)
    var linked = true
    try {
        val descriptor = android.os.ParcelFileDescriptor.open(temporary, android.os.ParcelFileDescriptor.MODE_READ_ONLY)
        try {
            // Open the existing inode without CREATE. The reader keeps its own offset at zero.
            val output = android.os.ParcelFileDescriptor.open(temporary, android.os.ParcelFileDescriptor.MODE_WRITE_ONLY)
            android.os.ParcelFileDescriptor.AutoCloseOutputStream(output).use { writer ->
                // No document bytes ever reach a named preview. Process death closes both descriptors.
                check(temporary.delete())
                linked = false
                writer.write(bytes)
            }
            return android.graphics.pdf.PdfRenderer(descriptor)
        } catch (failure: Throwable) {
            runCatching { descriptor.close() }
            throw failure
        }
    } finally {
        // After unlink the old path is no longer ours, even if another file appears there.
        if (linked) temporary.delete()
    }
}

@Composable
private fun KnowledgeWordPdfPreview(bytes: ByteArray, saving: Boolean, status: String,
    onClose: () -> Unit, onSave: () -> Unit, onShare: (() -> Unit)?) {
    val context = LocalContext.current
    var requestedPage by remember(bytes) { mutableIntStateOf(0) }
    var page by remember(bytes) { mutableStateOf<KnowledgeWordPdfPage?>(null) }
    var failed by remember(bytes) { mutableStateOf(false) }
    LaunchedEffect(bytes) {
        var renderer: android.graphics.pdf.PdfRenderer? = null
        try {
            kotlinx.coroutines.withContext(kotlinx.coroutines.Dispatchers.IO) {
                renderer = openGeneratedWordPdf(context, bytes)
            }
            val source = checkNotNull(renderer)
            val count = kotlinx.coroutines.withContext(kotlinx.coroutines.Dispatchers.IO) {
                source.pageCount.also { check(it in 1..512) }
            }
            snapshotFlow { requestedPage }.collect { index ->
                page = kotlinx.coroutines.withContext(kotlinx.coroutines.Dispatchers.IO) {
                    source.openPage(index).use { opened ->
                        val maxSide = maxOf(opened.width, opened.height)
                        check(opened.width > 0 && opened.height > 0)
                        val scale = 1200f / maxSide
                        val width = (opened.width * scale).roundToInt().coerceAtLeast(1)
                        val height = (opened.height * scale).roundToInt().coerceAtLeast(1)
                        val bitmap = android.graphics.Bitmap.createBitmap(width, height, android.graphics.Bitmap.Config.ARGB_8888)
                        bitmap.eraseColor(android.graphics.Color.WHITE)
                        opened.render(bitmap, null, null, android.graphics.pdf.PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)
                        KnowledgeWordPdfPage(index, count, bitmap.asImageBitmap())
                    }
                }
            }
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (_: Exception) {
            failed = true
        } finally {
            kotlinx.coroutines.withContext(kotlinx.coroutines.NonCancellable + kotlinx.coroutines.Dispatchers.IO) {
                renderer?.close()
            }
        }
    }
    val current = page?.takeIf { it.index == requestedPage && !failed }
    AlertDialog(onDismissRequest = { if (!saving) onClose() },
        title = { Text("正文 PDF") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Box(Modifier.fillMaxWidth().height(340.dp), contentAlignment = Alignment.Center) {
                    when {
                        failed -> Text("无法预览此 PDF。")
                        current == null -> CircularProgressIndicator()
                        else -> Image(current.image, contentDescription = "PDF ${current.index + 1} / ${current.count}",
                            modifier = Modifier.fillMaxSize().wordDocumentTarget("word_pdf_page_${current.index + 1}"))
                    }
                }
                if (current != null) Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically) {
                    TextButton(enabled = !saving && current.index > 0, onClick = { requestedPage-- }) { Text("上一页") }
                    Text("${current.index + 1} / ${current.count}")
                    TextButton(enabled = !saving && current.index + 1 < current.count,
                        modifier = Modifier.wordDocumentTarget("word_pdf_next"), onClick = { requestedPage++ }) { Text("下一页") }
                }
                if (status.isNotBlank()) Text(status, style = MaterialTheme.typography.bodySmall)
            }
        },
        confirmButton = {
            if (!failed) Row {
                if (onShare != null) TextButton(enabled = !saving,
                    modifier = Modifier.wordDocumentTarget("word_pdf_share"), onClick = onShare) { Text("分享 PDF") }
                TextButton(enabled = !saving && current != null,
                    modifier = Modifier.wordDocumentTarget("word_pdf_save"), onClick = onSave) { Text("保存 PDF") }
            }
        },
        dismissButton = {
            TextButton(enabled = !saving, modifier = Modifier.wordDocumentTarget("word_pdf_close"),
                onClick = onClose) { Text("返回") }
        })
}

@Composable
internal fun KnowledgeWordPreviewAction(enabled: Boolean, attachment: NoteAttachment? = null,
    onSaveToPage: (suspend (NoteAttachment, ByteArray) -> Boolean)? = null) {
    val context = LocalContext.current
    val workspaceKey = LocalNoteMediaWorkspaceKey.current
    val active = LocalDocumentTransitionActive.current
    val latestEnabled by rememberUpdatedState(enabled && active)
    val latestActive by rememberUpdatedState(active)
    val scope = rememberCoroutineScope()
    var loading by remember { mutableStateOf(false) }
    var document by remember { mutableStateOf<KnowledgeWordDocument?>(null) }
    var textMode by remember { mutableStateOf(false) }
    var draft by remember { mutableStateOf<String?>(null) }
    var paragraphDraft by remember { mutableStateOf<Pair<Int, String>?>(null) }
    var edits by remember { mutableStateOf<Map<Int, String>>(emptyMap()) }
    var pendingCopy by remember { mutableStateOf<Pair<String, ByteArray>?>(null) }
    var pdfPreview by remember { mutableStateOf<ByteArray?>(null) }
    var pdfShareUri by remember { mutableStateOf<android.net.Uri?>(null) }
    var exportStatus by remember { mutableStateOf("") }
    var error by remember { mutableStateOf(false) }
    var job by remember { mutableStateOf<Job?>(null) }
    fun closeDocument() {
        document = null
        textMode = false
        draft = null
        paragraphDraft = null
        edits = emptyMap()
        pendingCopy = null
        pdfPreview = null
        pdfShareUri = null
        exportStatus = ""
        error = false
    }
    LaunchedEffect(active) {
        if (!active) {
            job?.cancel()
            job = null
            loading = false
            closeDocument()
        }
    }
    // One verified provider write path for both formats. A stale callback for
    // the other picker must never consume or publish the pending bytes.
    fun completeExport(uri: android.net.Uri?, format: String) {
        val pending = pendingCopy ?: return
        if (pending.first != format) return
        val bytes = pending.second
        pendingCopy = null
        val sourceUri = document?.uri
        val sameDocument = uri != null && sourceUri != null && (uri == sourceUri ||
            (uri.authority == sourceUri.authority && runCatching {
                android.provider.DocumentsContract.getDocumentId(uri) ==
                    android.provider.DocumentsContract.getDocumentId(sourceUri)
            }.getOrDefault(false)))
        if (uri == null || !latestActive || sameDocument) {
            loading = false
            if (latestActive && sameDocument) exportStatus = "请选择新的文件名。"
        } else {
            job = scope.launch {
                try {
                    kotlinx.coroutines.withContext(kotlinx.coroutines.Dispatchers.IO) {
                        checkNotNull(context.contentResolver.openOutputStream(uri, "wt")).use { stream ->
                            stream.write(bytes)
                            stream.flush()
                        }
                        // Verify the actual provider bytes, not merely close success.
                        checkNotNull(context.contentResolver.openInputStream(uri)).use { stream ->
                            val buffer = ByteArray(64 * 1024)
                            var offset = 0
                            while (true) {
                                kotlinx.coroutines.currentCoroutineContext().ensureActive()
                                val count = stream.read(buffer)
                                if (count < 0) break
                                check(count > 0 && count <= bytes.size - offset)
                                for (i in 0 until count) check(buffer[i] == bytes[offset + i])
                                offset += count
                            }
                            check(offset == bytes.size)
                        }
                    }
                    if (latestActive) {
                        if (format == "pdf") pdfShareUri = uri
                        exportStatus = if (format == "pdf") "正文 PDF 已保存。" else "Word 副本已保存。"
                    }
                } catch (cancelled: CancellationException) {
                    throw cancelled
                } catch (_: Exception) {
                    if (latestActive) exportStatus = "副本保存失败，请检查目标文件。"
                } finally {
                    loading = false
                }
            }
        }
    }
    val saveCopy = androidx.activity.compose.rememberLauncherForActivityResult(
        androidx.activity.result.contract.ActivityResultContracts.CreateDocument(
            KNOWLEDGE_WORD_MIME)
    ) { uri -> completeExport(uri, "docx") }
    val savePdf = androidx.activity.compose.rememberLauncherForActivityResult(
        androidx.activity.result.contract.ActivityResultContracts.CreateDocument("application/pdf")
    ) { uri -> completeExport(uri, "pdf") }
    val pageSaveReceipt = localizedUiText("已保存到原知识页。")
    fun startExport(text: String, format: String, preserveFormatting: Boolean = false) {
        if (!latestEnabled || loading) return
        val source = document ?: return
        val changes = edits
        loading = true
        exportStatus = ""
        job = scope.launch {
            try {
                val copy = kotlinx.coroutines.withContext(kotlinx.coroutines.Dispatchers.IO) {
                    if (preserveFormatting) {
                        val formatted = if (changes.isEmpty()) source.packageBytes else {
                            val editsJson = kotlinx.serialization.json.JsonArray(changes.map { (index, value) ->
                                check(value.toByteArray(Charsets.UTF_8).toString(Charsets.UTF_8) == value)
                                kotlinx.serialization.json.JsonObject(mapOf(
                                    "index" to kotlinx.serialization.json.JsonPrimitive(index),
                                    "text" to kotlinx.serialization.json.JsonPrimitive(value)
                                ))
                            }).toString().toByteArray(Charsets.UTF_8)
                            checkNotNull(KnowledgeWordPreviewBridge.createFormattedCopy(source.packageBytes, editsJson))
                        }
                        if (format == "pdf") {
                            val html = if (changes.isEmpty()) source.layoutHtml else {
                                val preview = checkNotNull(KnowledgeWordPreviewBridge.preview(formatted,null))
                                val root = kotlinx.serialization.json.Json.parseToJsonElement(preview) as kotlinx.serialization.json.JsonObject
                                (root.getValue("layout_html") as kotlinx.serialization.json.JsonPrimitive).content
                            }
                            drawWordLayoutPdf(html)
                        } else formatted
                    } else {
                        check(text.length <= 512 * 1024)
                        val input = text.toByteArray(Charsets.UTF_8)
                        check(input.toString(Charsets.UTF_8) == text)
                        checkNotNull(if (format == "pdf") KnowledgeWordPreviewBridge.createTextPdf(input)
                            else KnowledgeWordPreviewBridge.createTextCopy(input))
                    }
                }
                if (latestActive) {
                    if (format == "page") {
                        val saved = attachment != null && onSaveToPage?.invoke(attachment, copy) == true
                        loading = false
                        if (saved) {
                            closeDocument()
                            android.widget.Toast.makeText(context, pageSaveReceipt, android.widget.Toast.LENGTH_SHORT).show()
                        } else exportStatus = "保存失败，请重新打开当前附件后再试。"
                    } else if (format == "pdf") {
                        pdfShareUri = null
                        pdfPreview = copy
                        loading = false
                    } else {
                        pendingCopy = format to copy
                        saveCopy.launch(if (preserveFormatting) "Word_编辑副本.docx" else "Word_文字副本.docx")
                    }
                } else loading = false
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (_: Exception) {
                pendingCopy = null
                loading = false
                if (latestActive) exportStatus = if (preserveFormatting && format == "pdf") "无法按当前分页生成 PDF，请检查超高表格行或图片。"
                    else if (preserveFormatting) "无法保留格式另存，请检查段落文字。"
                    else "无法生成副本，请检查正文格式和长度。"
            }
        }
    }
    fun openDocument(uri: android.net.Uri?) {
        if (!latestEnabled || loading) return
        closeDocument()
        loading = true
        job = scope.launch {
            try {
                val result = kotlinx.coroutines.withContext(kotlinx.coroutines.Dispatchers.IO) {
                    val stream = if (attachment != null) {
                        checkNotNull(NoteMediaStore.verifiedAttachmentFile(context, workspaceKey, attachment)).inputStream()
                    } else {
                        checkNotNull(context.contentResolver.openInputStream(checkNotNull(uri)))
                    }
                    val maximum = 32 * 1024 * 1024
                    val input = stream.use { source ->
                        val out = java.io.ByteArrayOutputStream()
                        val buffer = ByteArray(64 * 1024)
                        while (true) {
                            kotlinx.coroutines.currentCoroutineContext().ensureActive()
                            val count = source.read(buffer)
                            if (count < 0) break
                            check(count > 0 && count <= maximum - out.size())
                            out.write(buffer, 0, count)
                        }
                        out.toByteArray()
                    }
                    // The native parser authenticates the exact bytes against the attachment's digest.
                    val raw = checkNotNull(KnowledgeWordPreviewBridge.preview(input, attachment?.sha256))
                    val root = kotlinx.serialization.json.Json.parseToJsonElement(raw) as kotlinx.serialization.json.JsonObject
                    val items = root["paragraphs"] as kotlinx.serialization.json.JsonArray
                    val eligible = root["editable_paragraphs"] as kotlinx.serialization.json.JsonArray
                    val editable = eligible.map { (it as kotlinx.serialization.json.JsonPrimitive).content.toInt() }.toSet()
                    val layout = (root["layout_html"] as kotlinx.serialization.json.JsonPrimitive).content
                    check(layout.isNotBlank())
                    KnowledgeWordDocument(uri,
                        items.map { (it as kotlinx.serialization.json.JsonPrimitive).content },
                        layout, (root["layout_limits"] as kotlinx.serialization.json.JsonArray).map {
                            (it as kotlinx.serialization.json.JsonPrimitive).content
                        }.toSet(), editable, input)
                }
                if (latestEnabled) document = result
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (_: Exception) {
                if (latestEnabled) error = true
            } finally {
                loading = false
            }
        }
    }
    val launcher = androidx.activity.compose.rememberLauncherForActivityResult(
        androidx.activity.result.contract.ActivityResultContracts.OpenDocument()
    ) { uri -> if (attachment == null && uri != null) openDocument(uri) }
    TextButton(enabled = enabled && active && !loading, onClick = {
        if (attachment == null) launcher.launch(arrayOf(KNOWLEDGE_WORD_MIME))
        else openDocument(null)
    }, colors = ButtonDefaults.textButtonColors(contentColor = knowledgeArchivePalette().ink),
        modifier = Modifier.heightIn(min = 48.dp).wordDocumentTarget(if (attachment == null) "word_open" else "word_open_attachment")) {
        Text(if (loading) "处理中…" else "打开 Word")
    }
    val openedDocument = document
    val currentParagraph = paragraphDraft
    val pdf = pdfPreview
    if (active && pdf != null) {
        val shareUri = pdfShareUri
        val shareTitle = localizedUiText("分享 PDF")
        KnowledgeWordPdfPreview(pdf, saving = loading, status = exportStatus,
            onClose = { pdfPreview = null; pdfShareUri = null },
            onSave = {
                if (latestEnabled && !loading) {
                    loading = true
                    exportStatus = ""
                    pendingCopy = "pdf" to pdf
                    try {
                        savePdf.launch("Word_正文.pdf")
                    } catch (_: Exception) {
                        pendingCopy = null
                        loading = false
                        exportStatus = "副本保存失败，请检查目标文件。"
                    }
                }
            }, onShare = shareUri?.let { uri -> {
                if (latestEnabled) {
                    val send = android.content.Intent(android.content.Intent.ACTION_SEND).apply {
                        type = "application/pdf"
                        putExtra(android.content.Intent.EXTRA_STREAM, uri)
                        clipData = android.content.ClipData.newRawUri(shareTitle, uri)
                        addFlags(android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION)
                    }
                    runCatching { context.startActivity(android.content.Intent.createChooser(send, shareTitle)) }
                        .onFailure { exportStatus = "无法分享此 PDF。" }
                }
            } })
    } else if (active && openedDocument != null && !textMode) {
        androidx.compose.ui.window.Dialog(onDismissRequest = { if (!loading) closeDocument() },
            properties = androidx.compose.ui.window.DialogProperties(usePlatformDefaultWidth = false)) {
            Surface(Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.surface) {
                Column(Modifier.fillMaxSize().padding(12.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically) {
                        Text("Word 格式预览", style = MaterialTheme.typography.titleMedium)
                        TextButton(modifier = Modifier.wordDocumentTarget("word_close"), onClick = { closeDocument() }) { Text("关闭") }
                    }
                    Text("保留正文样式、表格与常见图片。复杂版式可能与 Word 不同。", style = MaterialTheme.typography.labelSmall)
                    WordPrintLimitNotice(openedDocument.layoutLimits)
                    KnowledgeWordLayoutPreview(openedDocument.layoutHtml, Modifier.fillMaxWidth().weight(1f))
                    TextButton(modifier = Modifier.wordDocumentTarget("word_edit_mode"), onClick = { textMode = true }) { Text("编辑正文与导出") }
                }
            }
        }
    } else if (active && (openedDocument != null || error)) {
        val contents = remember(openedDocument, edits) {
            openedDocument?.paragraphs.orEmpty().mapIndexed { index, text -> edits[index] ?: text }
        }
        val canAct = enabled && !loading
        AlertDialog(
            onDismissRequest = {
                if (!loading && draft == null && currentParagraph == null && edits.isEmpty()) closeDocument()
            },
            title = { Text(when {
                currentParagraph != null -> "修改段落"
                draft != null -> "编辑文字副本"
                else -> "Word 正文编辑"
            }) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    if (error) Text("无法打开此 Word。请检查文件格式和大小。")
                    else {
                        val text = draft
                        if (currentParagraph != null) {
                            OutlinedTextField(value = currentParagraph.second,
                                onValueChange = { paragraphDraft = currentParagraph.first to it; exportStatus = "" },
                                enabled = canAct, modifier = Modifier.fillMaxWidth().heightIn(min = 100.dp, max = 250.dp)
                                    .wordDocumentTarget("word_edit_text"),
                                label = { Text("段落文字") })
                        } else if (text != null) {
                            Text("文字副本仅包含正文。", style = MaterialTheme.typography.bodySmall)
                            OutlinedTextField(value = text, onValueChange = { draft = it; exportStatus = "" },
                                enabled = canAct, modifier = Modifier.fillMaxWidth().heightIn(min = 160.dp, max = 320.dp),
                                label = { Text("正文") })
                        } else {
                            if (contents.isEmpty()) Text("没有可显示的正文")
                            else LazyColumn(Modifier.fillMaxWidth().heightIn(max = 380.dp),
                                verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                items(contents.size) { i ->
                                    Column {
                                        MaterialText(contents[i].ifEmpty { " " }, style = MaterialTheme.typography.bodyMedium)
                                        if (openedDocument != null && i in openedDocument.editable) {
                                            val editLabel = localizedUiText("修改段落")
                                            TextButton(enabled = canAct, onClick = {
                                                paragraphDraft = i to contents[i]; exportStatus = ""
                                            }, modifier = Modifier.wordDocumentTarget("word_edit_paragraph_$i").semantics {
                                                contentDescription = "$editLabel ${i + 1}"
                                            }) { Text("修改文字") }
                                        }
                                    }
                                }
                            }
                        }
                        if (draft == null && openedDocument != null) WordPrintLimitNotice(openedDocument.layoutLimits)
                        if (exportStatus.isNotBlank()) Text(exportStatus, style = MaterialTheme.typography.bodySmall)
                    }
                }
            },
            confirmButton = {
                if (!error) Column(horizontalAlignment = Alignment.End) {
                    if (currentParagraph != null) {
                        val (index, text) = currentParagraph
                        TextButton(enabled = canAct && '\n' !in text && '\t' !in text,
                            modifier = Modifier.wordDocumentTarget("word_edit_done"), onClick = {
                            edits = if (text == openedDocument?.paragraphs?.get(index)) edits - index
                                else edits + (index to text)
                            paragraphDraft = null
                        }) { Text("完成修改") }
                    } else {
                        if (draft == null) {
                            if (edits.isNotEmpty() && onSaveToPage != null) {
                                TextButton(enabled = canAct,
                                    modifier = Modifier.wordDocumentTarget("word_save_to_page"), onClick = {
                                        startExport("", "page", preserveFormatting = true)
                                    }) { Text("保存到原知识页") }
                            }
                            TextButton(enabled = canAct,
                                modifier = Modifier.wordDocumentTarget("word_save_formatted"), onClick = {
                                startExport("", "docx", preserveFormatting = true)
                            }) { Text("保留格式另存") }
                            if (edits.isEmpty()) TextButton(enabled = canAct, onClick = { textMode = false }) { Text("返回格式预览") }
                            TextButton(enabled = canAct, onClick = { draft = contents.joinToString("\n") }) {
                                Text("编辑文字副本")
                            }
                        } else {
                            TextButton(enabled = canAct, onClick = {
                                draft?.let { startExport(it, "docx") }
                            }) { Text("另存为 Word") }
                        }
                        TextButton(enabled = canAct, modifier = Modifier.wordDocumentTarget("word_save_pdf"), onClick = {
                            startExport(draft.orEmpty(), "pdf", preserveFormatting = draft == null)
                        }) { if (draft == null) Text("版式转 PDF") else Text("正文转 PDF") }
                    }
                }
            },
            dismissButton = {
                TextButton(enabled = !loading, modifier = Modifier.wordDocumentTarget("word_close"), onClick = {
                    when {
                        currentParagraph != null -> paragraphDraft = null
                        draft != null -> draft = null
                        else -> closeDocument()
                    }
                }) { Text(when {
                    currentParagraph != null || draft != null -> "取消"
                    edits.isNotEmpty() -> "放弃本次编辑"
                    else -> "关闭"
                }) }
            }
        )
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun KnowledgeHierarchyActions(index: KnowledgeHierarchy, parentId: String?, busy: Boolean,
    onRequest: (KnowledgeHierarchyRequest) -> Unit, onOpenBody: (() -> Unit)? = null) {
    val node = parentId?.let(index.nodes::get)
    val workspace = LocalNoteMediaWorkspaceKey.current
    val archive = knowledgeArchivePalette()
    val canCreate = !busy && index.mayCreateInside(parentId)
    val canEdit = !busy && node?.writable == true
    val canConvert = canEdit && node?.note?.document?.knowledge?.get("database")?.let {
        it != kotlinx.serialization.json.JsonNull
    } != true
    val canOpenBody = !busy && node?.note != null && onOpenBody != null &&
        index.issues[node.id] != KnowledgeHierarchyIssue.IDENTITY_CONFLICT
    var managementOpen by remember(workspace, parentId) { mutableStateOf(false) }
    LaunchedEffect(busy, node?.writable, parentId) {
        if (busy || node?.writable != true) managementOpen = false
    }
    // Keep the display list independent from the title without allocating a
    // transparent intermediate surface for an already opaque button panel.
    Column(Modifier.fillMaxWidth().graphicsLayer {
        compositingStrategy = androidx.compose.ui.graphics.CompositingStrategy.Auto
    }, verticalArrangement = Arrangement.spacedBy(3.dp)) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically) {
            Button(enabled = canCreate,
                onClick = { onRequest(KnowledgeHierarchyRequest("create_page", parentId = parentId)) },
                modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                shape = RoundedCornerShape(11.dp),
                contentPadding = PaddingValues(horizontal = 10.dp, vertical = 8.dp),
                colors = ButtonDefaults.buttonColors(
                    containerColor = archive.action, contentColor = archive.actionInk)) {
                Text("新建子页面", textAlign = TextAlign.Center)
            }
            OutlinedButton(enabled = canCreate,
                onClick = { onRequest(KnowledgeHierarchyRequest("create_folder", parentId = parentId)) },
                modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                shape = RoundedCornerShape(11.dp),
                contentPadding = PaddingValues(horizontal = 10.dp, vertical = 8.dp),
                border = BorderStroke(1.dp, archive.edge),
                colors = ButtonDefaults.outlinedButtonColors(contentColor = archive.ink)) {
                Text("新建子文件夹", textAlign = TextAlign.Center)
            }
        }
        FlowRow(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(2.dp)) {
            key(workspace, parentId) { KnowledgeWordPreviewAction(enabled = !busy) }
            if (node != null) {
                Box {
                    val manage = localizedUiText("管理")
                    TextButton(enabled = canEdit || canOpenBody,
                        onClick = { managementOpen = true },
                        colors = ButtonDefaults.textButtonColors(contentColor = archive.ink),
                        modifier = Modifier.heightIn(min = 48.dp).semantics {
                            contentDescription = manage
                        }) { Text("$manage ▾", maxLines = 1, softWrap = false) }
                    DropdownMenu(expanded = managementOpen && !busy,
                        onDismissRequest = { managementOpen = false }) {
                        DropdownMenuItem(text = { Text("移动") }, enabled = canEdit,
                            onClick = {
                                managementOpen = false
                                onRequest(KnowledgeHierarchyRequest("move", node.id, node.parentId))
                            })
                        DropdownMenuItem(text = { Text("重命名") }, enabled = canEdit,
                            onClick = {
                                managementOpen = false
                                onRequest(KnowledgeHierarchyRequest("rename", node.id, node.parentId))
                            })
                        DropdownMenuItem(text = {
                            Text(if (node.isFolder) "转为页面" else "转为文件夹")
                        }, enabled = canConvert, onClick = {
                            managementOpen = false
                            onRequest(KnowledgeHierarchyRequest(
                                if (node.isFolder) "to_page" else "to_folder", node.id, node.parentId))
                        })
                        if (onOpenBody != null && node.note != null) {
                            DropdownMenuItem(text = { Text("查看与编辑正文") },
                                enabled = canOpenBody, onClick = {
                                    managementOpen = false
                                    onOpenBody()
                                })
                        }
                    }
                }
            }
            KnowledgeLegalExclusionAction(workspace, parentId,
                node?.title?.ifBlank { "无标题" } ?: "整个知识模块", index,
                compact = true,
                settingsLabel = when {
                    node == null -> "知识设置"
                    node.isFolder -> "文件夹设置"
                    else -> "页面设置"
                })
        }
    }
}

@Composable
internal fun KnowledgeHierarchyPanel(index: KnowledgeHierarchy, parentId: String, busy: Boolean,
    onBrowse: (String?) -> Unit, onOpen: (KnowledgeHierarchyNode) -> Unit, onRequest: (KnowledgeHierarchyRequest) -> Unit) {
    val workspace = LocalNoteMediaWorkspaceKey.current
    val active = LocalDocumentTransitionActive.current
    val canInteract = active && !busy
    val children = index.children(parentId)
    val node = index.nodes[parentId]
    val childCountLabel = localizedUiText("子项") + " " + children.size
    val createChildrenLabel = localizedUiText("新建子页面或子文件夹")
    val moreActionsLabel = localizedUiText("更多页面操作")
    val canCreate = index.mayCreateInside(parentId)
    val canEdit = node?.writable == true
    val canConvert = canEdit && node?.note?.document?.knowledge?.get("database")?.let { it != kotlinx.serialization.json.JsonNull } != true
    var menu by remember(workspace, parentId) { mutableStateOf<String?>(null) }
    var expanded by rememberSaveable(workspace, parentId) { mutableStateOf(true) }
    val expansionLabel = localizedUiText(if (expanded && children.isNotEmpty()) "已展开" else "已收起")
    val chevronRotation by animateFloatAsState(
        targetValue = if (expanded) 180f else 0f,
        animationSpec = spring(dampingRatio = Spring.DampingRatioNoBouncy, stiffness = Spring.StiffnessMedium),
        label = "knowledge-children-chevron"
    )
    val callbacksAlive = remember(workspace, parentId) { java.util.concurrent.atomic.AtomicBoolean(true) }
    DisposableEffect(callbacksAlive) { onDispose { callbacksAlive.set(false) } }
    val latestIndex by rememberUpdatedState(index)
    val latestCanInteract by rememberUpdatedState(canInteract)
    val latestParentId by rememberUpdatedState(parentId)
    val latestWorkspace by rememberUpdatedState(workspace)
    LaunchedEffect(canInteract, canCreate, canEdit, canConvert, node?.isFolder) { menu = null }
    fun mayInteract(): Boolean = callbacksAlive.get() && latestCanInteract &&
        latestParentId == parentId && latestWorkspace == workspace
    fun requestAction(action: String) {
        menu = null
        if (!mayInteract()) return
        val currentIndex = latestIndex
        val currentNode = currentIndex.nodes[parentId] ?: return
        val creating = action == "create_page" || action == "create_folder"
        val allowed = when (action) {
            "create_page", "create_folder" -> currentIndex.mayCreateInside(parentId)
            "move", "rename" -> currentNode.writable
            "to_page", "to_folder" -> currentNode.writable &&
                (action == "to_page") == currentNode.isFolder &&
                currentNode.note?.document?.knowledge?.get("database")?.let { it != kotlinx.serialization.json.JsonNull } != true
            else -> false
        }
        if (allowed) onRequest(KnowledgeHierarchyRequest(action,
            id = if (creating) null else currentNode.id,
            parentId = if (creating) parentId else currentNode.parentId))
    }
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
            verticalAlignment = Alignment.CenterVertically) {
            TextButton(enabled = canInteract, onClick = { if (mayInteract()) onBrowse(null) },
                modifier = Modifier.heightIn(min = 48.dp), contentPadding = PaddingValues(horizontal = 4.dp)) {
                Text("知识目录", maxLines = 1, softWrap = false, style = MaterialTheme.typography.labelMedium)
            }
            index.breadcrumbs(parentId).forEach { crumb ->
                Text("›", color = MaterialTheme.colorScheme.onSurfaceVariant)
                TextButton(enabled = canInteract, onClick = { if (mayInteract()) onBrowse(crumb.id) },
                    modifier = Modifier.heightIn(min = 48.dp), contentPadding = PaddingValues(horizontal = 4.dp)) {
                    Text(crumb.title.ifBlank { "无标题" }, maxLines = 1, softWrap = false,
                        style = MaterialTheme.typography.labelMedium)
                }
            }
        }
        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            TextButton(enabled = canInteract, onClick = {
                if (mayInteract()) {
                    if (children.isEmpty()) onBrowse(parentId) else expanded = !expanded
                }
            }, modifier = Modifier.heightIn(min = 48.dp).semantics {
                contentDescription = childCountLabel
                stateDescription = expansionLabel
            }) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(childCountLabel, maxLines = 1, softWrap = false)
                    if (children.isNotEmpty()) Text("▾", modifier = Modifier.graphicsLayer { rotationZ = chevronRotation })
                }
            }
            Box {
                TextButton(enabled = canInteract && canCreate, onClick = {
                    if (mayInteract() && latestIndex.mayCreateInside(parentId)) menu = "create"
                }, modifier = Modifier.heightIn(min = 48.dp).semantics { contentDescription = createChildrenLabel }) {
                    Text(localizedUiText("新建") + " ▾", maxLines = 1, softWrap = false)
                }
                DropdownMenu(expanded = menu == "create" && canInteract && canCreate,
                    onDismissRequest = { menu = null }) {
                    DropdownMenuItem(text = { Text("子页面") }, enabled = canInteract && canCreate,
                        onClick = { requestAction("create_page") })
                    DropdownMenuItem(text = { Text("子文件夹") }, enabled = canInteract && canCreate,
                        onClick = { requestAction("create_folder") })
                }
            }
            Box {
                TextButton(enabled = canInteract && canEdit, onClick = {
                    if (mayInteract() && latestIndex.nodes[parentId]?.writable == true) menu = "more"
                }, modifier = Modifier.heightIn(min = 48.dp).semantics { contentDescription = moreActionsLabel }) {
                    Text(localizedUiText("更多") + " ▾", maxLines = 1, softWrap = false)
                }
                DropdownMenu(expanded = menu == "more" && canInteract && canEdit,
                    onDismissRequest = { menu = null }) {
                    DropdownMenuItem(text = { Text("移动") }, enabled = canInteract && canEdit,
                        onClick = { requestAction("move") })
                    DropdownMenuItem(text = { Text("重命名") }, enabled = canInteract && canEdit,
                        onClick = { requestAction("rename") })
                    DropdownMenuItem(text = { Text(if (node?.isFolder == true) "转为页面" else "转为文件夹") },
                        enabled = canInteract && canConvert,
                        onClick = { requestAction(if (node?.isFolder == true) "to_page" else "to_folder") })
                }
            }
        }
        KnowledgeLegalExclusionAction(workspace, parentId, node?.title.orEmpty(), index,
            compact = true, settingsLabel = if (node?.isFolder != false) "文件夹设置" else "页面设置")
        val childRows: @Composable () -> Unit = {
            children.forEach { child ->
                key(child.id) {
                    KnowledgeHierarchyInlineRow(child, index, enabled = canInteract && expanded) {
                        if (mayInteract() && expanded) onOpen(child)
                    }
                }
            }
        }
        // Full-height layout animation is bounded for large folders to avoid jank.
        if (children.size > 24) {
            if (expanded) childRows()
        } else {
            AnimatedVisibility(
                visible = expanded && children.isNotEmpty(),
                enter = expandVertically(animationSpec = spring(dampingRatio = Spring.DampingRatioNoBouncy, stiffness = Spring.StiffnessMedium)),
                exit = shrinkVertically(animationSpec = spring(dampingRatio = Spring.DampingRatioNoBouncy, stiffness = Spring.StiffnessMedium))
            ) {
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) { childRows() }
            }
        }
    }
}

private data class KnowledgeDirectoryDragVisual(
    val session: KnowledgeDirectoryDragSession,
    val node: KnowledgeHierarchyNode,
    val pointerY: androidx.compose.runtime.MutableFloatState,
    val pointerOffsetY: Float,
    val heightPx: Int
)

// Keep the original critically damped spring on the bounded platform view.
// ViewPropertyAnimator still invalidates view properties on each sample.
// Keep the title pixels in the separate surface; the translating host view
// needs no window-side background or per-frame Compose state.
private class KnowledgeDirectoryMotion(
    private val routeKey: String,
    private val initialOffset: Float
) {
    private var boundView: android.view.View? = null
    private var boundActive = false
    private var generation = 0L
    private var pendingStart: android.view.View.OnLayoutChangeListener? = null

    private fun cancelPendingStart() {
        val listener = pendingStart ?: return
        pendingStart = null
        boundView?.removeOnLayoutChangeListener(listener)
    }

    companion object {
        private const val SETTLE_MILLIS = 240L
        private const val SPRING_SAMPLES = 32
        private val criticallyDampedSpring: android.animation.TimeInterpolator by lazy {
            check(androidx.dynamicanimation.animation.SpringForce.DAMPING_RATIO_NO_BOUNCY == 1f)
            val omega = kotlin.math.sqrt(
                androidx.dynamicanimation.animation.SpringForce.STIFFNESS_MEDIUM.toDouble()
            )
            val durationSeconds = SETTLE_MILLIS / 1000.0
            val path = android.graphics.Path().apply {
                moveTo(0f, 0f)
                for (sample in 1 until SPRING_SAMPLES) {
                    val fraction = sample.toFloat() / SPRING_SAMPLES
                    val time = durationSeconds * fraction
                    val remaining = (1.0 + omega * time) * kotlin.math.exp(-omega * time)
                    lineTo(fraction, (1.0 - remaining).toFloat().coerceIn(0f, 1f))
                }
                lineTo(1f, 1f)
            }
            android.view.animation.PathInterpolator(path)
        }
    }

    fun isBoundTo(view: android.view.View, active: Boolean): Boolean =
        boundView === view && boundActive == active

    fun bind(view: android.view.View, active: Boolean) {
        if (isBoundTo(view, active)) return
        cancelPendingStart()
        val ticket = ++generation
        view.animate().cancel()
        boundView = view
        boundActive = active
        if (!active || initialOffset == 0f) {
            view.translationX = 0f
            return
        }
        val start = {
            if (boundView === view && boundActive && generation == ticket) {
                view.translationX = kotlin.math.round(view.width * initialOffset)
                view.animate()
                    .translationX(0f)
                    .setDuration(SETTLE_MILLIS)
                    .setInterpolator(criticallyDampedSpring)
                    .withEndAction {
                        if (boundView === view && generation == ticket) view.translationX = 0f
                    }
                    .start()
            }
        }
        if (view.isLaidOut && view.width > 0) start()
        else {
            val listener = object : android.view.View.OnLayoutChangeListener {
                override fun onLayoutChange(
                    changed: android.view.View, left: Int, top: Int, right: Int, bottom: Int,
                    oldLeft: Int, oldTop: Int, oldRight: Int, oldBottom: Int
                ) {
                    // Android may already be iterating a copy of removed listeners.
                    if (pendingStart !== this || changed.width <= 0) return
                    cancelPendingStart()
                    start()
                }
            }
            pendingStart = listener
            view.addOnLayoutChangeListener(listener)
        }
    }

    fun release(view: android.view.View) {
        if (boundView === view) {
            generation += 1
            cancelPendingStart()
            view.animate().cancel()
            boundView = null
            boundActive = false
            view.translationX = 0f
        }
    }

    override fun toString(): String = routeKey
}

private data class KnowledgeIdentityModel(
    val routeKey: String?,
    val mark: ArchiveMark,
    val title: String,
    val itemCount: String,
    val titleColor: Int,
    val subtitleColor: Int,
    val dark: Boolean,
    val titleSizeSp: Float,
    val labelSizeSp: Float
)

private class KnowledgeIdentitySurface(context: android.content.Context) :
    android.view.SurfaceView(context), android.view.SurfaceHolder.Callback {
    private var model: KnowledgeIdentityModel? = null
    private var glyph: ArchiveDrawing? = null
    private var glyphMark: ArchiveMark? = null
    private var glyphDark = false
    private val titleTypeface = android.graphics.Typeface.create("sans-serif-medium", android.graphics.Typeface.NORMAL)
    private val subtitleTypeface = android.graphics.Typeface.create("sans-serif", android.graphics.Typeface.NORMAL)

    private data class TextSpec(
        val model: KnowledgeIdentityModel, val width: Int, val density: Float,
        val scaledDensity: Float, val locales: android.os.LocaleList
    )

    private class PreparedText(
        val spec: TextSpec, val title: android.text.StaticLayout, val subtitle: android.text.StaticLayout
    ) {
        val desiredHeight = kotlin.math.max((46f * spec.density).roundToInt(), title.height + subtitle.height)
    }

    private data class PostedFrame(
        val text: PreparedText, val viewHeight: Int, val surfaceWidth: Int,
        val surfaceHeight: Int, val format: Int
    )

    private var preparedText: PreparedText? = null
    // Retain the built-in root label/count, never a previous folder title or a post receipt.
    private class RootShaping(val config: android.content.res.Configuration, val text: PreparedText)
    private var rootShaping: RootShaping? = null
    private var postedFrame: PostedFrame? = null
    private var surfaceFormat = android.graphics.PixelFormat.UNKNOWN
    var onIdentityPosted: (() -> Unit)? = null

    init {
        setZOrderOnTop(true)
        holder.setFormat(android.graphics.PixelFormat.TRANSLUCENT)
        holder.addCallback(this)
        // A transparent ColorDrawable still disables the host's skip-draw
        // path. The separate top surface is cleared on every actual post.
        background = null
    }

    fun update(next: KnowledgeIdentityModel) {
        if (model == next) return
        val previousText = preparedText
        model = next
        if (width <= 0 || previousText == null ||
            prepareText(next, width).desiredHeight != previousText.desiredHeight) requestLayout()
        // Submit the exact incoming title before the new route can draw or start
        // its spring. A failed post may not leave old folder pixels or semantics.
        if (!renderSurface() && postedFrame != null) {
            clearPostedFrame()
            // The default visibility lifecycle retires the old buffer before
            // trying a fresh one. No deferred callback can revive an old route.
            visibility = INVISIBLE
            visibility = VISIBLE
        }
    }

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val width = android.view.View.MeasureSpec.getSize(widthMeasureSpec).coerceAtLeast(1)
        val desired = model?.let { prepareText(it, width).desiredHeight }
            ?: (46f * resources.displayMetrics.density).roundToInt()
        setMeasuredDimension(width, resolveSize(desired, heightMeasureSpec))
    }

    override fun onConfigurationChanged(config: android.content.res.Configuration) {
        super.onConfigurationChanged(config)
        preparedText = null
        rootShaping = null
        requestLayout()
        renderSurface()
    }

    fun releaseIdentity() {
        model = null
        preparedText = null
        rootShaping = null
        clearPostedFrame()
        // Releasing (rather than resetting) this AndroidView on a workspace
        // switch also retires its pixels before a new workspace can be shown.
        visibility = INVISIBLE
        holder.removeCallback(this)
    }

    private fun prepareText(current: KnowledgeIdentityModel, width: Int): PreparedText {
        val metrics = resources.displayMetrics
        val spec = TextSpec(current, width, metrics.density, metrics.scaledDensity,
            android.os.LocaleList.getAdjustedDefault())
        preparedText?.let { if (it.spec == spec) return it }
        if (current.routeKey == null) rootShaping?.let { cached ->
            if (cached.text.spec == spec && cached.config == resources.configuration) {
                preparedText = cached.text
                return cached.text
            }
        }
        val textWidth = (width - 58f * spec.density).roundToInt().coerceAtLeast(1)
        // Share only matching individual layouts, never an old frame or model. A
        // private title cannot cross a route boundary even if two names match.
        val previous = preparedText?.takeIf {
            it.spec.width == spec.width && it.spec.density == spec.density &&
                it.spec.scaledDensity == spec.scaledDensity && it.spec.locales == spec.locales
        }
        val before = previous?.spec?.model
        val title = if (previous != null && before != null &&
            before.routeKey == current.routeKey && before.title == current.title &&
            before.titleColor == current.titleColor && before.titleSizeSp == current.titleSizeSp
        ) previous.title else {
            val titlePaint = android.text.TextPaint(android.graphics.Paint.ANTI_ALIAS_FLAG).apply {
                color = current.titleColor
                textSize = current.titleSizeSp * spec.scaledDensity
                typeface = titleTypeface
            }
            android.text.StaticLayout.Builder.obtain(
                current.title, 0, current.title.length, titlePaint, textWidth)
                .setIncludePad(false).setMaxLines(2)
                .setEllipsize(android.text.TextUtils.TruncateAt.END).build()
        }
        // The subtitle is only the localized item count. Its layout holds no
        // reference to the old route, private title, PreparedText, or surface.
        val subtitle = if (previous != null && before != null &&
            before.itemCount == current.itemCount && before.subtitleColor == current.subtitleColor &&
            before.labelSizeSp == current.labelSizeSp
        ) previous.subtitle else {
            val subtitlePaint = android.text.TextPaint(android.graphics.Paint.ANTI_ALIAS_FLAG).apply {
                color = current.subtitleColor
                textSize = current.labelSizeSp * spec.scaledDensity
                typeface = subtitleTypeface
            }
            android.text.StaticLayout.Builder.obtain(
                current.itemCount, 0, current.itemCount.length, subtitlePaint, textWidth)
                .setIncludePad(false).setMaxLines(1)
                .setEllipsize(android.text.TextUtils.TruncateAt.END).build()
        }
        return PreparedText(spec, title, subtitle).also {
            preparedText = it
            if (current.routeKey == null) {
                rootShaping = RootShaping(android.content.res.Configuration(resources.configuration), it)
            }
        }
    }

    fun hasPostedCurrentIdentity(): Boolean {
        val current = model ?: return false
        return holder.surface.isValid && postedFrame?.text?.spec?.model == current
    }

    private fun clearPostedFrame() {
        postedFrame = null
        contentDescription = null
    }

    // Android calls surfaceChanged after creation with the real buffer size.
    // Do not rasterize (or submit) an identical first frame in both callbacks.
    override fun surfaceCreated(holder: android.view.SurfaceHolder) = clearPostedFrame()
    override fun surfaceChanged(holder: android.view.SurfaceHolder, format: Int, width: Int, height: Int) {
        surfaceFormat = format
        renderSurface()
    }
    override fun surfaceDestroyed(holder: android.view.SurfaceHolder) = clearPostedFrame()

    private fun renderSurface(): Boolean {
        val current = model ?: return false
        if (!holder.surface.isValid || width <= 0 || height <= 0) return false
        val prepared = prepareText(current, width)
        val buffer = holder.surfaceFrame
        val frame = PostedFrame(prepared, height, buffer.width(), buffer.height(), surfaceFormat)
        if (postedFrame == frame) return true
        try {
            val canvas = holder.lockCanvas() ?: return false
            try {
                canvas.drawColor(android.graphics.Color.TRANSPARENT, android.graphics.PorterDuff.Mode.CLEAR)
                drawGlyph(canvas, current)
                val top = ((height - prepared.title.height - prepared.subtitle.height) / 2f).coerceAtLeast(0f)
                val labelX = 58f * prepared.spec.density
                canvas.save(); canvas.translate(labelX, top); prepared.title.draw(canvas); canvas.restore()
                canvas.save(); canvas.translate(labelX, top + prepared.title.height); prepared.subtitle.draw(canvas); canvas.restore()
            } finally {
                holder.unlockCanvasAndPost(canvas)
            }
        } catch (_: RuntimeException) {
            return false
        }
        postedFrame = frame
        contentDescription = current.title + ", " + current.itemCount
        onIdentityPosted?.invoke()
        return true
    }

    private fun drawGlyph(canvas: android.graphics.Canvas, current: KnowledgeIdentityModel) {
        if (glyphMark != current.mark || glyphDark != current.dark) {
            glyph = ArchiveDrawing(current.mark, current.dark)
            glyphMark = current.mark
            glyphDark = current.dark
        }
        val side = 46f * resources.displayMetrics.density
        glyph?.draw(canvas, side, (height - side) / 2f)
    }
}

private class KnowledgeIdentityHost(
    private val surface: KnowledgeIdentitySurface
) {
    private var motion: KnowledgeDirectoryMotion? = null
    private var motionActive = false

    init {
        surface.onIdentityPosted = ::bindPostedMotion
    }

    fun update(next: KnowledgeIdentityModel, nextMotion: KnowledgeDirectoryMotion, active: Boolean) {
        if (motion !== nextMotion) {
            motion?.release(surface)
            motion = nextMotion
        }
        motionActive = active
        surface.update(next)
        // Also cover a new active flag when the exact frame is already posted.
        bindPostedMotion()
    }

    private fun bindPostedMotion() {
        val view = surface
        val motion = motion ?: return
        val active = motionActive
        // A synchronous post already bound this same motion; an unchanged
        // recompose likewise needs no native Surface.isValid validation.
        if (motion.isBoundTo(view, active)) return
        if (active && !view.hasPostedCurrentIdentity()) return
        motion.bind(view, active)
    }

    fun release() {
        surface.onIdentityPosted = null
        motion?.release(surface)
        motion = null
        surface.releaseIdentity()
    }
}

private fun knowledgeIdentityPlatformView(
    context: android.content.Context
): KnowledgeIdentitySurface = KnowledgeIdentitySurface(context).apply {
    tag = KnowledgeIdentityHost(this)
}

@Composable
private fun KnowledgeAnimatedIdentityRow(
    motion: KnowledgeDirectoryMotion,
    routeKey: String?,
    mark: ArchiveMark,
    title: String,
    itemCount: String,
    archive: KnowledgeArchivePalette,
    active: Boolean
) {
    val titleSize = MaterialTheme.typography.titleLarge.fontSize.value
        .takeIf { it.isFinite() && it > 0f } ?: 22f
    val labelSize = MaterialTheme.typography.labelMedium.fontSize.value
        .takeIf { it.isFinite() && it > 0f } ?: 12f
    val model = KnowledgeIdentityModel(routeKey, mark, title, itemCount,
        archive.foil.toArgb(), archive.foil.copy(alpha = 0.84f).toArgb(),
        MaterialTheme.colorScheme.background.luminance() < 0.5f, titleSize, labelSize)
    androidx.compose.ui.viewinterop.AndroidView(
        modifier = Modifier.fillMaxWidth(),
        factory = { context -> knowledgeIdentityPlatformView(context).also { it.update(model) } },
        update = { view ->
            (view.tag as KnowledgeIdentityHost).update(model, motion, active)
        },
        onRelease = { view ->
            (view.tag as KnowledgeIdentityHost).release()
        }
    )
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
internal fun KnowledgeHierarchyBrowser(index: KnowledgeHierarchy, parentId: String?, busy: Boolean,
    message: String, currentScope: (KnowledgeHierarchy?, KnowledgeDirectoryOrderScope?, Boolean) -> KnowledgeDirectoryOrderScope?,
    onBack: () -> Unit, onBrowse: (String?) -> Unit,
    onOpen: (KnowledgeHierarchyNode) -> Unit, onRequest: (KnowledgeHierarchyRequest) -> Unit) {
    val workspace = LocalNoteMediaWorkspaceKey.current
    val active = LocalDocumentTransitionActive.current
    // One live directory only. Keep the scroll viewport, rows and drag
    // coordinate system stationary. Animate only the incoming archive identity
    // row, never the action buttons, card chrome or full-screen directory.
    // The animated fraction is never read by composition or measurement.
    // Navigation history is only sampled when the parent key changes. It is not
    // observable UI state; writing it after composition must not invalidate the
    // whole directory during the first animated frames.
    val route = remember(index, workspace, parentId) { DirectoryRoute(index, parentId) }
    val previous = remember(workspace) { java.util.concurrent.atomic.AtomicReference(route) }
    val initialOffset = remember(workspace, parentId) {
        val origin = previous.get()
        when {
            !active || origin.id == parentId -> 0f
            route.depth < origin.depth -> -0.08f
            else -> 0.08f
        }
    }
    SideEffect { previous.set(route) }
    val motion = remember(workspace, parentId, initialOffset) {
        KnowledgeDirectoryMotion("$workspace:$parentId", initialOffset)
    }
    // The document transition frame owns the opaque window background.
    val viewport = Modifier.fillMaxSize().clipToBounds()
    Box(if (active) viewport else viewport.clearAndSetSemantics {}) {
        KnowledgeHierarchyBrowserFrame(index, parentId, busy, message, currentScope,
            route = route, titleMotion = motion,
            onBack = onBack, onBrowse = onBrowse, onOpen = onOpen, onRequest = onRequest)
        if (!active) DocumentEditorInputBarrier()
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun KnowledgeHierarchyBrowserFrame(index: KnowledgeHierarchy, parentId: String?, busy: Boolean,
    message: String, currentScope: (KnowledgeHierarchy?, KnowledgeDirectoryOrderScope?, Boolean) -> KnowledgeDirectoryOrderScope?,
    route: DirectoryRoute, titleMotion: KnowledgeDirectoryMotion,
    onBack: () -> Unit, onBrowse: (String?) -> Unit,
    onOpen: (KnowledgeHierarchyNode) -> Unit, onRequest: (KnowledgeHierarchyRequest) -> Unit) {
    val workspace = LocalNoteMediaWorkspaceKey.current
    val context = LocalContext.current
    val active = LocalDocumentTransitionActive.current
    val density = LocalDensity.current
    val haptic = LocalHapticFeedback.current
    val workerScope = key(workspace, parentId) { rememberCoroutineScope() }
    val listState = key(workspace, parentId) { rememberLazyListState() }
    // Retain the bounded title surface between folders, never across
    // workspaces. The Bundle-compatible header key cannot match a document ID.
    val headerKey = remember(workspace) { arrayListOf("archive-identity", workspace) }
    val directoryScope = remember(index, workspace, parentId, active, busy) {
        knowledgeDirectoryOrderScope(index, workspace, parentId, active && !busy)
    }
    val latestIndex by rememberUpdatedState(index)
    val latestScope by remember {
        mutableStateOf(directoryScope, androidx.compose.runtime.referentialEqualityPolicy())
    }.apply { value = directoryScope }
    val latestFreshScope by rememberUpdatedState(currentScope)
    val latestInteractive by rememberUpdatedState(active && !busy)
    // Empty and singleton directories have exactly one possible visible order.
    // A cardinality transition back to multiple children must acquire a fresh
    // durable order before any drag or accessibility reorder can be admitted.
    val needsStoredOrder = directoryScope.requiresStoredOrder
    var savedIds by remember(workspace, parentId, needsStoredOrder) { mutableStateOf<List<String>>(emptyList()) }
    var loaded by remember(workspace, parentId, needsStoredOrder) { mutableStateOf(!needsStoredOrder) }
    var loading by remember(workspace, parentId, needsStoredOrder) { mutableStateOf(needsStoredOrder) }
    var saving by remember(workspace, parentId) { mutableStateOf(false) }
    var reload by remember(workspace, parentId) { mutableIntStateOf(0) }
    var orderMessage by remember(workspace, parentId, needsStoredOrder) { mutableStateOf("") }
    var pendingIds by remember(workspace, parentId) { mutableStateOf<List<String>?>(null) }
    var previewIds by remember(workspace, parentId) {
        // Each position change publishes a distinct immutable projected list.
        // Structural equality would walk an entire long prefix on each move.
        mutableStateOf<List<String>?>(null, androidx.compose.runtime.referentialEqualityPolicy())
    }
    var dragging by remember(workspace, parentId) { mutableStateOf<KnowledgeDirectoryDragVisual?>(null) }
    var autoScrollJob by remember(workspace, parentId) { mutableStateOf<Job?>(null) }
    var autoScrollGeneration by remember(workspace, parentId) { mutableIntStateOf(0) }
    // Layout coordinates are event-time geometry, not a compositional input.
    // Avoid a snapshot write from layout while the translated layer animates.
    val viewport = remember(workspace, parentId) { java.util.concurrent.atomic.AtomicReference<LayoutCoordinates?>(null) }
    val handleBounds = remember(workspace, parentId) { mutableMapOf<String, Rect>() }
    // Active/busy changes affect write access only. Never compare sibling
    // lists or retain a previous index to detect such a transition.
    val normalIds = remember(index, workspace, parentId, savedIds) {
        knowledgeDirectoryOrderedIds(directoryScope, savedIds)
    }
    val displayedIds = pendingIds ?: previewIds ?: normalIds
    // Admission rejects both active dragging and pending saves, so only
    // the normal order is needed here; do not compare preview Lists in State.
    val latestNormalIds by remember {
        mutableStateOf(normalIds, androidx.compose.runtime.referentialEqualityPolicy())
    }.apply { value = normalIds }
    val edgePx = with(density) { 64.dp.toPx() }
    val maxScrollPx = with(density) { 18.dp.toPx() }
    val hysteresisPx = with(density) { 5.dp.toPx() }

    fun freshScope(reuseRendered: Boolean = false): KnowledgeDirectoryOrderScope? = latestFreshScope(
        if (reuseRendered) latestIndex else null, if (reuseRendered) latestScope else null, latestInteractive
    )?.takeIf {
        latestInteractive && it.workspaceKey == workspace && it.parentId == parentId
    }
    fun stopAutoScroll() {
        autoScrollGeneration++
        autoScrollJob?.cancel()
        autoScrollJob = null
    }
    fun cancelDrag() {
        stopAutoScroll()
        dragging?.session?.cancel()
        dragging = null
        previewIds = null
    }
    fun navigation(action: () -> Unit) {
        if (!latestInteractive || saving || freshScope(reuseRendered = true) == null) return
        cancelDrag()
        action()
    }
    fun submitOrder(expected: KnowledgeDirectoryOrderScope, proposed: List<String>) {
        val current = freshScope()
        if (!loaded || loading || saving || current == null || !expected.isSameSnapshot(current)) return
        saving = true
        pendingIds = proposed
        orderMessage = ""
        workerScope.launch {
            val committed = try {
                KnowledgeDirectoryOrderStore.commit(context, expected, { freshScope() }, proposed)
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (_: Exception) { false }
            kotlinx.coroutines.currentCoroutineContext().ensureActive()
            saving = false
            pendingIds = null
            val stillHere = freshScope()
            if (stillHere == null) return@launch
            if (committed) savedIds = proposed
            else {
                orderMessage = "排序未保存，已恢复原顺序。请核对目录和存储后重试。"
                loaded = false
                reload++
            }
        }
    }
    fun finishDrag() {
        val visual = dragging ?: return
        val current = freshScope()
        stopAutoScroll()
        dragging = null
        previewIds = null
        if (current == null) { visual.session.cancel(); return }
        val proposed = visual.session.finish(current) ?: return
        submitOrder(visual.session.expectedScope, proposed)
    }
    fun updateDrag(pointerY: Float) {
        val visual = dragging ?: return
        // Preview uses the current projection; begin/drop/write independently read authoritative state.
        val current = latestScope
        if (!latestInteractive || !visual.session.expectedScope.isSameSnapshot(current)) {
            cancelDrag()
            orderMessage = "目录内容或权限已变化，请重新拖动。"
            return
        }
        val sourceIndex = visual.session.indexInPreview(visual.session.draggedId)
        if (sourceIndex < 0) return
        val center = pointerY - visual.pointerOffsetY + visual.heightPx / 2f
        val target = listState.layoutInfo.visibleItemsInfo.filter { item ->
            val id = item.key as? String
            val position = id?.let(visual.session::indexInPreview) ?: -1
            val midpoint = item.offset + item.size / 2f
            position >= 0 && id != visual.session.draggedId &&
                ((position > sourceIndex && center > midpoint + hysteresisPx) ||
                    (position < sourceIndex && center < midpoint - hysteresisPx))
        }.minByOrNull { abs(center - (it.offset + it.size / 2f)) }
        if (target != null) visual.session.move(current, target.key as String)
        if (!visual.session.isActive) { cancelDrag(); return }
        previewIds = visual.session.previewIds
        visual.pointerY.floatValue = pointerY
    }
    fun autoScrollStep(pointerY: Float): Float {
        val layout = listState.layoutInfo
        val start = layout.viewportStartOffset.toFloat()
        val end = (layout.viewportEndOffset - layout.afterContentPadding).toFloat()
        if (end <= start) return 0f
        val edge = edgePx.coerceAtMost((end - start) / 3f).coerceAtLeast(1f)
        val strength = when {
            pointerY < start + edge -> ((pointerY - start - edge) / edge).coerceIn(-1f, 0f)
            pointerY > end - edge -> ((pointerY - end + edge) / edge).coerceIn(0f, 1f)
            else -> 0f
        }
        return strength * abs(strength) * maxScrollPx
    }
    fun updateAutoScroll() {
        val visual = dragging ?: return
        if (autoScrollStep(visual.pointerY.floatValue) == 0f) { stopAutoScroll(); return }
        if (autoScrollJob?.isActive == true) return
        val generation = ++autoScrollGeneration
        autoScrollJob = workerScope.launch {
            try {
                while (isActive) {
                    val current = dragging ?: break
                    if (!latestInteractive ||
                        !current.session.expectedScope.isSameSnapshot(latestScope)) { cancelDrag(); break }
                    val step = autoScrollStep(current.pointerY.floatValue)
                    if (step == 0f) break
                    val consumed = listState.scrollBy(step)
                    // scrollBy may suspend while a newer pointer event updates the drag.
                    val latest = dragging ?: break
                    if (generation != autoScrollGeneration || latest.session !== current.session) break
                    updateDrag(latest.pointerY.floatValue)
                    if (consumed == 0f) break
                    delay(16)
                }
            } finally {
                if (generation == autoScrollGeneration) autoScrollJob = null
            }
        }
    }
    fun startDrag(id: String, pointer: Offset): Boolean {
        if (!loaded || loading || saving || dragging != null) return false
        val current = freshScope() ?: return false
        if (!latestScope.isSameSnapshot(current)) return false
        val session = KnowledgeDirectoryDragSession.start(current, latestNormalIds, id) ?: return false
        val item = listState.layoutInfo.visibleItemsInfo.firstOrNull { it.key == id } ?: return false
        val node = latestIndex.nodes[id] ?: return false
        dragging = KnowledgeDirectoryDragVisual(session, node, androidx.compose.runtime.mutableFloatStateOf(pointer.y),
            (pointer.y - item.offset).coerceIn(0f, item.size.toFloat()), item.size)
        previewIds = session.previewIds
        orderMessage = ""
        haptic.performHapticFeedback(HapticFeedbackType.LongPress)
        updateAutoScroll()
        return true
    }
    fun moveOnePosition(id: String, direction: Int): Boolean {
        if (!loaded || loading || saving || dragging != null) return false
        val current = freshScope() ?: return false
        if (!latestScope.isSameSnapshot(current)) return false
        val ids = latestNormalIds
        val sourceIndex = ids.indexOf(id)
        val target = ids.getOrNull(sourceIndex + direction) ?: return false
        val session = KnowledgeDirectoryDragSession.start(current, ids, id) ?: return false
        if (!session.move(current, target)) return false
        val proposed = session.finish(current) ?: return false
        submitOrder(current, proposed)
        return true
    }

    DisposableEffect(workerScope) {
        onDispose {
            dragging?.session?.cancel()
            autoScrollJob?.cancel()
            handleBounds.clear()
        }
    }
    // A directory with at most one child has no saved order to wait for.
    // Leaving this branch cancels a pending multi-child load on this route.
    if (needsStoredOrder) {
        LaunchedEffect(workspace, parentId, needsStoredOrder, reload) {
            loading = true
            try {
                val stored = KnowledgeDirectoryOrderStore.load(context, workspace, parentId)
                kotlinx.coroutines.currentCoroutineContext().ensureActive()
                savedIds = stored
                loaded = true
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (_: Exception) {
                loaded = false
                orderMessage = "无法读取本机目录顺序，请重试。"
            } finally {
                loading = false
            }
        }
    }
    LaunchedEffect(index, workspace, parentId, active, busy) {
        val session = dragging?.session
        if (session != null && (!active || busy || !session.expectedScope.isSameSnapshot(directoryScope))) {
            cancelDrag()
        }
    }
    BackHandler(enabled = active) { navigation(onBack) }
    val node = parentId?.let(index.nodes::get)
    val canSort = active && !busy && !saving && loaded && !loading && directoryScope.canReorder && displayedIds.size > 1
    val navigationEnabled = active && !busy && !saving && dragging == null
    Box(Modifier.fillMaxSize().background(knowledgeArchivePalette().desk).windowInsetsPadding(WindowInsets.safeDrawing).padding(horizontal = 14.dp)
        .onGloballyPositioned { viewport.set(it) }
        .pointerInput(workspace, parentId, workerScope) {
            // The viewport owns the pointer: recycling an offscreen dragged row cannot end the gesture.
            awaitEachGesture {
                val down = awaitFirstDown(requireUnconsumed = false)
                val id = listState.layoutInfo.visibleItemsInfo.firstNotNullOfOrNull { item ->
                    (item.key as? String)?.takeIf { handleBounds[it]?.contains(down.position) == true }
                } ?: return@awaitEachGesture
                val pressed = awaitLongPressOrCancellation(down.id) ?: return@awaitEachGesture
                if (!startDrag(id, pressed.position)) return@awaitEachGesture
                pressed.consume()
                try {
                    val released = drag(pressed.id) { change ->
                        if (dragging != null) {
                            change.consume()
                            updateDrag(change.position.y)
                            updateAutoScroll()
                        }
                    }
                    if (released) {
                        currentEvent.changes.forEach { if (it.changedToUp()) it.consume() }
                        finishDrag()
                    } else cancelDrag()
                } finally {
                    // Coroutine cancellation is a cancellation, never a drop/commit.
                    if (dragging != null) cancelDrag()
                }
            }
        }) {
        LazyColumn(Modifier.fillMaxSize(), state = listState, userScrollEnabled = active && dragging == null && !saving,
            contentPadding = PaddingValues(bottom = 100.dp)) {
            item(key = headerKey) {
                val archive = knowledgeArchivePalette()
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically) {
                    TextButton(enabled = active && !busy && !saving,
                        onClick = { navigation(onBack) },
                        colors = ButtonDefaults.textButtonColors(contentColor = archive.ink)) {
                        Text("返回")
                    }
                    Text("知识目录", style = MaterialTheme.typography.titleMedium.copy(
                        fontWeight = FontWeight.SemiBold, color = archive.ink))
                    // Reserve the same measured width before and after order
                    // loading so completion does not move the header title.
                    Box(Modifier.width(64.dp).heightIn(min = 22.dp),
                        contentAlignment = Alignment.CenterEnd) {
                        if (busy || saving) {
                            CircularProgressIndicator(Modifier.size(22.dp))
                        } else if (loading) {
                            Text("读取排序", style = MaterialTheme.typography.labelSmall,
                                color = archive.ink.copy(alpha = 0.72f), maxLines = 1)
                        }
                    }
                }
                if (parentId != null) KnowledgeBreadcrumbs(route) {
                    navigation { onBrowse(it) }
                }
                Spacer(Modifier.height(8.dp))
                // Keep the opaque archive chrome and interactive controls fixed.
                // Only the small, noninteractive identity row participates in
                // directional motion; the action hit targets never translate.
                Box(modifier = Modifier.fillMaxWidth()) {
                    // The chrome is a sibling layer, not the moving row's
                    // parent display list. Title updates therefore submit one
                    // small layer property without re-recording the paper.
                    Spacer(
                        modifier = Modifier.matchParentSize().graphicsLayer {
                            compositingStrategy = androidx.compose.ui.graphics.CompositingStrategy.Auto
                        }.notebookCover(archive, joined = true)
                    )
                    Box(Modifier.fillMaxWidth().padding(start = 23.dp, end = 12.dp, top = 12.dp, bottom = 12.dp)) {
                        KnowledgeAnimatedIdentityRow(
                            motion = titleMotion,
                            routeKey = route.id,
                            mark = childMark(node?.isFolder != false, displayedIds.isNotEmpty()),
                            title = node?.title?.takeIf { it.isNotBlank() }
                                ?: localizedUiText(if (node == null) "全部资料" else "无标题"),
                            itemCount = hierarchyItemCount(displayedIds.size),
                            archive = archive,
                            active = navigationEnabled
                        )
                    }
                }
                Column(Modifier.fillMaxWidth()
                    .clip(RoundedCornerShape(bottomStart = 12.dp, bottomEnd = 12.dp))
                    .background(archive.paper).padding(start = 10.dp, end = 10.dp, top = 10.dp, bottom = 2.dp)) {
                        key(workspace, parentId) {
                            KnowledgeHierarchyActions(index, parentId, !navigationEnabled,
                                onRequest = { request -> navigation { onRequest(request) } },
                                onOpenBody = node?.note?.let { { navigation { onOpen(node) } } })
                        }
                }
                Spacer(Modifier.height(12.dp))
                if (message.isNotBlank()) Text(message, color = MaterialTheme.colorScheme.error)
                if (orderMessage.isNotBlank()) Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(orderMessage, modifier = Modifier.weight(1f), color = MaterialTheme.colorScheme.error,
                        style = MaterialTheme.typography.bodySmall)
                    if (!loaded && !loading) TextButton(onClick = { orderMessage = ""; reload++ }) { Text("重试") }
                }
            }
            itemsIndexed(displayedIds, key = { _, id -> id }) { position, id ->
                val child = index.nodes[id]
                if (child != null) {
                    val placeholder = dragging?.session?.draggedId == id
                    val handleSlot = directoryScope.hasVisibleDragHandle(index, child, displayedIds.size)
                    val draggable = canSort && handleSlot
                    DisposableEffect(id, handleBounds, draggable) { onDispose { handleBounds.remove(id) } }
                    var rowModifier: Modifier = if (dragging != null || pendingIds != null) Modifier.animateItem(
                        fadeInSpec = null,
                        placementSpec = spring(dampingRatio = Spring.DampingRatioNoBouncy, stiffness = Spring.StiffnessMedium),
                        fadeOutSpec = null
                    ) else Modifier
                    if (placeholder) rowModifier = rowModifier.graphicsLayer { alpha = 0f }.clearAndSetSemantics { }
                    else if (draggable) rowModifier = rowModifier.semantics {
                        customActions = buildList {
                            if (position > 0) add(CustomAccessibilityAction("上移") { moveOnePosition(id, -1) })
                            if (position < displayedIds.lastIndex) add(CustomAccessibilityAction("下移") { moveOnePosition(id, 1) })
                        }
                    }
                    KnowledgeHierarchyRow(child, index, modifier = rowModifier, enabled = navigationEnabled,
                        first = position == 0, last = position == displayedIds.lastIndex,
                        trailing = {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                // Allocate identical row width during the
                                // auxiliary order read. No inactive handle
                                // receives a pointer target or sort semantics.
                                if (handleSlot) {
                                    val interaction = if (draggable) Modifier.semantics {
                                        contentDescription = "$KNOWLEDGE_DIRECTORY_DRAG_LABEL，${child.title.ifBlank { "无标题" }}"
                                        stateDescription = "第 ${position + 1} 项，共 ${displayedIds.size} 项"
                                    }.onGloballyPositioned { handle ->
                                        val surface = viewport.get()
                                        if (surface?.isAttached == true && handle.isAttached) {
                                            handleBounds[id] = surface.localBoundingBoxOf(handle, clipBounds = false)
                                        }
                                    } else Modifier.clearAndSetSemantics {}
                                    Box(Modifier.size(48.dp).then(interaction),
                                        contentAlignment = Alignment.Center) {
                                        ArchiveGrip(draggable)
                                    }
                                }
                                KnowledgeLegalExclusionAction(workspace, child.id, child.title, index, compact = true)
                            }
                        }) {
                        navigation { if (child.isFolder) onBrowse(child.id) else onOpen(child) }
                    }
                }
            }
            if (displayedIds.isEmpty()) item(key = 1L) {
                val archive = knowledgeArchivePalette()
                Text("此处还没有页面或文件夹",
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 24.dp),
                    style = MaterialTheme.typography.bodyMedium, textAlign = TextAlign.Center,
                    color = archive.ink.copy(alpha = 0.76f))
            }
        }
        dragging?.let { visual ->
            Surface(modifier = Modifier.fillMaxWidth().height(with(density) { visual.heightPx.toDp() })
                .graphicsLayer {
                    translationY = (visual.pointerY.floatValue - visual.pointerOffsetY).roundToInt().toFloat()
                    scaleX = 1.015f; scaleY = 1.015f
                }
                .zIndex(1f).clearAndSetSemantics { }, shape = RoundedCornerShape(12.dp),
                tonalElevation = 3.dp, shadowElevation = 10.dp) {
                KnowledgeHierarchyRow(visual.node, index, enabled = false,
                    trailing = { Row(verticalAlignment = Alignment.CenterVertically) {
                        Box(Modifier.size(48.dp), contentAlignment = Alignment.Center) { ArchiveGrip(true) }
                        Spacer(Modifier.size(48.dp))
                    } }) { }
            }
        }
    }
}

@Composable
internal fun KnowledgeHierarchyActionDialog(request: KnowledgeHierarchyRequest, index: KnowledgeHierarchy,
    workspaceKey: String, busy: Boolean, stage: String, error: String, onDismiss: () -> Unit, onSubmit: (String?, String) -> Unit) {
    val node = request.id?.let(index.nodes::get)
    val location = request.id?.let(index::location)
    val moving = request.action == "move"
    // A move picker follows the live source location. Changes made elsewhere reset
    // the pending target, so an earlier parent cannot be submitted by accident.
    val sourceLocationKey = listOf(location?.parentId, location?.issue, location?.available,
        location?.canMove, location?.ancestors?.map { it.id })
    var title by rememberSaveable(request) { mutableStateOf(if (request.action == "rename") node?.title.orEmpty() else "") }
    var parent by rememberSaveable(request, sourceLocationKey) { mutableStateOf(if (moving) location?.parentId else request.parentId) }
    var destinationChosen by rememberSaveable(request, sourceLocationKey) { mutableStateOf(false) }
    var query by rememberSaveable(request) { mutableStateOf("") }
    val creating = request.action.startsWith("create_")
    val naming = creating || request.action == "rename"
    var waitingSeconds by remember(request) { androidx.compose.runtime.mutableIntStateOf(0) }
    LaunchedEffect(busy) {
        if (busy) {
            while (true) { kotlinx.coroutines.delay(1_000L); waitingSeconds += 1 }
        } else waitingSeconds = 0
    }
    val valid = !busy && when {
        naming -> (if (creating) index.mayCreateInside(request.parentId) else node?.writable == true) && title.isNotBlank() && title.length <= 120 && !title.contains('\n')
        moving -> destinationChosen && index.canMoveTo(request.id.orEmpty(), parent)
        else -> node?.writable == true
    }
    AlertDialog(onDismissRequest = { if (!busy) onDismiss() }, title = { Text(when(request.action) {
        "create_folder" -> "新建文件夹"; "create_page" -> "新建页面"; "rename" -> "重命名"
        "move" -> "移动到"; "to_folder" -> "转为文件夹"; else -> "转为页面"
    }) }, text = {
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            if (naming) {
                val input = rememberBoundedEntry(title) { if (!busy) title = it }
                OutlinedTextField(value = input.value, onValueChange = input::edit, singleLine = true,
                    enabled = !busy, label = { Text("名称") },
                    modifier = if (busy) Modifier.fillMaxWidth() else Modifier.fillMaxWidth()
                        .titleEditingKeys(true, { input.value }, input::edit))
            }
            if (moving) {
                OutlinedTextField(value = query, onValueChange = { query = it.take(120) }, singleLine = true,
                    enabled = !busy, label = { Text("查找位置") }, modifier = Modifier.fillMaxWidth())
                Text("当前位置：" + knowledgeLocationPath(location))
                knowledgeLocationMessage(location)?.let { Text(it, style = MaterialTheme.typography.bodySmall) }
                Text("目标：" + if (!destinationChosen) "请选择位置" else parent?.let { target ->
                    if (index.nodes.containsKey(target)) "知识目录 / " + index.pathLabel(target) else "所选位置已不存在"
                }.orEmpty().ifBlank { "知识目录" })
                // Resolve legal targets only once for this hierarchy snapshot. History contains
                // stable IDs, not paths or document bodies, and can never grant move rights.
                val sourceId = request.id.orEmpty()
                val destinations = remember(index, sourceId) {
                    buildList<String?> {
                        if (index.canMoveTo(sourceId, null)) add(null)
                        val currentParent = index.parentOf(sourceId)
                        index.moveTargets(sourceId).forEach { target ->
                            if (target.id != currentParent) add(target.id)
                        }
                    }
                }
                val context = LocalContext.current
                val history = remember(context, workspaceKey, request) {
                    readKnowledgeMoveHistory(context, workspaceKey)
                }
                val defaultGroups = remember(workspaceKey, destinations, history) {
                    val eligible = destinations.toHashSet()
                    val frequent = rankKnowledgeMoveHistory(history, System.currentTimeMillis())
                        .map { it.id }.filter { it in eligible }.take(5)
                    val recent = recentKnowledgeMoveHistory(history)
                        .map { it.id }.filter { it in eligible && it !in frequent }.take(3)
                    val other = destinations.filter { it !in frequent && it !in recent }
                    listOf("常用位置" to frequent, "最近使用" to recent, "全部位置" to other)
                }
                val search = query.trim()
                val groups = remember(workspaceKey, index, destinations, defaultGroups, search) {
                    if (search.isEmpty()) defaultGroups else listOf("搜索结果" to destinations.filter { id ->
                        if (id == null) "知识目录（根级） root directory".contains(search, ignoreCase = true)
                        else index.pathLabel(id).contains(search, ignoreCase = true)
                    })
                }
                LazyColumn(Modifier.fillMaxWidth().heightIn(max = 300.dp)) {
                    groups.forEach { (heading, targetIds) ->
                        if (targetIds.isNotEmpty()) {
                            item(key = "heading:" + heading) {
                                Text(com.ofairyo.gridtimer.i18n.localizedUiText(heading),
                                    style = MaterialTheme.typography.labelLarge,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant)
                            }
                            items(targetIds, key = { heading + ":" + (it ?: "root") }) { targetId ->
                                TextButton(enabled = !busy && location?.canMove == true,
                                    modifier = Modifier.fillMaxWidth(),
                                    onClick = { parent = targetId; destinationChosen = true }) {
                                    Text(if (targetId == null)
                                        com.ofairyo.gridtimer.i18n.localizedUiText("知识目录（根级）")
                                        else index.pathLabel(targetId), modifier = Modifier.fillMaxWidth())
                                }
                            }
                        }
                    }
                    if (search.isNotEmpty() && groups.all { it.second.isEmpty() }) item {
                        Text(com.ofairyo.gridtimer.i18n.localizedUiText("未找到匹配的位置"))
                    }
                }
            } else if (!naming) Text("保留正文、附件、页面链接和子项，只更改页面类型。可随时转换回来。")
            if (creating) Text("位置：" + request.parentId?.let(index::pathLabel).orEmpty().ifBlank { "知识目录" })
            if (busy) {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    CircularProgressIndicator(Modifier.size(22.dp))
                    Text(if (stage == "waiting") "等待前序保存完成…" else "正在写入本地数据…")
                }
                if (waitingSeconds >= 8) Text(
                    if (stage == "waiting") "前序任务仍在保存；若本次尚未开始，将自动结束等待并保留输入。"
                    else "正在可靠写入，完成前不会重复提交。",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            if (error.isNotBlank()) Text(error, color = MaterialTheme.colorScheme.error)
        }
    }, confirmButton = { TextButton(enabled = valid, onClick = { onSubmit(parent, title.trim()) }) { Text("确定") } },
        dismissButton = { TextButton(enabled = !busy, onClick = onDismiss) { Text("取消") } })
}


// All exclusion UI is Android-only. The underlying encrypted policy never
// changes knowledge data, shared synchronization state, or other risk modules.
private data class KnowledgeLegalExclusionPolicy(
    val rootExcluded: Boolean,
    val ids: Set<String>
)

private object KnowledgeLegalExclusionRevisions {
    val values = androidx.compose.runtime.mutableStateMapOf<String, Int>()
    // Immutable parsed result is shared by all rows. The main thread only
    // performs a nonblocking cache lookup; IO and Keystore stay off Main.
    private val cache = java.util.concurrent.ConcurrentHashMap<String, Pair<Int, Result<KnowledgeLegalExclusionPolicy>>>()

    fun cached(workspaceKey: String, revision: Int): Result<KnowledgeLegalExclusionPolicy>? =
        cache[workspaceKey]?.takeIf { it.first == revision }?.second

    suspend fun load(
        context: android.content.Context,
        workspaceKey: String,
        revision: Int
    ): Result<KnowledgeLegalExclusionPolicy> = kotlinx.coroutines.withContext(kotlinx.coroutines.Dispatchers.IO) {
        loadOnWorker(context, workspaceKey, revision)
    }

    @Synchronized
    private fun loadOnWorker(
        context: android.content.Context,
        workspaceKey: String,
        revision: Int
    ): Result<KnowledgeLegalExclusionPolicy> {
        cached(workspaceKey, revision)?.let { return it }
        val current = runCatching {
            val policy = org.json.JSONObject(
                com.ofairyo.gridtimer.data.LegalKnowledgeExclusionStore.snapshot(context, workspaceKey)
            )
            val ids = buildSet {
                val all = policy.optJSONArray("nodeIds")
                if (all != null) for (i in 0 until all.length()) add(all.optString(i))
            }
            KnowledgeLegalExclusionPolicy(policy.optBoolean("rootExcluded"), ids)
        }
        // A delayed old-revision reader cannot evict the newer result.
        if ((cache[workspaceKey]?.first ?: revision) <= revision) cache[workspaceKey] = revision to current
        return current
    }
}

@Composable
private fun KnowledgeLegalExclusionAction(
    workspaceKey: String,
    nodeId: String?,
    title: String,
    index: KnowledgeHierarchy,
    compact: Boolean = false,
    settingsLabel: String? = null
) {
    val context = LocalContext.current.applicationContext
    val archive = knowledgeArchivePalette()
    val revision = KnowledgeLegalExclusionRevisions.values[workspaceKey] ?: 0
    // Key the result to the revision so a stale policy is never actionable
    // while a new workspace/revision is being loaded.
    var loaded by remember(workspaceKey, revision) {
        mutableStateOf(KnowledgeLegalExclusionRevisions.cached(workspaceKey, revision))
    }
    if (loaded == null) {
        LaunchedEffect(context, workspaceKey, revision) {
            loaded = KnowledgeLegalExclusionRevisions.load(context, workspaceKey, revision)
        }
    }
    val policy = loaded?.getOrNull()
    val ids = policy?.ids.orEmpty()
    val direct = if (nodeId == null) policy?.rootExcluded == true else nodeId in ids
    var menuOpen by remember(workspaceKey, nodeId, revision) { mutableStateOf(false) }
    var confirmation by remember(workspaceKey, nodeId, revision) { mutableStateOf(false) }
    // Compact rows only show a menu launcher. Resolve ancestry when an action
    // becomes visible and keep checking it through the confirmation dialog.
    val reviewing = !compact || menuOpen || confirmation
    val inherited = if (!reviewing) true else remember(index, nodeId, policy) {
        nodeId != null && policy != null && (
            policy.rootExcluded || (ids.isNotEmpty() && index.ancestors(nodeId).any { ancestor -> ancestor.id in ids })
        )
    }
    var failure by remember(workspaceKey, nodeId) { mutableStateOf<String?>(null) }
    val nextExcluded = !direct
    val caption = when {
        inherited -> "继承上级排除"
        direct -> "恢复参与法律分析"
        else -> "排除法律风险分析"
    }
    val enabled = loaded?.isSuccess == true && !inherited

    if (compact) {
        Box {
            val settings = localizedUiText(settingsLabel ?: "法律风险分析设置")
            if (settingsLabel == null) {
                IconButton(enabled = loaded?.isSuccess == true, onClick = { menuOpen = true },
                    modifier = Modifier.size(48.dp).semantics { contentDescription = settings }) {
                    val dots = archive.muted.copy(alpha = if (loaded?.isSuccess == true) 1f else 0.40f)
                    Canvas(Modifier.size(20.dp)) {
                        for (i in -1..1) drawCircle(dots, size.width * 0.08f, center + Offset(0f, i * size.height / 3.5f))
                    }
                }
            } else {
                TextButton(enabled = loaded?.isSuccess == true, onClick = { menuOpen = true },
                    colors = ButtonDefaults.textButtonColors(contentColor = archive.ink),
                    modifier = Modifier.heightIn(min = 48.dp).semantics {
                        contentDescription = settings
                    }) { ArchiveDisclosure(settings, menuOpen, archive.ink) }
            }
            DropdownMenu(expanded = menuOpen, onDismissRequest = { menuOpen = false }) {
                DropdownMenuItem(
                    text = { Text(caption) },
                    enabled = enabled,
                    onClick = { menuOpen = false; confirmation = true }
                )
            }
        }
    } else {
        TextButton(enabled = enabled, onClick = { confirmation = true },
            modifier = Modifier.heightIn(min = 48.dp)) {
            Text(if (nodeId == null && !direct) "排除整个知识模块" else caption)
        }
    }
    if (loaded?.isFailure == true && (!compact || settingsLabel != null)) {
        Text("排除规则不可读取，法律分析已阻止发送。", color = MaterialTheme.colorScheme.error)
    }
    if (failure != null) {
        AlertDialog(onDismissRequest = { failure = null }, text = { Text(failure.orEmpty()) },
            confirmButton = { TextButton(onClick = { failure = null }) { Text("确定") } })
    }
    if (confirmation && enabled) {
        AlertDialog(
            onDismissRequest = { confirmation = false },
            title = { Text(if (nextExcluded) "确认排除法律分析？" else "恢复参与法律分析？") },
            text = { Text(
                if (nextExcluded)
                    "确定后，“" + (title.ifBlank { "知识目录" }) +
                        "”及其下级知识内容和附件将不再发送给 AI 进行法律风险分析。本机将长期记住此设置，不影响正常知识同步。"
                else
                    "恢复后，这个范围将重新参与未来的法律风险分析；仍受其他上级排除规则约束。"
            ) },
            confirmButton = {
                TextButton(enabled = enabled, onClick = {
                    // A queued click from a retired revision must not mutate the
                    // new policy. The underlying store keeps its original checks.
                    if ((KnowledgeLegalExclusionRevisions.values[workspaceKey] ?: 0) != revision) {
                        confirmation = false
                        return@TextButton
                    }
                    val result = runCatching {
                        com.ofairyo.gridtimer.data.LegalKnowledgeExclusionStore.update(
                            context, workspaceKey, nodeId, nextExcluded
                        )
                    }
                    confirmation = false
                    if (result.isSuccess) {
                        failure = null
                        KnowledgeLegalExclusionRevisions.values[workspaceKey] = revision + 1
                    } else {
                        failure = "无法保存排除规则：" + result.exceptionOrNull()?.message.orEmpty()
                    }
                }) { Text(if (nextExcluded) "确认排除" else "确认恢复") }
            },
            dismissButton = {
                TextButton(onClick = { confirmation = false }) { Text("取消") }
            }
        )
    }
}
"####;

#[cfg(test)]
mod knowledge_page_reentry_tests {
    use super::*;

    #[test]
    fn navigation_functions_are_placed_after_selected_note_state() {
        assert!(STUDIO_NAVIGATION.contains("fun pushKnowledgeReturn()"));
        assert!(STUDIO_NAVIGATION.contains("fun restoreKnowledgeReturn(): Boolean"));
        assert!(STUDIO_NAVIGATION.contains("selectedNoteId = if (frame[0]"));
        assert!(!STUDIO_STATE.contains("fun pushKnowledgeReturn()"));
        let src = include_str!("android_knowledge_hierarchy_ui.rs");
        assert!(src.contains("var pendingCreatedNote "));
        assert!(src.contains("var selectedNoteId "));
        assert!(src.contains("let navigation_anchor = studio"));
        assert!(src.contains("studio.insert_str(navigation_anchor, STUDIO_NAVIGATION)"));
    }

    #[test]
    fn restoration_records_exact_document_directory_and_workspaces() {
        assert!(STUDIO_STATE.contains("knowledgeBackStack by rememberSaveable(workspaceKey)"));
        assert!(STUDIO_NAVIGATION.contains("fun pushKnowledgeReturn()"));
        assert!(STUDIO_NAVIGATION.contains("fun restoreKnowledgeReturn(): Boolean"));
        assert!(STUDIO_NAVIGATION.contains("val frame = knowledgeBackStack.takeLast(4)"));
        assert!(STUDIO_NAVIGATION.contains("hierarchyVisible = frame[2] == \"1\""));
        assert!(STUDIO_NAVIGATION.contains("hierarchyParentId = frame[3].takeIf"));
        assert!(STUDIO_NAVIGATION.contains("source.isDeleted() || source.isEncryptionLocked()"));
        assert!(!STUDIO_DIALOG.contains("LaunchedEffect(workspaceKey, selectedNoteId)"));
    }

    #[test]
    fn directory_navigation_preserves_back_origin_and_breadcrumb_parent() {
        assert!(HIERARCHY_BROWSER.contains("pushKnowledgeReturn(); hierarchyVisible = false"));
        assert!(HIERARCHY_BROWSER.contains("knowledgeReturnIsDocument(hierarchyParentId)"));
        assert!(HIERARCHY_BROWSER.contains("knowledgeReturnIsDocument(parent)"));
        assert!(HIERARCHY_BROWSER.contains("else if (!restoreKnowledgeReturn()) hierarchyVisible = false"));
        assert!(HIERARCHY_BROWSER.contains("if (knowledgeReturnIsDocument(it)) restoreKnowledgeReturn()"));
    }

    #[test]
    fn create_and_convert_routes_do_not_drop_the_parent_page() {
        assert!(STUDIO_DIALOG.contains("if (!knowledgeReturnIsDocument(parent)) pushKnowledgeReturn()"));
        assert!(STUDIO_DIALOG.contains("hierarchyParentId = parent; pushKnowledgeReturn()"));
        assert!(STUDIO_DIALOG.contains("if (request.action == \"create_folder\" || request.action == \"to_folder\")"));
    }

    #[test]
    fn encrypted_child_cancel_can_restore_parent_without_exposing_locked_source() {
        assert!(HIERARCHY_BROWSER.contains("pendingUnlockRoute = \"browser\""));
        assert!(STUDIO_STATE.contains("pendingUnlockRoute by remember(workspaceKey)"));
        assert!(STUDIO_NAVIGATION.contains("source.isEncryptionLocked()"));
    }
}

#[cfg(test)]
mod mobile_inline_children_tests {
    use super::CONTENTS;

    #[test]
    fn inline_children_are_complete_and_initially_expanded() {
        assert!(CONTENTS.contains("rememberSaveable(workspace, parentId) { mutableStateOf(true) }"));
        assert!(CONTENTS.contains("children.forEach { child ->"));
        assert!(CONTENTS.contains("KnowledgeHierarchyInlineRow(child, index, enabled = canInteract && expanded)"));
        assert!(!CONTENTS.contains("children.take(3)"));
        assert!(!CONTENTS.contains("查看全部 ${children.size} 项"));
    }

    #[test]
    fn inline_list_uses_parent_scroll_and_does_not_persist_expand_state() {
        assert!(CONTENTS.contains("expanded = !expanded"));
        assert!(CONTENTS.contains("KnowledgeHierarchyInlineRow("));
        assert!(CONTENTS.contains("if (supporting != null)"));
        assert!(!CONTENTS.contains("LazyColumn(Modifier.heightIn"));
    }
}

#[cfg(test)]
mod hierarchy_save_latency_tests {
    use super::*;

    #[test]
    fn hierarchy_save_stays_durable_and_logs_only_slow_phase_names() {
        let source = render(
            "com/ofairyo/gridtimer/data/TimerRepository.kt",
            "    suspend fun createNoteFolder(",
        )
        .unwrap();
        assert!(source.contains("persistImmediately = true, publishAfterDurable = true"));
        assert!(source.contains("withContext(NonCancellable)"));
        assert!(source.contains("expectedWorkspaceKey = expectedWorkspaceKey"));
        for phase in [
            "hierarchy_encode",
            "hierarchy_rust_mutation",
            "hierarchy_decode",
            "hierarchy_action_total",
        ] {
            assert!(source.contains(phase), "{phase}");
        }
        assert!(source.contains("hierarchy_fast_create"));
        assert!(source.contains("data.knowledgeCreationContext(id, parentId)"));
        assert!(source.contains("scopedJson?.let"));
        assert!(source.contains("val originalJson = strictPersistedJson.encodeToString(data)"));
        assert!(source.contains("knowledgeContainerCreateNoteJson"));
        assert!(source.contains("json.decodeFromString(NoteEntry.serializer(), it.toString())"));
        assert!(source.contains("add(createDelta.second)"));
        assert!(source.contains("position in 0..data.notes.size"));
        assert!(source.contains("knowledgeContainerActionAppDataJson("));
        assert!(source.contains("persistImmediately = true, publishAfterDurable = true"));
        assert!(source.contains("elapsedMs >= 1_000L"));
        assert!(!source.contains("title=$title"));
        assert!(!source.contains("workspace=$expectedWorkspaceKey"));
        let failure_log = source.split_once(r#"category = "notes.local_save.hierarchy_failure""#)
            .expect("hierarchy diagnostic").1.split_once("val detail").unwrap().0;
        assert!(source.contains(r#"mutatedJson == null -> "native_return_none""#));
        assert!(source.contains(r#"decoded == null -> "strict_decode_rejected""#));
        assert!(failure_log.contains("result=$nativeFailure"));
        for private in ["$id", "$title", "$parentId", "$expectedWorkspaceKey", "$originalJson", "$mutatedJson"] {
            assert!(!failure_log.contains(private));
        }
    }
}


#[cfg(test)]
mod retained_directory_identity_tests {
    use super::CONTENTS;

    fn section<'a>(source: &'a str, start: &str, end: &str) -> &'a str {
        source.split_once(start).unwrap().1.split_once(end).unwrap().0
    }

    #[test]
    fn bounded_header_is_retained_only_within_one_workspace() {
        let frame = section(CONTENTS, "private fun KnowledgeHierarchyBrowserFrame(", "internal fun KnowledgeHierarchyActionDialog(");
        assert!(frame.contains(r#"val headerKey = remember(workspace) { arrayListOf("archive-identity", workspace) }"#));
        assert!(frame.contains("item(key = headerKey)"));
        assert!(frame.contains("routeKey = route.id,"));
        assert!(frame.contains("key(workspace, parentId) { rememberCoroutineScope() }"));
        assert!(frame.contains("key(workspace, parentId) { rememberLazyListState() }"));
        assert!(frame.contains("key(workspace, parentId) {\n                            KnowledgeHierarchyActions("));
        let bridge = section(CONTENTS, "private fun KnowledgeAnimatedIdentityRow(", "internal fun KnowledgeHierarchyBrowser(");
        assert!(!bridge.contains("onReset"));
        assert!(bridge.contains("(view.tag as KnowledgeIdentityHost).release()"));
        let host = section(CONTENTS, "private class KnowledgeIdentityHost(", "private fun knowledgeIdentityPlatformView(");
        assert!(host.contains("surface.onIdentityPosted = null"));
        assert!(host.contains("surface.releaseIdentity()"));
        let release = section(CONTENTS, "    fun releaseIdentity()", "    private fun prepareText(");
        assert!(release.contains("model = null"));
        assert!(release.contains("preparedText = null"));
        assert!(release.contains("clearPostedFrame()"));
        assert!(release.contains("visibility = INVISIBLE"));
        assert!(release.contains("holder.removeCallback(this)"));
    }

    #[test]
    fn transparent_title_pixels_belong_only_to_the_top_surface() {
        let generated = super::render(super::PATH, CONTENTS).unwrap();
        let surface = section(&generated, "private class KnowledgeIdentitySurface(", "private class KnowledgeIdentityHost(");
        let init = section(surface, "    init {", "    fun update(next: KnowledgeIdentityModel)");
        assert!(init.contains("setZOrderOnTop(true)"));
        assert!(init.contains("holder.setFormat(android.graphics.PixelFormat.TRANSLUCENT)"));
        assert!(init.contains("background = null"));
        assert!(!surface.contains("setBackgroundColor("));
        let paint = section(surface, "    private fun renderSurface(): Boolean", "    private fun drawGlyph(");
        let clear = paint.find("canvas.drawColor(android.graphics.Color.TRANSPARENT, android.graphics.PorterDuff.Mode.CLEAR)").unwrap();
        assert!(clear < paint.find("drawGlyph(canvas, current)").unwrap());
        assert!(clear < paint.find("prepared.title.draw(canvas)").unwrap());
        assert!(clear < paint.find("prepared.subtitle.draw(canvas)").unwrap());
    }

    #[test]
    fn paint_and_shaping_cache_only_exact_current_content_and_geometry() {
        let surface = section(CONTENTS, "private class KnowledgeIdentitySurface(", "private class KnowledgeIdentityHost(");
        assert!(surface.contains("TextSpec(current, width, metrics.density, metrics.scaledDensity,"));
        assert!(surface.contains("preparedText?.let { if (it.spec == spec) return it }"));
        assert!(surface.contains("prepareText(next, width).desiredHeight != previousText.desiredHeight"));
        assert!(surface.contains("surfaceCreated(holder: android.view.SurfaceHolder) = clearPostedFrame()"));
        assert!(surface.contains("surfaceDestroyed(holder: android.view.SurfaceHolder) = clearPostedFrame()"));
        assert!(surface.contains("PostedFrame(prepared, height, buffer.width(), buffer.height(), surfaceFormat)"));
        let reuse = surface.find("if (postedFrame == frame) return true").unwrap();
        let draw = surface.find("holder.lockCanvas()").unwrap();
        assert!(reuse < draw);
        assert!(surface.contains(".setIncludePad(false).setMaxLines(2)"));
        assert!(surface.contains(".setIncludePad(false).setMaxLines(1)"));
    }

    #[test]
    fn independent_layouts_remain_metric_style_text_and_privacy_exact() {
        let prepare = section(CONTENTS, "    private fun prepareText(", "    fun hasPostedCurrentIdentity()");
        let metrics = section(prepare, "val previous = preparedText?.takeIf", "val before = ");
        for key in ["width", "density", "scaledDensity", "locales"] {
            assert!(metrics.contains(&format!("it.spec.{key} == spec.{key}")));
        }
        let title = section(prepare, "val title = if (", ") previous.title else {");
        for key in ["routeKey", "title", "titleColor", "titleSizeSp"] {
            assert!(title.contains(&format!("before.{key} == current.{key}")));
        }
        let count = section(prepare, "val subtitle = if (", ") previous.subtitle else {");
        for key in ["itemCount", "subtitleColor", "labelSizeSp"] {
            assert!(count.contains(&format!("before.{key} == current.{key}")));
        }
        assert!(prepare.contains("return PreparedText(spec, title, subtitle)"));
    }

    #[test]
    fn only_root_layout_can_survive_a_route_switch_and_it_is_never_a_post_receipt() {
        let surface = section(CONTENTS, "private class KnowledgeIdentitySurface(", "private class KnowledgeIdentityHost(");
        let prepare = section(surface, "    private fun prepareText(", "    fun hasPostedCurrentIdentity()");
        let active = prepare.find("if (it.spec == spec) return it").unwrap();
        let root = prepare.find("if (current.routeKey == null) rootShaping?.let").unwrap();
        let exact = prepare.find("cached.text.spec == spec && cached.config == resources.configuration").unwrap();
        let promote = prepare.find("preparedText = cached.text").unwrap();
        let miss = prepare.find("val textWidth = ").unwrap();
        assert!(active < root && root < exact && exact < promote && promote < miss);
        assert!(prepare.contains("if (current.routeKey == null) {\n                rootShaping = RootShaping(android.content.res.Configuration(resources.configuration), it)"));
        assert!(!prepare.contains("postedFrame") && !prepare.contains("contentDescription"));
        assert!(section(surface, "override fun onConfigurationChanged(", "fun releaseIdentity(").contains("rootShaping = null"));
        assert!(section(surface, "fun releaseIdentity(", "private fun prepareText(").contains("rootShaping = null"));
    }

    #[test]
    fn publishing_new_identity_never_acknowledges_a_failed_post() {
        let update = section(CONTENTS, "    fun update(next: KnowledgeIdentityModel)", "    override fun onMeasure(");
        assert!(update.contains("if (!renderSurface() && postedFrame != null)"));
        assert!(update.contains("clearPostedFrame()"));
        assert!(update.contains("visibility = INVISIBLE\n            visibility = VISIBLE"));
        assert!(!update.contains("postOnAnimation("));
        let paint = section(CONTENTS, "    private fun renderSurface(): Boolean", "    private fun drawGlyph(");
        let unlock = paint.find("holder.unlockCanvasAndPost(canvas)").unwrap();
        let recover = paint.find("catch (_: RuntimeException)").unwrap();
        let acknowledge = paint.find("postedFrame = frame").unwrap();
        let describe = paint.find("contentDescription = current.title").unwrap();
        let notify = paint.find("onIdentityPosted?.invoke()").unwrap();
        assert!(unlock < recover && recover < acknowledge && acknowledge < describe && describe < notify);
        assert!(paint[recover..acknowledge].contains("return false"));
    }

    #[test]
    fn delayed_motion_cannot_restart_after_deactivation_release_or_rebind() {
        let motion = section(CONTENTS, "private class KnowledgeDirectoryMotion(", "private data class KnowledgeIdentityModel(");
        let bind = section(motion, "    fun bind(", "    fun release(");
        let ticket = bind.find("val ticket = ++generation").unwrap();
        let start = bind.find("val start = {").unwrap();
        let stale = bind.find("boundView === view && boundActive && generation == ticket").unwrap();
        assert!(ticket < start && start < stale && stale < bind.find(".translationX(0f)").unwrap());
        assert!(bind.find("cancelPendingStart()").unwrap() < bind.find("boundView = view").unwrap());
        let listener = section(bind, "override fun onLayoutChange(", "pendingStart = listener");
        assert!(listener.contains("if (pendingStart !== this || changed.width <= 0) return"));
        assert!(listener.find("cancelPendingStart()").unwrap() < listener.find("start()").unwrap());
        let release = section(motion, "    fun release(", "    override fun toString()");
        assert!(release.find("cancelPendingStart()").unwrap() < release.find("boundView = null").unwrap());
        assert!(motion.contains("boundView?.removeOnLayoutChangeListener(listener)"));
        assert!(motion.contains("private const val SETTLE_MILLIS = 240L"));
    }

    #[test]
    fn only_geometry_is_reused_and_rebinding_still_requires_an_exact_post() {
        let draw = section(CONTENTS, "    private fun drawGlyph(", "private class KnowledgeIdentityHost(");
        let build = section(draw, "if (glyphMark != current.mark || glyphDark != current.dark)", "val side =");
        assert!(build.contains("ArchiveDrawing(current.mark, current.dark)"));
        assert!(!build.contains("current.title") && !build.contains("current.routeKey"));
        assert!(draw.contains("glyph?.draw(canvas, side, (height - side) / 2f)"));
        let bind = section(CONTENTS, "    private fun bindPostedMotion()", "    fun release()");
        assert!(bind.find("motion.isBoundTo(view, active)").unwrap() < bind.find("view.hasPostedCurrentIdentity()").unwrap());
        let motion = section(CONTENTS, "private class KnowledgeDirectoryMotion(", "private data class KnowledgeIdentityModel(");
        assert!(motion.contains("boundView === view && boundActive == active"));
        assert!(motion.contains("if (isBoundTo(view, active)) return"));
    }

    #[test]
    fn active_motion_waits_for_exact_identity_post_even_after_initial_layout() {
        let surface = section(CONTENTS, "private class KnowledgeIdentitySurface(", "private class KnowledgeIdentityHost(");
        let ready = section(surface, "    fun hasPostedCurrentIdentity()", "    private fun clearPostedFrame()");
        assert!(ready.contains("val current = model ?: return false"));
        assert!(ready.contains("return holder.surface.isValid && postedFrame?.text?.spec?.model == current"));
        let changed = section(surface, "    override fun surfaceChanged(", "    override fun surfaceDestroyed(");
        assert!(changed.contains("renderSurface()"));

        let host = section(CONTENTS, "private class KnowledgeIdentityHost(", "private fun knowledgeIdentityPlatformView(");
        assert!(host.contains("surface.onIdentityPosted = ::bindPostedMotion"));
        let update = section(host, "    fun update(next: KnowledgeIdentityModel,", "    private fun bindPostedMotion()");
        let cancel = update.find("motion?.release(surface)").unwrap();
        let latest = update.find("motionActive = active").unwrap();
        let refresh = update.find("surface.update(next)").unwrap();
        assert!(cancel < latest && latest < refresh);
        assert!(update[refresh..].contains("bindPostedMotion()"));
        let bind = section(host, "    private fun bindPostedMotion()", "    fun release()");
        let wait = bind.find("if (active && !view.hasPostedCurrentIdentity()) return").unwrap();
        let animate = bind.find("motion.bind(view, active)").unwrap();
        assert!(wait < animate);
        assert_eq!(CONTENTS.matches("motion.bind(view, active)").count(), 1);
    }
}


#[cfg(test)]
mod pdf_preview_storage_tests {
    use super::{render, CONTENTS, PATH};

    #[test]
    fn preview_opens_then_unlinks_before_the_only_payload_write() {
        let generated = render(PATH, CONTENTS).unwrap();
        let body = generated.split_once("private fun openGeneratedWordPdf(").unwrap().1
            .split_once("@Composable").unwrap().0;
        let mut last = 0;
        for step in [
            "createTempFile(", "MODE_READ_ONLY)", "MODE_WRITE_ONLY)", "AutoCloseOutputStream(output).use",
            "check(temporary.delete())", "linked = false", "writer.write(bytes)",
            "PdfRenderer(descriptor)", "descriptor.close()", "if (linked) temporary.delete()",
        ] {
            last += body[last..].find(step).unwrap_or_else(|| panic!("missing or reordered: {step}")) + step.len();
        }
        assert_eq!(body.matches("write(bytes)").count(), 1);
        assert!(!body.contains("temporary.outputStream()"));
        assert!(!body.contains("MODE_CREATE") && !body.contains("MODE_TRUNCATE"));
    }
}

#[cfg(test)]
mod directory_drag_preview_contract_tests {
    use super::CONTENTS;

    #[test]
    fn navigation_only_reuses_exact_live_scope() {
        let browser = super::HIERARCHY_BROWSER;
        assert!(browser.contains("liveData === appData && liveIndex === renderedIndex && renderedScope != null"));
        assert!(browser.contains("renderedScope.workspaceKey == liveWorkspace && renderedScope.parentId == liveParent"));
        assert!(browser.contains("renderedInteractive == interactive) renderedScope"));
        assert!(browser.contains("liveIndex, liveWorkspace, liveParent, canInteract = interactive"));
        assert_eq!(CONTENTS.matches("freshScope(reuseRendered = true)").count(), 1);
        assert!(CONTENTS.contains("KnowledgeDirectoryOrderStore.commit(context, expected, { freshScope() }, proposed)"));
    }

    #[test]
    fn drag_scores_only_visible_rows_and_keeps_independent_scope_guards() {
        let update = CONTENTS
            .split_once("    fun updateDrag(pointerY: Float)")
            .unwrap().1
            .split_once("    fun autoScrollStep(")
            .unwrap().0;
        assert!(update.contains("expectedScope.isSameSnapshot(current)"));
        assert!(update.contains("listState.layoutInfo.visibleItemsInfo.filter"));
        assert!(update.contains("indexInPreview(") && update.contains("::indexInPreview"));
        assert!(update.contains("center > midpoint + hysteresisPx"));
        assert!(update.contains("center < midpoint - hysteresisPx"));
        assert!(update.contains(".minByOrNull { abs(center - (it.offset + it.size / 2f)) }"));
        assert!(!update.contains(".associate") && !update.contains(".withIndex"));
        assert!(CONTENTS.contains("mutableStateOf<List<String>?>(null, androidx.compose.runtime.referentialEqualityPolicy())"));
        assert!(CONTENTS.contains("mutableStateOf(normalIds, androidx.compose.runtime.referentialEqualityPolicy())"));
        assert!(!CONTENTS.contains("rememberUpdatedState(displayedIds)"));
        assert!(CONTENTS.contains("KnowledgeDirectoryDragSession.start(current, latestNormalIds, id)"));
        assert!(CONTENTS.contains("val proposed = visual.session.finish(current) ?: return"));
        assert!(CONTENTS.contains("expected.isSameSnapshot(current)"));
    }
}
