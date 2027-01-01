// 3.0.3.152 - 重排知识首页封面、最近编辑书签与五个常用入口。
//! Merge the document workspace heading and summary into one adaptive panel.
//! This runs with the existing note-summary pass, before UI localization.

const SCREEN: &str = "com/ofairyo/gridtimer/ui/NoteStudioSheet.kt";

pub fn render(path: &str, source: &str) -> Result<String, String> {
    if path != SCREEN {
        return Ok(source.to_owned());
    }
    // The helper has exactly one call and one declaration in the original screen.
    // A future extra caller must be reconciled instead of silently losing its UI.
    if source.matches("FlowusWorkspaceHeader(").count() != 2 {
        return Err("unexpected document workspace header usage".into());
    }
    let mut result = source.to_owned();
    replace_once(&mut result, HEADER_ITEM, "")?;
    replace_once(
        &mut result,
        "                noteCount = notebookDocuments.size,\n",
        "                noteCount = notebookDocuments.size,\n                visibleCount = if (trashMode) filteredTrashedNotes.size else filteredActiveNotes.size,\n                onOpenRecent = onOpenNote,\n",
    )?;
    replace_once(&mut result, OLD_SUMMARY, COMPACT_SUMMARY)?;
    remove_unused_header(&mut result)?;
    for import in [
        "androidx.compose.foundation.layout.heightIn",
        "androidx.compose.foundation.selection.selectable",
        "androidx.compose.material.icons.rounded.Search",
        "androidx.compose.ui.draw.drawWithCache",
        "androidx.compose.ui.semantics.stateDescription",
        "androidx.compose.material3.Text as DocumentText",
        "com.ofairyo.gridtimer.i18n.localizedUiText",
        "androidx.compose.material.icons.automirrored.rounded.KeyboardArrowRight",
        "androidx.compose.ui.platform.testTag",
        "androidx.compose.ui.semantics.contentDescription",
        "androidx.compose.ui.semantics.semantics",
    ] {
        let statement = format!("import {import}\n");
        if !result.contains(&statement) {
            replace_once(
                &mut result,
                "package com.ofairyo.gridtimer.ui\n",
                &format!("package com.ofairyo.gridtimer.ui\n{statement}"),
            )?;
        }
    }
    Ok(result)
}

fn replace_once(source: &mut String, before: &str, after: &str) -> Result<(), String> {
    if source.matches(before).count() != 1 {
        return Err(format!(
            "compact knowledge header anchor is missing or duplicated: {}",
            before.lines().find(|line| !line.is_empty()).unwrap_or("")
        ));
    }
    *source = source.replacen(before, after, 1);
    Ok(())
}

fn remove_unused_header(source: &mut String) -> Result<(), String> {
    let start = "@Composable\nprivate fun FlowusWorkspaceHeader(";
    let end = "@Composable\nprivate fun FlowusPropertyBadge(";
    if source.matches(start).count() != 1 || source.matches(end).count() != 1 {
        return Err("compact knowledge header helper boundaries changed".into());
    }
    let from = source
        .find(start)
        .ok_or("missing workspace header helper")?;
    let to = source[from..]
        .find(end)
        .map(|offset| from + offset)
        .ok_or("missing property badge helper")?;
    source.replace_range(from..to, "");
    Ok(())
}

const HEADER_ITEM: &str = r####"        item {
            FlowusWorkspaceHeader(
                title = if (trashMode) "回收站" else "文档",
                subtitle = if (trashMode) "已删除页面" else "本地知识页",
                pageCount = if (trashMode) filteredTrashedNotes.size else filteredActiveNotes.size,
                accent = accent
            )
        }

"####;

const OLD_SUMMARY: &str = r####"@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun NoteSummaryCard(
    accent: Color,
    noteCount: Int,
    trashCount: Int,
    folderCount: Int,
    pinnedCount: Int,
    pendingChecklistCount: Int,
    imageNoteCount: Int,
    latestNote: NoteEntry?,
    now: Long,
    trashMode: Boolean,
    onCreateNote: () -> Unit,
    onToggleTrash: () -> Unit,
    onManageFolders: () -> Unit
) {
    FlowusPanel(accent = accent) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    Text(
                        text = if (trashMode) "先恢复，再清理" else "页面先成形，再沉淀",
                        style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold)
                    )
                    Text(
                        text = latestNote?.let { "${noteUpdatedLabel(it, now)}。${it.previewBody()}" }
                            ?: if (trashMode) "恢复后回到文档库。" else "便签可转为知识页。",
                        style = MaterialTheme.typography.bodyMedium.copy(
                            color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.72f)
                        )
                    )
                }
                Spacer(modifier = Modifier.width(12.dp))
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    FlowusIconAction("新建页面", Icons.Rounded.Add, accent, onClick = onCreateNote)
                    FlowusIconAction(
                        if (trashMode) "回到文档" else "回收站",
                        if (trashMode) Icons.Rounded.FolderOpen else Icons.Rounded.RestoreFromTrash,
                        MaterialTheme.colorScheme.secondary,
                        onClick = onToggleTrash
                    )
                }
            }
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                FlowusPropertyBadge(label = "页面 $noteCount", accent = accent)
                FlowusPropertyBadge(label = "置顶 $pinnedCount", accent = accentFor("amber"))
                FlowusPropertyBadge(label = "任务块 $pendingChecklistCount", accent = accentFor("green"))
                FlowusPropertyBadge(label = "图片 $imageNoteCount", accent = accentFor("teal"))
                FlowusPropertyBadge(label = "文档库 $folderCount", accent = MaterialTheme.colorScheme.secondary)
                FlowusPropertyBadge(label = "回收站 $trashCount", accent = MaterialTheme.colorScheme.primary)
            }
            FlowusIconAction("管理文档库", Icons.Rounded.Folder, accent, onClick = onManageFolders)
        }
    }
}

"####;

const COMPACT_SUMMARY: &str = r####"@OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class)
@Composable
private fun NoteSummaryCard(
    noteCount: Int,
    visibleCount: Int,
    onOpenRecent: (NoteEntry) -> Unit,
    trashCount: Int,
    latestNote: NoteEntry?,
    now: Long,
    trashMode: Boolean,
    onCreateNote: (NoteDraftPreset) -> Unit,
    onToggleTrash: () -> Unit,
    onManageFolders: () -> Unit,
    onOpenCanvas: () -> Unit,
    onOpenLinks: () -> Unit,
    onAskKnowledge: () -> Unit
) {
    val archive = knowledgeArchivePalette()
    val total = if (trashMode) trashCount else noteCount
    val pages = localizedUiText("页")
    val trash = localizedUiText("回收站")
    val back = localizedUiText("回到文档")
    val workspace = LocalNoteMediaWorkspaceKey.current
    Column(Modifier.fillMaxWidth().testTag("knowledge_compact_header")) {
        Row(Modifier.fillMaxWidth().notebookCover(archive, joined = !trashMode)
            .padding(start = 25.dp, end = 10.dp, top = 9.dp, bottom = 9.dp),
            verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(if (trashMode) trash else "知识", style = MaterialTheme.typography.titleLarge,
                    fontWeight = FontWeight.SemiBold, color = archive.foil)
                Text(if (visibleCount == total) "$total $pages" else "$visibleCount / $total $pages",
                    style = MaterialTheme.typography.labelMedium, color = archive.foil.copy(alpha = 0.86f))
            }
            if (trashMode) {
                androidx.compose.material3.TextButton(onClick = onToggleTrash,
                    modifier = Modifier.heightIn(min = 48.dp).testTag("knowledge_header_trash")) {
                    Icon(Icons.AutoMirrored.Rounded.ArrowBack, contentDescription = null, tint = archive.foil)
                    Text(back, color = archive.foil)
                }
            } else {
                androidx.compose.material3.IconButton(onClick = onToggleTrash,
                    modifier = Modifier.size(48.dp).testTag("knowledge_header_trash")) {
                    Icon(Icons.Rounded.RestoreFromTrash, contentDescription = "$trash $trashCount",
                        tint = archive.foil, modifier = Modifier.size(21.dp))
                }
                Spacer(Modifier.width(4.dp))
                val touch = remember { MutableInteractionSource() }
                val down by touch.collectIsPressedAsState()
                val tap = rememberHapticPerformer()
                Box(Modifier.heightIn(min = 48.dp).testTag("knowledge_header_create")
                    .clickable(interactionSource = touch, indication = null,
                        role = androidx.compose.ui.semantics.Role.Button) { tap(); onCreateNote(NoteDraftPreset.BLANK) },
                    contentAlignment = Alignment.Center) {
                    Box(Modifier.padding(top = 2.dp).background(Color(0xFFA99F83), RoundedCornerShape(9.dp))) {
                        Row(Modifier.graphicsLayer { translationY = if (down) 0f else -2.dp.toPx() }
                            .background(archive.foil, RoundedCornerShape(9.dp))
                            .padding(horizontal = 12.dp, vertical = 10.dp),
                            verticalAlignment = Alignment.CenterVertically) {
                            Icon(Icons.Rounded.Add, contentDescription = null, tint = archive.binding, modifier = Modifier.size(18.dp))
                            Spacer(Modifier.width(4.dp))
                            Text("新建页面", fontWeight = FontWeight.SemiBold,
                                style = MaterialTheme.typography.labelLarge, color = archive.binding)
                        }
                    }
                }
            }
        }
        if (!trashMode) {
            Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(bottomStart = 13.dp, bottomEnd = 13.dp))
                .background(archive.paper)) {
                latestNote?.let { note ->
                    androidx.compose.runtime.key(workspace, note.id) {
                        Row(Modifier.fillMaxWidth().heightIn(min = 62.dp)
                            .testTag("knowledge_header_recent")
                            .clickable(role = androidx.compose.ui.semantics.Role.Button) { onOpenRecent(note) }
                            .padding(start = 20.dp, end = 12.dp),
                            verticalAlignment = Alignment.CenterVertically) {
                            BookmarkTail(archive.ribbon, Modifier.align(Alignment.Top))
                            Spacer(Modifier.width(12.dp))
                            Column(Modifier.weight(1f).padding(vertical = 9.dp)) {
                                Text(localizedUiText("最近编辑") + "  ·  " + noteUpdatedLabel(note, now),
                                    style = MaterialTheme.typography.labelSmall, color = archive.muted)
                                DocumentText(if (note.encryption != null) localizedUiText("已加密笔记") else note.displayTitle(), maxLines = 2, overflow = TextOverflow.Ellipsis,
                                    style = MaterialTheme.typography.titleMedium,
                                    fontWeight = FontWeight.SemiBold, color = archive.ink)
                            }
                            Icon(Icons.AutoMirrored.Rounded.KeyboardArrowRight, contentDescription = null,
                                modifier = Modifier.size(20.dp), tint = archive.muted)
                        }
                    }
                    androidx.compose.material3.HorizontalDivider(Modifier.padding(horizontal = 14.dp), color = archive.edge)
                }
                Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp, vertical = 3.dp)
                    .semantics { testTagsAsResourceId = true }) {
                    val directory = localizedUiText("页面与文件夹")
                    val links = localizedUiText("关联与检索")
                    ShelfTool("目录", ArchiveMark.FOLDER, Modifier.weight(1f).testTag("knowledge_header_folders")
                        .semantics { contentDescription = directory }, onManageFolders)
                    ShelfTool("画布", ArchiveMark.CANVAS, Modifier.weight(1f), onOpenCanvas)
                    ShelfTool("关联", ArchiveMark.LINKS, Modifier.weight(1f).testTag("knowledge_open_navigation")
                        .semantics { contentDescription = links }, onOpenLinks)
                    ShelfTool("AI 对话", ArchiveMark.CHAT, Modifier.weight(1f).testTag("knowledge_start_ai_chat"), onAskKnowledge)
                    Box(Modifier.weight(1f)) {
                        var choosing by remember(workspace) { mutableStateOf(false) }
                        ShelfTool("模板", ArchiveMark.TEMPLATES, Modifier.fillMaxWidth()) { choosing = true }
                        androidx.compose.material3.DropdownMenu(expanded = choosing, onDismissRequest = { choosing = false }) {
                            fun create(preset: NoteDraftPreset) {
                                choosing = false
                                onCreateNote(preset)
                            }
                            androidx.compose.material3.DropdownMenuItem(text = { Text("结构页") }, onClick = { create(NoteDraftPreset.STRUCTURED) })
                            androidx.compose.material3.DropdownMenuItem(text = { Text("项目页") }, onClick = { create(NoteDraftPreset.CHECKLIST) })
                            androidx.compose.material3.DropdownMenuItem(text = { Text("会议页") }, onClick = { create(NoteDraftPreset.MEETING) })
                            androidx.compose.material3.DropdownMenuItem(text = { Text("复盘页") }, onClick = { create(NoteDraftPreset.REVIEW) })
                            androidx.compose.material3.DropdownMenuItem(text = { Text("空白页") }, onClick = { create(NoteDraftPreset.BLANK) })
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun BookmarkTail(color: Color, modifier: Modifier) {
    Spacer(modifier.size(width = 13.dp, height = 30.dp).drawWithCache {
        val cut = androidx.compose.ui.graphics.Path().apply {
            moveTo(0f, 0f); lineTo(size.width, 0f); lineTo(size.width, size.height)
            lineTo(size.width / 2, size.height * 0.79f); lineTo(0f, size.height); close()
        }
        onDrawBehind {
            drawPath(cut, color)
            drawRect(Color.Black.copy(alpha = 0.16f), size = androidx.compose.ui.geometry.Size(size.width, 2.dp.toPx()))
        }
    })
}

@Composable
private fun ShelfTool(label: String, mark: ArchiveMark, modifier: Modifier, onClick: () -> Unit) {
    Column(modifier.clip(RoundedCornerShape(9.dp))
        .clickable(role = androidx.compose.ui.semantics.Role.Button, onClick = onClick)
        .heightIn(min = 62.dp).padding(vertical = 6.dp),
        verticalArrangement = Arrangement.spacedBy(3.dp, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally) {
        KnowledgeObjectGlyph(mark, Modifier.size(30.dp))
        Text(label, style = MaterialTheme.typography.labelMedium, color = knowledgeArchivePalette().ink,
            textAlign = androidx.compose.ui.text.style.TextAlign.Center)
    }
}

@Composable
private fun ArchiveSearch(query: String, trash: Boolean, onChange: (String) -> Unit) {
    val archive = knowledgeArchivePalette()
    val clear = localizedUiText("清空搜索")
    androidx.compose.material3.OutlinedTextField(
        value = query, onValueChange = { onChange(boundedPlainField(query, it, 64)) },
        singleLine = true, modifier = Modifier.fillMaxWidth(), shape = RoundedCornerShape(12.dp),
        leadingIcon = { Icon(Icons.Rounded.Search, contentDescription = null, tint = archive.muted) },
        trailingIcon = {
            if (query.isNotEmpty()) {
                androidx.compose.material3.IconButton(onClick = { onChange("") }) {
                    Icon(Icons.Rounded.Close, contentDescription = clear, tint = archive.muted)
                }
            }
        },
        placeholder = { Text(if (trash) "搜索文档回收站" else "搜索标题、正文或文档库",
            style = MaterialTheme.typography.bodyMedium, color = archive.muted) },
        colors = androidx.compose.material3.OutlinedTextFieldDefaults.colors(
            focusedTextColor = archive.ink, unfocusedTextColor = archive.ink, cursorColor = archive.action,
            focusedContainerColor = archive.paper, unfocusedContainerColor = archive.paper,
            focusedBorderColor = archive.action, unfocusedBorderColor = archive.edge)
    )
}

"####;

#[cfg(test)]
mod tests {
    use super::*;

    fn base_screen() -> &'static str {
        crate::kotlin_sources::SOURCES
            .iter()
            .find(|source| source.path == SCREEN)
            .expect("real NoteStudioSheet template")
            .contents
    }

    #[test]
    fn refuses_missing_duplicate_or_unreconciled_template_anchors() {
        let original = base_screen();
        assert!(render(SCREEN, original).is_ok());
        assert!(render(SCREEN, &original.replacen(HEADER_ITEM, "", 1)).is_err());
        assert!(render(SCREEN, &format!("{original}{HEADER_ITEM}")).is_err());
        assert!(render(
            SCREEN,
            &format!("{original}\nFlowusWorkspaceHeader(title = extraTitle)\n")
        )
        .is_err());

        let summary_call = "                noteCount = notebookDocuments.size,\n";
        assert!(render(SCREEN, &original.replacen(summary_call, "", 1)).is_err());
        assert!(render(SCREEN, &format!("{original}{summary_call}")).is_err());
    }

    #[test]
    fn refuses_ambiguous_helper_removal_boundaries() {
        let original = base_screen();
        let start = "@Composable\nprivate fun FlowusWorkspaceHeader(";
        let end = "@Composable\nprivate fun FlowusPropertyBadge(";
        // Keep the same helper usage count: the removal boundary itself must fail closed.
        assert!(render(
            SCREEN,
            &original.replacen(
                start,
                "@Composable /* moved */\nprivate fun FlowusWorkspaceHeader(",
                1
            )
        )
        .is_err());
        assert!(render(
            SCREEN,
            &original.replacen(end, "private fun FlowusPropertyBadge(", 1)
        )
        .is_err());
        assert!(render(SCREEN, &format!("{original}{end}")).is_err());
    }
}
