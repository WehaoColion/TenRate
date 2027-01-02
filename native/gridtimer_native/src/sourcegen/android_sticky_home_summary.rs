// 3.0.3.153 - 最近便签用撕线和折角，预览隐藏加密内容。
// v3.0.3.146 - Open the visible note from the summary, outside trash only.
// v3.0.2.3 - Keep the latest sticky-note preview bounded and its actions stable.
// Rust owns this Android Compose UI source transformation; no generated Kotlin is committed.

const PATH: &str = "com/ofairyo/gridtimer/ui/NoteStudioSheet.kt";
const BEGIN: &str = "private fun StickyNoteSummaryCard(\n";
const END: &str = "\n@OptIn(ExperimentalLayoutApi::class)\n@Composable\nprivate fun StickyNotePresetRow(";

pub fn render(path: &str, source: &str) -> Result<String, String> {
    if path != PATH {
        return Ok(source.to_owned());
    }
    let from = source.find(BEGIN)
        .ok_or_else(|| "sticky summary: card declaration not found".to_string())?;
    if source[from + BEGIN.len()..].contains(BEGIN) {
        return Err("sticky summary: ambiguous card declaration".into());
    }
    let to = source[from..].find(END).map(|offset| from + offset)
        .ok_or_else(|| "sticky summary: following preset-row anchor not found".to_string())?;
    let original = &source[from..to];
    if !original.contains("text = latestNote?.let {") ||
        !original.contains("verticalAlignment = Alignment.CenterVertically") ||
        !original.contains("onClick = onManageFolders") {
        return Err("sticky summary: expected original card layout changed".into());
    }
    let mut result = String::with_capacity(source.len());
    result.push_str(&source[..from]);
    result.push_str(CARD);
    result.push_str(&source[to..]);
    Ok(result)
}

const CARD: &str = r###"private fun StickyNoteSummaryCard(
    accent: Color,
    latestNote: NoteEntry?,
    onOpenNote: (NoteEntry) -> Unit,
    now: Long,
    trashMode: Boolean,
    onCreateNote: () -> Unit,
    onToggleTrash: () -> Unit,
    onManageFolders: () -> Unit
) {
    val palette = MaterialTheme.colorScheme
    val preview = if (trashMode) null else latestNote
    Column(Modifier.fillMaxWidth()) {
        FlowRow(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(7.dp),
            verticalArrangement = Arrangement.spacedBy(4.dp)
        ) {
            if (!trashMode) {
                CapsuleAction(
                    text = "新建", icon = Icons.Rounded.Add, accent = palette.onTertiary,
                    containerColor = palette.tertiary, borderColor = palette.tertiary,
                    onClick = onCreateNote
                )
            }
            CapsuleAction(
                text = "文件夹", icon = Icons.Rounded.Folder,
                accent = palette.onSurfaceVariant, onClick = onManageFolders
            )
            CapsuleAction(
                text = if (trashMode) "回到便签" else "回收站",
                icon = if (trashMode) Icons.Rounded.FolderOpen else Icons.Rounded.RestoreFromTrash,
                accent = if (trashMode) accent else palette.onSurfaceVariant,
                onClick = onToggleTrash
            )
        }
        if (preview != null) {
            val concealed = preview.encryption != null
            val title = if (concealed) localizedUiText("已加密便签") else preview.displayTitle()
            val body = if (concealed) "" else preview.previewBody()
            val tap = rememberHapticPerformer()
            Spacer(Modifier.height(12.dp))
            Surface(
                shape = RoundedCornerShape(9.dp),
                color = palette.tertiaryContainer,
                contentColor = palette.onSurface
            ) {
                Column(
                    Modifier.fillMaxWidth()
                        .clickable(onClickLabel = localizedUiText("打开最近便签"),
                            role = androidx.compose.ui.semantics.Role.Button) { tap(); onOpenNote(preview) }
                        .paperEdge(accent)
                        .memoCorner(accent.copy(0.30f), palette.background, 18.dp)
                ) {
                    Row(
                        Modifier.fillMaxWidth().perforatedRule(accent.copy(0.32f))
                            .padding(horizontal = 15.dp, vertical = 9.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text("最近便签", modifier = Modifier.weight(1f),
                            color = accent, style = MaterialTheme.typography.labelLarge,
                            maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text(noteUpdatedLabel(preview, now), color = palette.onSurfaceVariant,
                            style = MaterialTheme.typography.labelSmall, maxLines = 1,
                            overflow = TextOverflow.Ellipsis)
                    }
                    Column(Modifier.padding(start = 15.dp, top = 10.dp, end = 23.dp, bottom = 14.dp),
                        verticalArrangement = Arrangement.spacedBy(3.dp)) {
                        DocumentText(title, maxLines = 2, overflow = TextOverflow.Ellipsis,
                            color = palette.onSurface, fontWeight = FontWeight.SemiBold,
                            style = MaterialTheme.typography.titleMedium)
                        if (body.isNotBlank() && body != title) {
                            DocumentText(body, maxLines = 2, overflow = TextOverflow.Ellipsis,
                                color = palette.onSurface.copy(0.78f), style = MaterialTheme.typography.bodyMedium)
                        }
                    }
                }
            }
        }
    }
}
"###;
