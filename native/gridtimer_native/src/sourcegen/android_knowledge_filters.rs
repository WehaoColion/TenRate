// 3.0.3.153 - 永久删除前核对当前回收站范围与每个已选条目。
// 3.0.3.152 - 筛选条件按需展开，结果与清除操作始终可见。
// v2.23.2 - Keep knowledge filters local, recover the full list, and show explicit scopes.
// UI, state, and JVM tests are authored in Rust and emitted by sourcegen.

const SCREEN: &str = "com/ofairyo/gridtimer/ui/NoteStudioSheet.kt";
const BRIDGE: &str = "com/ofairyo/gridtimer/core/NativeOptimizerBridge.kt";
pub const PATH: &str = "com/ofairyo/gridtimer/ui/KnowledgeFilterState.kt";
pub const TEST_PATH: &str = "com/ofairyo/gridtimer/ui/KnowledgeFilterStateTest.kt";

fn replace(source: &mut String, before: &str, after: &str) -> Result<(), String> {
    if source.matches(before).count() != 1 {
        return Err(format!("knowledge filter anchor is not unique: {before}"));
    }
    *source = source.replacen(before, after, 1);
    Ok(())
}

fn replace_range(source: &mut String, start: &str, end: &str, value: &str) -> Result<(), String> {
    let from = source
        .find(start)
        .ok_or_else(|| format!("missing knowledge filter start: {start}"))?;
    let to = source[from..]
        .find(end)
        .map(|offset| from + offset)
        .ok_or_else(|| format!("missing knowledge filter end: {end}"))?;
    source.replace_range(from..to, value);
    Ok(())
}

pub fn render(path: &str, source: &str) -> Result<String, String> {
    if path == BRIDGE {
        let mut bridge = source.to_owned();
        replace(
            &mut bridge,
            "internal object NativeOptimizerBridge {",
            r####"internal object NativeOptimizerBridge {
    // One bounded JNI call per knowledge-filter refresh, not one per note/filter.
    fun knowledgeQuickFilterCounts(flags: IntArray): IntArray? {
        if (!nativeAvailable) return null
        return runCatching { nativeKnowledgeQuickFilterCounts(flags) }.getOrNull()
            ?.takeIf { counts ->
                counts.size == 5 && counts[0] == flags.size &&
                    counts.all { it in 0..flags.size }
            }
    }

    @JvmStatic
    private external fun nativeKnowledgeQuickFilterCounts(flags: IntArray): IntArray
"####
        )?;
        return Ok(bridge);
    }
    if path != SCREEN {
        return Ok(source.to_owned());
    }
    let mut result = source.to_owned();
    let from = result
        .find("internal fun NoteStudioSheet(")
        .ok_or("missing knowledge studio")?;
    let to = result[from..]
        .find("internal fun StickyNoteStudioSheet(")
        .map(|offset| from + offset)
        .ok_or("missing sticky studio boundary")?;
    let mut studio = result[from..to].to_owned();
    replace(&mut studio, "    val context = LocalContext.current", "    val context = LocalContext.current\n    val workspaceKey = LocalNoteMediaWorkspaceKey.current")?;
    replace(&mut studio,
        "    var query by rememberSaveable { mutableStateOf(\"\") }",
        "    var savedKnowledgeFilters by rememberSaveable(workspaceKey, stateSaver = KnowledgeFilterStateSaver) {\n        mutableStateOf(KnowledgeFilterState(workspaceKey))\n    }\n    val knowledgeFilters = savedKnowledgeFilters.forWorkspace(workspaceKey)\n    val query = knowledgeFilters.query")?;
    replace(
        &mut studio,
        "    var trashMode by rememberSaveable { mutableStateOf(false) }",
        "    val trashMode = knowledgeFilters.trashMode",
    )?;
    replace(
        &mut studio,
        "    var quickFilter by rememberSaveable { mutableStateOf(NoteQuickFilter.ALL) }",
        "    val quickFilter = knowledgeFilters.quickFilter",
    )?;
    replace(&mut studio, "    var collectionView by rememberSaveable { mutableStateOf(NoteCollectionView.RECENT) }", "    val collectionView = knowledgeFilters.collectionView\n    val selectedSortMode = knowledgeFilters.effectiveSortMode(appData.notePreferences.sortMode)")?;
    replace(
        &mut studio,
        "    val latestActiveNote = remember(appData.notes) {\n        appData.activeNotebookDocuments().maxByOrNull(NoteEntry::updatedAtEpochMillis)\n    }",
        "    val latestActiveNote = remember(workspaceKey, appData.notes, trashMode) {\n        knowledgeFilters.recentDocument(appData)\n    }",
    )?;
    // Dialogs, editor selection, and filters must not leak from a previous account.
    studio = studio.replace(
        "by rememberSaveable {",
        "by rememberSaveable(workspaceKey) {",
    );
    studio = studio.replace("by remember {", "by remember(workspaceKey) {");
    replace(&mut studio,
        "    val selectedFolderId = appData.notePreferences.selectedFolderId?.takeIf { selectedId ->\n        appData.noteFolders.any { folder -> folder.id == selectedId }\n    }",
        "    val selectedFolderId = knowledgeFilters.resolvedFolderId(appData.noteFolders)")?;
    replace(&mut studio,
        "    val activeNotes = remember(appData.notes, appData.notePreferences, appData.noteFolders) {\n        appData.sortedActiveNotebookDocuments(selectedFolderId)\n    }",
        "    val activeNotes = remember(appData.notes, appData.notePreferences, appData.noteFolders, selectedFolderId, selectedSortMode) {\n        appData.copy(notePreferences = appData.notePreferences.copy(sortMode = selectedSortMode))\n            .sortedActiveNotebookDocuments(selectedFolderId)\n    }")?;
    replace_range(&mut studio, "    val quickFilterCounts = remember(activeNotes) {", "    val trashedNotes =", "    val collectionProjection = remember(workspaceKey, appData.notes, activeNotes, appData.noteFolders, knowledgeFilters) {\n        knowledgeFilters.collectionProjection(appData.notes, activeNotes, appData.noteFolders)\n    }\n    val quickFilterCounts = collectionProjection.quickCounts\n    val filterFolderCounts = collectionProjection.folderCounts\n")?;
    replace_range(&mut studio, "    val quickFilteredActiveNotes = remember(activeNotes, quickFilter) {", "    val activeSections =", "    val filteredActiveNotes = collectionProjection.visibleNotes\n")?;
    replace(&mut studio, "                    selectedFolderId = selectedFolderId,", "                    selectedFolderId = selectedFolderId,\n                    sortMode = selectedSortMode,")?;
    // Folder-manager totals remain unfiltered; only the selector uses candidate counts.
    replace(
        &mut studio,
        "                    folderCounts = folderCounts,",
        "                    folderCounts = filterFolderCounts,",
    )?;
    replace(&mut studio, "                    onQueryChange = { query = it },", "                    onQueryChange = { savedKnowledgeFilters = savedKnowledgeFilters.forWorkspace(workspaceKey).copy(query = it) },")?;
    replace(&mut studio, "                    onToggleTrash = { trashMode = !trashMode },", "                    onToggleTrash = {\n                        val current = savedKnowledgeFilters.forWorkspace(workspaceKey)\n                        savedKnowledgeFilters = current.copy(trashMode = !current.trashMode)\n                    },")?;
    replace(&mut studio, "                    onSelectQuickFilter = { quickFilter = it },", "                    onSelectQuickFilter = { candidate ->\n                        val current = savedKnowledgeFilters.forWorkspace(workspaceKey)\n                        savedKnowledgeFilters = current.selectQuickFilter(candidate, current.quickFilterCounts(appData.notes, appData.noteFolders))\n                    },")?;
    replace(&mut studio, "                    onSelectCollectionView = { collectionView = it },", "                    onSelectCollectionView = { savedKnowledgeFilters = savedKnowledgeFilters.forWorkspace(workspaceKey).copy(collectionView = it) },")?;
    replace(&mut studio, "                    onSelectFolder = viewModel::selectNoteFolder,", "                    onSelectFolder = { candidate ->\n                        val current = savedKnowledgeFilters.forWorkspace(workspaceKey)\n                        savedKnowledgeFilters = current.selectFolder(candidate, current.folderCounts(appData.notes, appData.noteFolders), appData.noteFolders)\n                    },")?;
    replace(&mut studio, "                    onSelectSortMode = viewModel::setNoteSortMode,", "                    onSelectSortMode = { candidate ->\n                        val current = savedKnowledgeFilters.forWorkspace(workspaceKey)\n                        val next = current.selectSortMode(candidate, appData.notePreferences.sortMode)\n                        if (next !== current) {\n                            savedKnowledgeFilters = next\n                            viewModel.setNoteSortMode(candidate, workspaceKey)\n                        }\n                    },\n                    onShowAll = { savedKnowledgeFilters = savedKnowledgeFilters.forWorkspace(workspaceKey).showAll() },")?;
    replace(&mut studio, "                        query = \"\"\n                        quickFilter = NoteQuickFilter.ALL\n                        trashMode = false", "                        savedKnowledgeFilters = savedKnowledgeFilters.forWorkspace(workspaceKey).copy(\n                            query = \"\", quickFilter = NoteQuickFilter.ALL, trashMode = false\n                        )")?;
    result.replace_range(from..to, &studio);

    // Sticky-note local UI state also clears when the account changes.
    let from = result
        .find("internal fun StickyNoteStudioSheet(")
        .ok_or("missing sticky studio")?;
    let to = result[from..]
        .find("internal fun NoteEntry.attachmentPreviewProjection(")
        .map(|offset| from + offset)
        .ok_or("missing sticky studio end")?;
    let mut sticky = result[from..to].to_owned();
    replace(&mut sticky, "    val context = LocalContext.current", "    val context = LocalContext.current\n    val workspaceKey = LocalNoteMediaWorkspaceKey.current")?;
    sticky = sticky.replace(
        "by rememberSaveable {",
        "by rememberSaveable(workspaceKey) {",
    );
    sticky = sticky.replace("by remember {", "by remember(workspaceKey) {");
    result.replace_range(from..to, &sticky);

    let from = result
        .find("private fun NoteCollectionContent(")
        .ok_or("missing knowledge collection")?;
    let to = result[from..]
        .find("private fun flowusPageBackground()")
        .map(|offset| from + offset)
        .ok_or("missing knowledge collection end")?;
    let mut collection = result[from..to].to_owned();
    replace(
        &mut collection,
        "    selectedFolderId: String?,",
        "    selectedFolderId: String?,\n    sortMode: NoteSortMode,",
    )?;
    replace(
        &mut collection,
        "    onSelectSortMode: (NoteSortMode) -> Unit,",
        "    onSelectSortMode: (NoteSortMode) -> Unit,\n    onShowAll: () -> Unit,",
    )?;
    replace(&mut collection, "                    sortMode = appData.notePreferences.sortMode,", "                    sortMode = sortMode,\n                    query = query,\n                    resultCount = filteredActiveNotes.size,\n                    totalCount = notebookDocuments.size,")?;
    replace(&mut collection, "                    onSelectSortMode = onSelectSortMode\n", "                    onSelectSortMode = onSelectSortMode,\n                    onShowAll = onShowAll\n")?;
    replace_range(
        &mut collection,
        "        if (!trashMode && filteredActiveNotes.isEmpty()) {",
        "        if (trashMode && filteredTrashedNotes.isEmpty()) {",
        EMPTY_STATE,
    )?;
    result.replace_range(from..to, &collection);

    replace_range(
        &mut result,
        "private fun NoteCollectionControls(",
        "private data class NoteCollectionViewOption(",
        CONTROLS,
    )?;
    replace(
        &mut result,
        "private fun noteMatchesQuery(",
        "internal fun noteMatchesQuery(",
    )?;
    Ok(result)
}

pub const CONTENTS: &str = r####"package com.ofairyo.gridtimer.ui

import androidx.compose.runtime.saveable.Saver
import com.ofairyo.gridtimer.core.NativeOptimizerBridge
import com.ofairyo.gridtimer.data.*
import java.util.IdentityHashMap

internal class KnowledgeCollectionProjection(
    val quickCounts: Map<NoteQuickFilter, Int>,
    val folderCounts: Map<String, Int>,
    val visibleNotes: List<NoteEntry>
)

// Per-projection only: remember the boolean, never keep derived document text.
private class KnowledgeFilterQueryPass(
    private val query: String,
    folders: List<NoteFolder>,
    private val matchesQuery: (String, NoteEntry, NoteFolder?) -> Boolean
) {
    private val firstFolders = HashMap<String, NoteFolder>()
    private val distinctLastFolders = HashMap<String, NoteFolder>()
    private val matchedByReference = IdentityHashMap<NoteEntry, Boolean>()

    init {
        for (folder in folders) {
            val first = firstFolders[folder.id]
            if (first == null) firstFolders[folder.id] = folder
            else if (first.name == folder.name) distinctLastFolders.remove(folder.id)
            else distinctLastFolders[folder.id] = folder
        }
    }

    fun matchesFirst(note: NoteEntry): Boolean = matches(note, quickCount = false)
    fun matchesLast(note: NoteEntry): Boolean = matches(note, quickCount = true)

    private fun matches(note: NoteEntry, quickCount: Boolean): Boolean {
        if (note.isEncryptionLocked()) return false
        val folderId = note.folderId
        if (quickCount && folderId != null) {
            // Counts historically used the last duplicate folder, while the
            // list uses the first. Only those differing names need a second
            // search; ordinary rows share an exact result by object identity.
            distinctLastFolders[folderId]?.let { return matchesQuery(query, note, it) }
        }
        return matchedByReference.getOrPut(note) { matchesQuery(query, note, folderId?.let(firstFolders::get)) }
    }
}

// A confirmation belongs to the exact rows that were presented. A refresh
// may replace a result without changing the count, or restore a note in place.
internal fun trashSelectionIsCurrent(
    requested: List<NoteEntry>,
    visible: List<NoteEntry>,
    batch: Boolean
): Boolean {
    val kind = requested.firstOrNull()?.kind ?: return false
    if (requested.any { it.kind != kind || it.deletedAtEpochMillis == null }) return false
    return if (batch) requested == visible else requested.size == 1 && requested[0] in visible
}

// View state never writes or removes documents. The workspace is part of the
// saved value as well as rememberSaveable's key, including process restoration.
internal data class KnowledgeFilterState(
    val workspaceKey: String,
    val query: String = "",
    val folderId: String? = null,
    val quickFilter: NoteQuickFilter = NoteQuickFilter.ALL,
    val trashMode: Boolean = false,
    val collectionView: NoteCollectionView = NoteCollectionView.RECENT,
    val sortMode: NoteSortMode? = null
) {
    fun forWorkspace(currentWorkspaceKey: String): KnowledgeFilterState =
        if (workspaceKey == currentWorkspaceKey) this else KnowledgeFilterState(currentWorkspaceKey)

    // The header covers the whole workspace even when the list is filtered.
    fun recentDocument(data: AppData): NoteEntry? =
        if (trashMode) null else data.activeNotebookDocuments().maxByOrNull(NoteEntry::updatedAtEpochMillis)

    fun resolvedFolderId(folders: List<NoteFolder>): String? =
        folderId?.takeIf { id -> folders.any { it.id == id } }

    fun effectiveSortMode(preference: NoteSortMode): NoteSortMode = sortMode ?: preference

    fun selectSortMode(candidate: NoteSortMode, preference: NoteSortMode): KnowledgeFilterState =
        if (effectiveSortMode(preference) == candidate) this else copy(sortMode = candidate)

    fun showAll(): KnowledgeFilterState = copy(
        query = "", folderId = null, quickFilter = NoteQuickFilter.ALL, trashMode = false
    )

    fun selectQuickFilter(candidate: NoteQuickFilter, counts: Map<NoteQuickFilter, Int>): KnowledgeFilterState {
        if (candidate == quickFilter) return this
        if (candidate != NoteQuickFilter.ALL && (counts[candidate] ?: 0) <= 0) return this
        return copy(quickFilter = candidate)
    }

    fun selectFolder(candidate: String?, counts: Map<String, Int>, folders: List<NoteFolder>): KnowledgeFilterState {
        if (candidate == folderId) return this
        if (candidate != null && (folders.none { it.id == candidate } || (counts[candidate] ?: 0) <= 0)) return this
        return copy(folderId = candidate)
    }

    fun collectionProjection(
        allNotes: List<NoteEntry>,
        sortedActiveNotes: List<NoteEntry>,
        folders: List<NoteFolder>,
        matchesQuery: (String, NoteEntry, NoteFolder?) -> Boolean = ::noteMatchesQuery
    ): KnowledgeCollectionProjection {
        val scope = resolvedFolderId(folders)
        // Match documentNoteQueryMatches: Kotlin blank queries return before JNI.
        val pass = if (query.isBlank()) null else KnowledgeFilterQueryPass(query, folders, matchesQuery)
        val matchesFirst: (NoteEntry) -> Boolean = { pass?.matchesFirst(it) ?: true }
        val matchesLast: (NoteEntry) -> Boolean = { pass?.matchesLast(it) ?: true }
        return KnowledgeCollectionProjection(
            quickCounts = countQuickFilters(allNotes, scope, matchesLast),
            folderCounts = countFolders(visibleDocuments(allNotes, null, matchesFirst)),
            visibleNotes = visibleDocuments(sortedActiveNotes, scope, matchesFirst)
        )
    }

    fun visibleDocuments(notes: List<NoteEntry>, folders: List<NoteFolder>): List<NoteEntry> =
        visibleDocuments(notes, resolvedFolderId(folders)) { note ->
            noteMatchesQuery(query, note, folders.firstOrNull { it.id == note.folderId })
        }

    private fun visibleDocuments(
        notes: List<NoteEntry>,
        scope: String?,
        matches: (NoteEntry) -> Boolean
    ): List<NoteEntry> = notes.filter { note ->
        !note.isDeleted() && note.kind == NoteEntryKind.DOCUMENT &&
            (scope == null || note.folderId == scope) && note.matchesQuickFilter(quickFilter) && matches(note)
    }

    fun quickFilterCounts(notes: List<NoteEntry>, folders: List<NoteFolder>): Map<NoteQuickFilter, Int> {
        val foldersById = folders.associateBy(NoteFolder::id)
        return countQuickFilters(notes, resolvedFolderId(folders)) { note ->
            noteMatchesQuery(query, note, foldersById[note.folderId])
        }
    }

    private fun countQuickFilters(
        notes: List<NoteEntry>,
        scope: String?,
        matches: (NoteEntry) -> Boolean
    ): Map<NoteQuickFilter, Int> {
        // Locked notes are only eligible for ALL, even when pinned.
        val eligible = notes.filter { note ->
            !note.isDeleted() && note.kind == NoteEntryKind.DOCUMENT &&
                (scope == null || note.folderId == scope) && matches(note)
        }
        val flags = IntArray(eligible.size) { index ->
            val note = eligible[index]
            if (note.isEncryptionLocked()) 0 else
                (if (note.pinned) 1 else 0) or
                (if ((note.checklistStats()?.remaining ?: 0) > 0) 2 else 0) or
                (if (note.attachmentCount(NoteAttachmentKind.IMAGE) > 0) 4 else 0) or
                (if (note.folderId == null) 8 else 0)
        }
        // JVM tests, missing native libraries and older runtimes retain the
        // exact same answer without any unverified cross-workspace cache.
        val counts = NativeOptimizerBridge.knowledgeQuickFilterCounts(flags)
            ?: intArrayOf(flags.size,
                flags.count { it and 1 != 0 },
                flags.count { it and 2 != 0 },
                flags.count { it and 4 != 0 },
                flags.count { it and 8 != 0 })
        return NoteQuickFilter.entries.associateWith { candidate -> counts[candidate.ordinal] }
    }

    fun folderCounts(notes: List<NoteEntry>, folders: List<NoteFolder>): Map<String, Int> =
        countFolders(copy(folderId = null).visibleDocuments(notes, folders))

    private fun countFolders(candidates: List<NoteEntry>): Map<String, Int> =
        candidates.mapNotNull(NoteEntry::folderId).groupingBy { it }.eachCount() + ("" to candidates.size)

    fun savedValues(): List<Any> = listOf(workspaceKey, query, folderId.orEmpty(), quickFilter.name, trashMode, collectionView.name, sortMode?.name.orEmpty())

    companion object {
        fun fromSavedValues(values: List<Any>): KnowledgeFilterState? = runCatching {
            require(values.size == 7)
            KnowledgeFilterState(
                workspaceKey = values[0] as String,
                query = values[1] as String,
                folderId = (values[2] as String).takeIf(String::isNotBlank),
                quickFilter = NoteQuickFilter.valueOf(values[3] as String),
                trashMode = values[4] as Boolean,
                collectionView = NoteCollectionView.valueOf(values[5] as String),
                sortMode = (values[6] as String).takeIf(String::isNotBlank)?.let(NoteSortMode::valueOf)
            )
        }.getOrNull()
    }
}

internal val KnowledgeFilterStateSaver = Saver<KnowledgeFilterState, List<Any>>(
    save = { it.savedValues() }, restore = KnowledgeFilterState::fromSavedValues
)
"####;

const EMPTY_STATE: &str = r####"        if (!trashMode && filteredActiveNotes.isEmpty()) {
            item {
                if (notebookDocuments.isNotEmpty()) {
                    FlowusPanel(accent = accent) {
                        Column(Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("当前筛选无结果", style = MaterialTheme.typography.titleSmall)
                            Text("已有 ${notebookDocuments.size} 页", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            androidx.compose.material3.TextButton(onClick = onShowAll) { Text("显示全部") }
                        }
                    }
                } else {
                    NoteEmptyCard(title = "还没有文档", description = "点击新建，添加第一篇文档。", accent = accent)
                }
            }
        }

"####;

const CONTROLS: &str = r####"private fun NoteCollectionControls(
    expanded: Boolean,
    quickFilter: NoteQuickFilter,
    quickFilterCounts: Map<NoteQuickFilter, Int>,
    selectedFolderId: String?,
    sortMode: NoteSortMode,
    query: String,
    resultCount: Int,
    totalCount: Int,
    folders: List<NoteFolder>,
    folderCounts: Map<String, Int>,
    onSelectQuickFilter: (NoteQuickFilter) -> Unit,
    onSelectFolder: (String?) -> Unit,
    onSelectSortMode: (NoteSortMode) -> Unit,
    onShowAll: () -> Unit
) {
    val workspaceKey = LocalNoteMediaWorkspaceKey.current
    var openSelector by rememberSaveable(workspaceKey) { mutableStateOf<String?>(null) }
    val selectedType = noteQuickFilterOptions().first { it.filter == quickFilter }
    val selectedFolder = folders.firstOrNull { it.id == selectedFolderId }
    val selectedSort = noteSortOptions().first { it.mode == sortMode }
    val hasFilters = query.isNotBlank() || quickFilter != NoteQuickFilter.ALL || selectedFolderId != null
    val archive = knowledgeArchivePalette()
    LaunchedEffect(expanded) { if (!expanded) openSelector = null }
    Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(archive.paper)
        .padding(horizontal = 10.dp)) {
        if (hasFilters) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                val pageUnit = localizedUiText("页")
                val summary = buildList {
                    selectedFolder?.let { add(it.name) }
                    if (quickFilter != NoteQuickFilter.ALL) add(selectedType.label)
                    add("$resultCount / $totalCount $pageUnit")
                }.joinToString(" · ")
                DocumentText(summary, modifier = Modifier.weight(1f), maxLines = 2,
                    overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.labelMedium, color = archive.muted)
                androidx.compose.material3.TextButton(onClick = onShowAll) { Text("清除筛选", color = archive.action) }
            }
        }
        if (expanded) {
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Box {
                    androidx.compose.material3.TextButton(onClick = { openSelector = "folder" },
                        modifier = Modifier.heightIn(min = 48.dp)) {
                        Text("位置 · " + (selectedFolder?.name ?: "全部"), maxLines = 1,
                            overflow = TextOverflow.Ellipsis)
                        Text(" ▾")
                    }
                    androidx.compose.material3.DropdownMenu(expanded = openSelector == "folder",
                        onDismissRequest = { openSelector = null }) {
                        androidx.compose.material3.DropdownMenuItem(
                            text = { Text("全部文档 ${folderCounts[""] ?: totalCount}") },
                            onClick = { openSelector = null; onSelectFolder(null) })
                        folders.forEach { folder ->
                            val count = folderCounts[folder.id] ?: 0
                            androidx.compose.material3.DropdownMenuItem(
                                text = { Text("${folder.name} $count") },
                                enabled = folder.id == selectedFolderId || count > 0,
                                onClick = { openSelector = null; onSelectFolder(folder.id) })
                        }
                    }
                }
                Box {
                    androidx.compose.material3.TextButton(onClick = { openSelector = "type" },
                        modifier = Modifier.heightIn(min = 48.dp)) {
                        Text("类型 · ${selectedType.label}"); Text(" ▾")
                    }
                    androidx.compose.material3.DropdownMenu(expanded = openSelector == "type",
                        onDismissRequest = { openSelector = null }) {
                        noteQuickFilterOptions().forEach { option ->
                            val count = quickFilterCounts[option.filter] ?: 0
                            androidx.compose.material3.DropdownMenuItem(
                                text = { Text("${option.label} $count") },
                                enabled = option.filter == NoteQuickFilter.ALL || option.filter == quickFilter || count > 0,
                                onClick = { openSelector = null; onSelectQuickFilter(option.filter) })
                        }
                    }
                }
                Box {
                    androidx.compose.material3.TextButton(onClick = { openSelector = "sort" },
                        modifier = Modifier.heightIn(min = 48.dp)) {
                        Text("排序 · ${selectedSort.label}"); Text(" ▾")
                    }
                    androidx.compose.material3.DropdownMenu(expanded = openSelector == "sort",
                        onDismissRequest = { openSelector = null }) {
                        noteSortOptions().forEach { option ->
                            androidx.compose.material3.DropdownMenuItem(text = { Text(option.label) },
                                onClick = { openSelector = null; onSelectSortMode(option.mode) })
                        }
                    }
                }
            }
        }
    }
}

"####;

pub const TEST_CONTENTS: &str = r####"package com.ofairyo.gridtimer.ui

import com.ofairyo.gridtimer.data.*
import org.junit.Assert.*
import org.junit.Test

class KnowledgeFilterStateTest {
    private val folders = listOf(NoteFolder(id = "work", name = "Work"), NoteFolder(id = "empty", name = "Empty"))
    private val notes = listOf(
        NoteEntry(id = "filed", title = "Alpha", content = "original A", folderId = "work", kind = NoteEntryKind.DOCUMENT, pinned = true),
        NoteEntry(id = "unfiled", title = "Beta", content = "original B", kind = NoteEntryKind.DOCUMENT),
        NoteEntry(id = "removed", title = "Removed", kind = NoteEntryKind.DOCUMENT, deletedAtEpochMillis = 1L),
        NoteEntry(id = "sticky", title = "Sticky", kind = NoteEntryKind.STICKY)
    )

    @Test fun permanentDeletionRequiresTheSameTrashedRowsAtConfirmation() {
        val page = notes[2]
        val other = page.copy(id = "other")
        val sticky = notes[3].copy(deletedAtEpochMillis = 4L)
        val restored = page.copy(deletedAtEpochMillis = null)
        val batch = listOf(page, other)
        assertTrue(trashSelectionIsCurrent(batch, batch, batch = true))
        assertTrue(trashSelectionIsCurrent(listOf(sticky), listOf(sticky), batch = true))
        assertTrue(trashSelectionIsCurrent(listOf(other), batch, batch = false))
        assertFalse(trashSelectionIsCurrent(emptyList(), emptyList(), batch = true))
        assertFalse(trashSelectionIsCurrent(listOf(restored), listOf(restored), batch = false))
        assertFalse(trashSelectionIsCurrent(listOf(page), listOf(restored), batch = false))
        assertFalse(trashSelectionIsCurrent(listOf(page, sticky), listOf(page, sticky), batch = true))
        assertFalse(trashSelectionIsCurrent(batch, listOf(page), batch = true))
        assertFalse(trashSelectionIsCurrent(batch, listOf(page, other.copy(id = "replacement")), batch = true))
        assertFalse(trashSelectionIsCurrent(batch, listOf(page, other.copy(deletedAtEpochMillis = 8L)), batch = true))
    }

    @Test fun recentDocumentUsesLatestLivePageOnlyOutsideTrash() {
        val state = KnowledgeFilterState("account-a", query = "Alpha", folderId = "work")
        val data = AppData(notes = notes.mapIndexed { i, note ->
            note.copy(updatedAtEpochMillis = (i + 1).toLong())
        })
        assertSame(data.notes[1], state.recentDocument(data))
        assertNull(state.copy(trashMode = true).recentDocument(data))
        assertNull(state.recentDocument(data.copy(notes = data.notes.drop(2))))
        assertNull(state.recentDocument(AppData(notes = emptyList())))
    }

    @Test fun showAllAtomicallyRestoresExistingDocumentsAndKeepsSortChoice() {
        val selected = KnowledgeFilterState("account-a", query = "missing", folderId = "empty", quickFilter = NoteQuickFilter.IMAGE, trashMode = true, sortMode = NoteSortMode.TITLE_ASC)
        assertTrue(selected.visibleDocuments(notes, folders).isEmpty())
        val restored = selected.showAll()
        assertEquals(listOf("filed", "unfiled"), restored.visibleDocuments(notes, folders).map { it.id })
        assertFalse(restored.trashMode)
        assertEquals(NoteSortMode.TITLE_ASC, restored.effectiveSortMode(NoteSortMode.UPDATED_DESC))
        assertSame(notes[0], restored.visibleDocuments(notes, folders)[0])
    }

    @Test fun unavailableChoicesCannotHideTheListAndAZeroSelectionAlwaysHasAnEscape() {
        val state = KnowledgeFilterState("account-a")
        assertSame(state, state.selectQuickFilter(NoteQuickFilter.IMAGE, state.quickFilterCounts(notes, folders)))
        assertSame(state, state.selectFolder("empty", state.folderCounts(notes, folders), folders))
        assertSame(state, state.selectFolder("missing", mapOf("missing" to 9), folders))
        val pinned = state.selectQuickFilter(NoteQuickFilter.PINNED, state.quickFilterCounts(notes, folders))
        assertEquals(listOf("filed"), pinned.visibleDocuments(notes, folders).map { it.id })
        val zero = pinned.copy(query = "missing")
        assertEquals(NoteQuickFilter.ALL, zero.selectQuickFilter(NoteQuickFilter.ALL, zero.quickFilterCounts(notes, folders)).quickFilter)
        assertEquals(listOf("filed", "unfiled"), zero.showAll().visibleDocuments(notes, folders).map { it.id })
    }

    @Test fun savedStateCannotApplyAnotherWorkspacesSearchOrScope() {
        val state = KnowledgeFilterState("account-a", "missing", "work", NoteQuickFilter.PINNED, true, NoteCollectionView.BOARD, NoteSortMode.CREATED_ASC)
        val saved = KnowledgeFilterState.fromSavedValues(state.savedValues())!!
        assertEquals(state, saved)
        assertSame(saved, saved.forWorkspace("account-a"))
        val other = saved.forWorkspace("account-b")
        assertEquals("account-b", other.workspaceKey)
        assertEquals(listOf("filed", "unfiled"), other.visibleDocuments(notes, folders).map { it.id })
        assertFalse(other.trashMode)
        assertEquals(NoteCollectionView.RECENT, other.collectionView)
        assertNull(other.sortMode)
        assertNull(KnowledgeFilterState.fromSavedValues(listOf("broken")))
        assertEquals(2, state.copy(folderId = "deleted-folder", query = "", quickFilter = NoteQuickFilter.ALL).visibleDocuments(notes, folders).size)
    }

    @Test fun batchedCountsPreservePinnedTodoImageAndUnfiledScopes() {
        val state = KnowledgeFilterState("account-a")
        val counts = state.quickFilterCounts(notes, folders)
        assertEquals(2, counts[NoteQuickFilter.ALL])
        assertEquals(1, counts[NoteQuickFilter.PINNED])
        assertEquals(0, counts[NoteQuickFilter.TODO])
        assertEquals(0, counts[NoteQuickFilter.IMAGE])
        assertEquals(1, counts[NoteQuickFilter.UNFILED])
        val scoped = state.copy(folderId = "work").quickFilterCounts(notes, folders)
        assertEquals(1, scoped[NoteQuickFilter.ALL])
        assertEquals(0, scoped[NoteQuickFilter.UNFILED])
        val searched = state.copy(query = "Beta").quickFilterCounts(notes, folders)
        assertEquals(1, searched[NoteQuickFilter.ALL])
        assertEquals(0, searched[NoteQuickFilter.PINNED])
    }

    @Test fun oneProjectionMatchesIndependentScopesAndPreservesExactRows() {
        val firstFolder = NoteFolder(id = "overlap", name = "Projects / 北区")
        val lastFolder = firstFolder.copy(name = "Projects / 南区")
        val searchable = NoteEntry(
            id = "shared-id", title = "Alpha 标题", folderId = firstFolder.id,
            kind = NoteEntryKind.DOCUMENT, pinned = true,
            document = NoteDocument(blocks = listOf(NoteBlock(type = NoteBlockType.TEXT, text = "- [ ] bodykey 正文"))),
            attachments = listOf(NoteAttachment(id = "media", displayName = "diagram-fr.png")),
            versions = listOf(
                NoteVersionSnapshot(id = "old", sequence = 1, title = "archivekey"),
                NoteVersionSnapshot(id = "latest", sequence = 2, title = "notinthesearch"),
                NoteVersionSnapshot(id = "deleted-version", sequence = 3, title = "notinthesearch", deletedAtEpochMillis = 4)
            ), latestVersionId = "latest"
        )
        val collision = searchable.copy(title = "Beta", folderId = "missing", document = NoteDocument(),
            pinned = false, attachments = emptyList(), versions = emptyList())
        val sameValue = searchable.copy()
        val locked = searchable.copy(id = "locked", title = "unreadable", encryption = NoteEncryptionEnvelope(keyId = "sealed"))
        val unlocked = searchable.copy(id = "unlocked", title = "readable now", folderId = null,
            versions = emptyList(), encryption = locked.encryption, encryptionUnlocked = true)
        val sticky = searchable.copy(id = "sticky-search", kind = NoteEntryKind.STICKY)
        val deleted = searchable.copy(id = "deleted-search", deletedAtEpochMillis = 10)
        val source = listOf(searchable, collision, sameValue, locked, unlocked, sticky, deleted, searchable)
        val sorted = source.asReversed()
        val localFolders = listOf(firstFolder, lastFolder, NoteFolder(id = "none", name = "No results"))
        val foldedFolders = localFolders + firstFolder.copy()
        val state = KnowledgeFilterState("account-a")
        for (folderSet in listOf(localFolders, foldedFolders, emptyList())) {
            for (folderId in listOf(null, "overlap", "missing", "none")) {
                for (filter in NoteQuickFilter.entries) {
                    for (query in listOf("", "  \n\t", "aLpHa  正文", " Beta ", "DIAGRAM-FR", "archivekey", "notinthesearch", "unreadable", "readable now", "projects 北区", "南区")) {
                        val current = state.copy(query = query, folderId = folderId, quickFilter = filter)
                        val result = current.collectionProjection(source, sorted, folderSet)
                        assertEquals(current.quickFilterCounts(source, folderSet), result.quickCounts)
                        assertEquals(current.folderCounts(source, folderSet), result.folderCounts)
                        val expected = current.visibleDocuments(sorted, folderSet)
                        assertEquals(expected.size, result.visibleNotes.size)
                        expected.zip(result.visibleNotes).forEach { (note, projected) -> assertSame(note, projected) }
                    }
                }
            }
        }
        val byArchived = state.copy(query = "  ARCHIVEKEY ").collectionProjection(source, sorted, localFolders)
        assertSame(searchable, byArchived.visibleNotes[0])
        assertSame(sameValue, byArchived.visibleNotes[1])
        assertSame(searchable, byArchived.visibleNotes[2])
        assertEquals(3, byArchived.visibleNotes.size)
        assertEquals(3, state.copy(query = "北区").collectionProjection(source, sorted, localFolders).folderCounts["overlap"])
        assertEquals(0, state.copy(query = "北区").collectionProjection(source, sorted, localFolders).quickCounts[NoteQuickFilter.ALL])
        assertTrue(state.copy(query = "南区").collectionProjection(source, sorted, localFolders).visibleNotes.isEmpty())
        assertEquals(3, state.copy(query = "南区").collectionProjection(source, sorted, localFolders).quickCounts[NoteQuickFilter.ALL])
        assertSame(unlocked, state.copy(query = "readable now").collectionProjection(source, sorted, localFolders).visibleNotes.single())
    }

    @Test fun controlSeparatorsFollowTheSameBlankAndSearchRulesInBothPaths() {
        val plain = notes[0]
        val locked = plain.copy(id = "sealed-scope", encryption = NoteEncryptionEnvelope(keyId = "locked"))
        val rows = listOf(plain, notes[1], locked)
        val kotlinBlank = listOf("", " \t\r\n", "\u001c", "\u001d", "\u001e", "\u001f", "\u00a0", "\u2003", "\u3000")
        for (query in kotlinBlank) {
            assertTrue(query.isBlank())
            // The existing matcher already skips JNI and text for these bytes,
            // even on runtimes whose native tokenizer treats them differently.
            assertTrue(noteMatchesQuery(query, plain, folders.first()))
            assertTrue(noteMatchesQuery(query, locked, folders.first()))
            val state = KnowledgeFilterState("account-a", query = query)
            val result = state.collectionProjection(rows, rows.asReversed(), folders) { _, _, _ ->
                error("Kotlin-blank search must not inspect any document")
            }
            assertEquals(rows.asReversed(), result.visibleNotes)
            assertEquals(3, result.quickCounts[NoteQuickFilter.ALL])
        }
        for (query in listOf("\u0085", "\u0085Alpha", "\u001cAlpha", "\u001dAlpha", "\u001eAlpha", "\u001fAlpha", "\u00a0Alpha", "Alpha\u3000")) {
            assertFalse(query.isBlank())
            assertFalse(noteMatchesQuery(query, locked, folders.first()))
            val state = KnowledgeFilterState("account-a", query = query)
            val out = state.collectionProjection(rows, rows.asReversed(), folders)
            assertEquals(state.quickFilterCounts(rows, folders), out.quickCounts)
            assertEquals(state.folderCounts(rows, folders), out.folderCounts)
            assertEquals(state.visibleDocuments(rows.asReversed(), folders), out.visibleNotes)
            assertFalse(out.visibleNotes.any(NoteEntry::isEncryptionLocked))
        }
    }

    @Test fun searchMemoIsPerProjectionAndOnlyReadableEligibleRowsAreInspected() {
        val readA = notes[0]
        val readB = readA.copy(title = "Unrelated", content = "other", pinned = false)
        val unsearchable = readA.copy(id = "sealed", encryption = NoteEncryptionEnvelope(keyId = "locked"))
        val source = listOf(readA, readB, unsearchable, notes[2], notes[3], readA)
        val current = KnowledgeFilterState("account-a", query = "alpha")
        val calls = java.util.IdentityHashMap<NoteEntry, Int>()
        fun counted(query: String, note: NoteEntry, folder: NoteFolder?): Boolean {
            check(!note.isEncryptionLocked() && !note.isDeleted() && note.kind == NoteEntryKind.DOCUMENT)
            calls[note] = (calls[note] ?: 0) + 1
            return noteMatchesQuery(query, note, folder)
        }
        val out = current.collectionProjection(source, source.asReversed(), folders, ::counted)
        assertEquals(2, out.visibleNotes.size)
        out.visibleNotes.forEach { assertSame(readA, it) }
        assertEquals(2, calls.size)
        assertEquals(1, calls[readA])
        assertEquals(1, calls[readB])
        val other = current.forWorkspace("account-b")
        assertEquals("", other.query)
        assertEquals(1, other.collectionProjection(listOf(readB), listOf(readB), folders) { _, _, _ ->
            error("Blank query must not read search fields")
        }.visibleNotes.size)
        val fresh = other.copy(query = "alpha").collectionProjection(listOf(readB), listOf(readB), folders, ::counted)
        assertTrue(fresh.visibleNotes.isEmpty())
        assertEquals(2, calls[readB])
    }

    @Test fun candidateCountsReflectSearchAndScopeAndRepeatedSortChoicesAreNoOps() {
        val state = KnowledgeFilterState("account-a", query = "Alpha")
        assertEquals(1, state.quickFilterCounts(notes, folders)[NoteQuickFilter.ALL])
        assertEquals(1, state.folderCounts(notes, folders)["work"])
        assertEquals(1, state.folderCounts(notes, folders)[""])
        val data = AppData(notes = notes, noteFolders = folders)
        var current = KnowledgeFilterState("account-a")
        repeat(25) {
            for (mode in NoteSortMode.entries) {
                current = current.selectSortMode(mode, data.notePreferences.sortMode)
                assertSame(current, current.selectSortMode(mode, data.notePreferences.sortMode))
                val sorted = data.copy(notePreferences = data.notePreferences.copy(sortMode = current.effectiveSortMode(data.notePreferences.sortMode))).sortedActiveNotebookDocuments()
                assertEquals(setOf("filed", "unfiled"), current.showAll().visibleDocuments(sorted, folders).map { it.id }.toSet())
                assertEquals(notes, data.notes)
            }
        }
    }
}
"####;
