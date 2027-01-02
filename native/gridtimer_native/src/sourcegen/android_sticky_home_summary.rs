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
    trashMode: Boolean,
    onCreateNote: () -> Unit,
    onToggleTrash: () -> Unit,
    onManageFolders: () -> Unit
) {
    val palette = MaterialTheme.colorScheme
    val preview = if (trashMode) null else latestNote
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            DeskHeading(DeskMark.PAD, if (trashMode) "便签回收站" else "便签",
                Modifier.weight(1f).padding(vertical = 6.dp))
            if (preview != null) {
                val tap = rememberHapticPerformer()
                androidx.compose.material3.TextButton(onClick = { tap(); onOpenNote(preview) }) {
                    Text("最近便签", color = palette.tertiary)
                }
            }
        }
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
    }
}
"###;
