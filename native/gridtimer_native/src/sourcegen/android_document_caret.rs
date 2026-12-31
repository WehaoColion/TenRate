// v3.0.2.85 - Coalesce caret relocation during rapid input and reject superseded layout requests.
// v2.23.2.33 - Bind block focus to the compact four-item editor prefix.
// Keep the block-editor caret inside the viewport after newlines and IME/layout changes.
// Kotlin remains generated from Rust-owned production and regression-test sources.
pub const SCREEN: &str = "com/ofairyo/gridtimer/ui/NoteDocumentEditor.kt";
pub const POLICY_PATH: &str = "com/ofairyo/gridtimer/ui/DocumentCaretPolicy.kt";
pub const UI_PATH: &str = "com/ofairyo/gridtimer/ui/DocumentCaretVisibility.kt";
pub const TEST_PATH: &str = "com/ofairyo/gridtimer/ui/DocumentCaretPolicyTest.kt";

fn replace(source: &mut String, before: &str, after: &str) -> Result<(), String> {
    let count = source.matches(before).count();
    if count != 1 {
        return Err(format!("document caret anchor count {count}: {before}"));
    }
    *source = source.replacen(before, after, 1);
    Ok(())
}

pub fn render(path: &str, source: &str) -> Result<String, String> {
    if path != SCREEN {
        return Ok(source.to_owned());
    }
    let mut source = source.to_owned();
    for import in [
        "androidx.compose.foundation.lazy.LazyListState",
        "androidx.compose.foundation.relocation.bringIntoViewRequester",
        "androidx.compose.runtime.withFrameNanos",
        "androidx.compose.ui.layout.onSizeChanged",
        "androidx.compose.ui.input.nestedscroll.nestedScroll",
    ] {
        let line = format!("import {import}\n");
        if !source.contains(&line) {
            replace(
                &mut source,
                "package com.ofairyo.gridtimer.ui\n",
                &format!("package com.ofairyo.gridtimer.ui\n{line}"),
            )?;
        }
    }
    replace(
        &mut source,
        "    val showingMarkdownPreview = markdownPreview && markdownPreviewText != null",
        LIST_FOCUS,
    )?;
    replace(
        &mut source,
        "        LazyColumn(\n            modifier = Modifier.weight(1f),\n            contentPadding = PaddingValues(start = 20.dp, top = 4.dp, end = 20.dp, bottom = 12.dp),",
        "        LazyColumn(\n            state = editorListState,\n            modifier = Modifier.weight(1f).onSizeChanged { editorViewportHeightPx = it.height },\n            contentPadding = PaddingValues(start = 20.dp, top = 4.dp, end = 20.dp, bottom = 12.dp),",
    )?;
    replace(
        &mut source,
        "            .imePadding()\n    ) {\n        LazyColumn(",
        "            .imePadding()\n            .nestedScroll(caretNavigation)\n    ) {\n        LazyColumn(",
    )?;
    replace(
        &mut source,
        "                    val newlineEdit = committedSingleNewlineEdit(previous, updated)",
        "                    if (documentCaretInputMoved(previous.text, previous.selection.end, updated.text, updated.selection.end)) caretNavigation.edit()\n                    val newlineEdit = committedSingleNewlineEdit(previous, updated)",
    )?;
    // Named entries keep the lazy-list prefix and focus index mapping explicit.
    replace(
        &mut source,
        "        item {\n            DocumentEditorTopBar(",
        "        item(key = \"document-editor-topbar\") {\n            DocumentEditorTopBar(",
    )?;
    replace(
        &mut source,
        "        item {\n            if (showingMarkdownPreview) {",
        "        item(key = \"document-editor-title\") {\n            if (showingMarkdownPreview) {",
    )?;
    replace(
        &mut source,
        "        item {\n            DocumentPropertyStrip(",
        "        item(key = \"document-editor-properties\") {\n            DocumentPropertyStrip(",
    )?;
    replace(
        &mut source,
        "        if (markdownPreviewText != null) {\n            item {",
        "        if (markdownPreviewText != null) {\n            item(key = \"document-editor-preview-switch\") {",
    )?;
    replace(
        &mut source,
        "                textFieldState = textFieldStates[block.id] ?: TextFieldValue(block.text),",
        "                textFieldState = textFieldStates[block.id] ?: TextFieldValue(block.text),\n                viewportHeightPx = editorViewportHeightPx,\n                caretNavigation = caretNavigation,",
    )?;
    replace(
        &mut source,
        "    textFieldState: TextFieldValue,\n    active: Boolean,",
        "    textFieldState: TextFieldValue,\n    viewportHeightPx: Int,\n    caretNavigation: DocumentCaretNavigation,\n    active: Boolean,",
    )?;
    replace(
        &mut source,
        "    val focusRequester = remember(block.id) { FocusRequester() }",
        "    val focusWorkspaceKey = LocalNoteMediaWorkspaceKey.current\n    val focusRequester = remember(focusWorkspaceKey, note.id, block.id) { FocusRequester() }\n    val caretVisibility = rememberDocumentCaretVisibility(note.id, block.id, textFieldState, viewportHeightPx, caretNavigation)",
    )?;
    replace(
        &mut source,
        "    LaunchedEffect(requestFocus) {\n        if (requestFocus && block.type == NoteBlockType.TEXT) {\n            focusRequester.requestFocus()",
        "    LaunchedEffect(focusWorkspaceKey, note.id, block.id, requestFocus) {\n        if (requestFocus && block.type == NoteBlockType.TEXT) {\n            val panAtStart = caretNavigation.panSequence\n            withFrameNanos { }\n            if (panAtStart == caretNavigation.panSequence) {\n                caretNavigation.edit()\n                focusRequester.requestFocus()\n            }",
    )?;
    replace(
        &mut source,
        "                            value = textFieldState,\n                            onValueChange = onTextChanged,",
        "                            value = textFieldState,\n                            onValueChange = onTextChanged,\n                            onTextLayout = { caretVisibility.layout = it },\n                            interactionSource = caretVisibility.interactions,",
    )?;
    replace(
        &mut source,
        "                                .onFocusChanged { focusState ->\n                                    if (focusState.isFocused) {",
        "                                .onFocusChanged { focusState ->\n                                    caretVisibility.focused = focusState.isFocused\n                                    if (focusState.isFocused) {",
    )?;
    replace(
        &mut source,
        "                                Box(modifier = Modifier.fillMaxWidth()) {\n                                    if (textFieldState.text.isBlank()) {",
        "                                Box(modifier = Modifier.fillMaxWidth().bringIntoViewRequester(caretVisibility.requester)) {\n                                    if (textFieldState.text.isBlank()) {",
    )?;
    Ok(source)
}

const LIST_FOCUS: &str = r####"    val showingMarkdownPreview = markdownPreview && markdownPreviewText != null
    val caretNavigation = remember(editorSession) {
        DocumentCaretNavigation { pendingFocusBlockId = null }
    }
    val editorListState = rememberSaveable(note.id, workspaceKey, saver = LazyListState.Saver) { LazyListState() }
    var editorViewportHeightPx by remember(note.id, workspaceKey) { mutableStateOf(0) }
    val pendingBlockIndex = if (pendingFocusBlockId == null) -1 else blocks.indexOfFirst {
        it.id == pendingFocusBlockId && it.type == NoteBlockType.TEXT
    }
    LaunchedEffect(note.id, workspaceKey, pendingFocusBlockId, pendingBlockIndex,
        showingMarkdownPreview) {
        val targetId = pendingFocusBlockId ?: return@LaunchedEffect
        val targetIndex = documentFocusItemIndex(
            pendingBlockIndex, showingMarkdownPreview,
            editorListState.layoutInfo.visibleItemsInfo.any { it.key == targetId }
        ) ?: return@LaunchedEffect
        // A newly split block may not be composed at all. Materialize it first;
        // its own focus/layout effect then reveals the precise caret rectangle.
        // Already visible blocks must NOT jump back to their top when long.
        editorListState.scrollToItem(targetIndex)
    }"####;

pub const POLICY_CONTENTS: &str = r####"package com.ofairyo.gridtimer.ui

// One reading lease per document, not per lazy item. A stale coroutine may
// survive a pan followed by an edit within a single composition frame.
internal data class DocumentCaretOwner(val generation: Long = 0, val reading: Boolean = false) {
    fun pan() = if (reading) this else DocumentCaretOwner(generation + 1, true)
    fun edit() = if (!reading) this else DocumentCaretOwner(generation + 1, false)
    fun permits(ticket: Long) = !reading && generation == ticket
}

internal fun documentCaretInputMoved(before: String, beforeEnd: Int, after: String, afterEnd: Int) =
    beforeEnd != afterEnd || before != after

// Local layout policy only. It never changes text, selection, composition or stored notes.
internal data class DocumentCaretBounds(
    val left: Float,
    val top: Float,
    val right: Float,
    val bottom: Float
)

internal fun documentCaretOffset(
    text: String,
    layoutText: String,
    selectionEnd: Int,
    focused: Boolean,
    windowFocused: Boolean,
    viewportHeightPx: Int
): Int? {
    if (!focused || !windowFocused || viewportHeightPx <= 0 || text != layoutText) return null
    // Compose offsets use UTF-16, including surrogate pairs. Do not count code points here.
    return selectionEnd.coerceIn(0, text.length)
}

internal fun documentCaretRevealBounds(
    caret: DocumentCaretBounds,
    viewportHeightPx: Int,
    clearancePx: Float
): DocumentCaretBounds? {
    if (viewportHeightPx <= 0 || !clearancePx.isFinite() ||
        !caret.left.isFinite() || !caret.top.isFinite() ||
        !caret.right.isFinite() || !caret.bottom.isFinite() ||
        caret.top < 0f || caret.bottom <= caret.top || caret.right < caret.left
    ) return null
    val viewport = viewportHeightPx.toFloat()
    val lineHeight = caret.bottom - caret.top
    val clearance = clearancePx.coerceIn(0f, ((viewport - lineHeight) / 2f).coerceAtLeast(0f))
    val bottom = caret.bottom + clearance
    // A very large font can exceed a small landscape viewport. Never request a
    // rectangle taller than the scroll viewport; align the active line's bottom instead.
    val top = maxOf(0f, caret.top - clearance, bottom - viewport)
    return DocumentCaretBounds(caret.left, top, maxOf(caret.right, caret.left + 1f), bottom)
}

// Top bar, title, hierarchy and the combined property/preview toolbar precede blocks.
// Keep this mapping aligned with the named lazy-list prefix entries in the editor.
internal const val DOCUMENT_EDITOR_PREFIX_ITEMS = 4

internal fun documentFocusItemIndex(
    blockIndex: Int,
    showingPreview: Boolean,
    alreadyVisible: Boolean
): Int? = if (blockIndex < 0 || showingPreview || alreadyVisible) null
    else DOCUMENT_EDITOR_PREFIX_ITEMS + blockIndex
"####;

pub const UI_CONTENTS: &str = r####"package com.ofairyo.gridtimer.ui

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.PressInteraction
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Job
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.flow.collect
import kotlinx.coroutines.flow.first

// Observe vertical user input before the list consumes it. Never consume a
// delta, infer intent from isScrollInProgress, or cancel a native user fling.
internal class DocumentCaretNavigation(private val clearPendingFocus: () -> Unit) : NestedScrollConnection {
    var panSequence: Long = 0
        private set
    var owner by mutableStateOf(DocumentCaretOwner())
        private set
    private var relocation: Job? = null
    override fun onPreScroll(available: Offset, source: NestedScrollSource): Offset {
        if (source == NestedScrollSource.UserInput && available.y != 0f) {
            panSequence++
            clearPendingFocus()
            owner = owner.pan()
            relocation?.cancel()
        }
        return Offset.Zero
    }
    fun edit() { owner = owner.edit() }

    suspend fun reveal(ticket: Long, request: suspend () -> Unit) {
        if (!owner.permits(ticket)) return
        val job = currentCoroutineContext()[Job] ?: return
        relocation = job
        try { request() } finally { if (relocation === job) relocation = null }
    }
}

@OptIn(ExperimentalFoundationApi::class)
internal class DocumentCaretVisibility {
    val verticalKeys = EditorVerticalKeys()
    val requester = BringIntoViewRequester()
    val interactions = MutableInteractionSource()
    var focused by mutableStateOf(false)
    var layout by mutableStateOf<TextLayoutResult?>(null)
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
internal fun rememberDocumentCaretVisibility(
    noteId: String,
    blockId: String,
    value: TextFieldValue,
    viewportHeightPx: Int,
    navigation: DocumentCaretNavigation
): DocumentCaretVisibility {
    val workspaceKey = LocalNoteMediaWorkspaceKey.current
    val state = remember(workspaceKey, noteId, blockId) { DocumentCaretVisibility() }
    val density = LocalDensity.current
    val window = LocalWindowInfo.current
    val latestValue by rememberUpdatedState(value)
    val latestViewportHeight by rememberUpdatedState(viewportHeightPx)
    val clearancePx = with(density) { 8.dp.toPx() }

    // Observe the field's existing successful tap signal (not DOWN, cancellation
    // or drag). A tap at exactly the old offset is still an editing action.
    LaunchedEffect(state, navigation) {
        state.interactions.interactions.collect {
            if (it is PressInteraction.Release) {
                state.verticalKeys.clear()
                navigation.edit()
            }
        }
    }
    if (!state.focused || !window.isWindowFocused) return state
    val owner = navigation.owner
    if (owner.reading || viewportHeightPx <= 0) return state

    // Layout arrival is a prerequisite, not another scroll command. In particular
    // a save receipt, Chinese composing underline, repeated equal-text layout,
    // IME animation insets and list movement cannot independently arm a reveal.
    // The measured list height already excludes the IME and formatting bar.
    val expectedText = value.text
    val expectedEnd = value.selection.end
    LaunchedEffect(state, navigation, owner.generation, expectedText, expectedEnd,
        viewportHeightPx, clearancePx, density.fontScale) {
        kotlinx.coroutines.delay(32L)
        snapshotFlow { state.layout?.layoutInput?.text?.text }.first { it == expectedText }
        withFrameNanos { }
        if (!navigation.owner.permits(owner.generation) ||
            latestViewportHeight != viewportHeightPx ||
            documentCaretInputMoved(expectedText, expectedEnd, latestValue.text, latestValue.selection.end)
        ) return@LaunchedEffect
        val layout = state.layout ?: return@LaunchedEffect
        val offset = documentCaretOffset(expectedText, layout.layoutInput.text.text, expectedEnd,
            state.focused, window.isWindowFocused, latestViewportHeight) ?: return@LaunchedEffect
        val caret = layout.getCursorRect(offset)
        val target = documentCaretRevealBounds(
            DocumentCaretBounds(caret.left, caret.top, caret.right, caret.bottom),
            latestViewportHeight, clearancePx
        ) ?: return@LaunchedEffect
        navigation.reveal(owner.generation) {
            state.requester.bringIntoView(Rect(target.left, target.top, target.right, target.bottom))
        }
    }
    return state
}
"####;

pub const TEST_CONTENTS: &str = r####"package com.ofairyo.gridtimer.ui

import org.junit.Assert.*
import org.junit.Test

class DocumentCaretPolicyTest {
    private fun offset(
        text: String = "段落\n", layout: String = text, end: Int = text.length,
        focused: Boolean = true, window: Boolean = true, height: Int = 280
    ) = documentCaretOffset(text, layout, end, focused, window, height)

    @Test fun newlineWaitsForTheMatchingTextLayout() {
        assertNull(offset(layout = "段落"))
        assertEquals(3, offset())
    }
    @Test fun equalLengthReplacementDoesNotUseAnOldLayout() {
        assertNull(offset(text = "甲乙", layout = "丙丁"))
        assertEquals(2, offset(text = "甲乙"))
    }
    @Test fun emptyNewBlockCanRevealItsFirstCaret() {
        assertEquals(0, offset(text = "", end = 0))
        assertNotNull(documentCaretRevealBounds(DocumentCaretBounds(0f, 0f, 0f, 26f), 280, 8f))
    }
    @Test fun unfocusedOrCoveredWindowCannotMoveTheDocument() {
        assertNull(offset(focused = false))
        assertNull(offset(window = false))
    }
    @Test fun layoutMustHaveAUsableViewport() {
        assertNull(offset(height = 0))
        assertNull(offset(height = -1))
        assertNull(documentCaretRevealBounds(DocumentCaretBounds(0f, 0f, 2f, 26f), 0, 8f))
    }
    @Test fun selectionUsesUtf16AndTheMovingSelectionEnd() {
        assertEquals(3, offset(text = "中\uD83D\uDE00文", end = 3))
        assertEquals(1, offset(text = "中文段落", end = 1))
        assertEquals(0, offset(end = -1))
        assertEquals(3, offset(end = 999))
    }
    @Test fun longBlockRevealsOnlyTheActiveLine() {
        val rect = documentCaretRevealBounds(DocumentCaretBounds(12f, 2000f, 14f, 2026f), 280, 8f)!!
        assertEquals(1992f, rect.top, 0.001f)
        assertEquals(2034f, rect.bottom, 0.001f)
        assertEquals(42f, rect.bottom - rect.top, 0.001f)
    }
    @Test fun clearanceUsesPixelsFromTheCurrentDensity() {
        val caret = DocumentCaretBounds(0f, 100f, 2f, 126f)
        assertEquals(134f, documentCaretRevealBounds(caret, 280, 8f)!!.bottom, 0.001f)
        assertEquals(150f, documentCaretRevealBounds(caret, 840, 24f)!!.bottom, 0.001f)
    }
    @Test fun firstLineNeverRequestsNegativeTop() {
        assertEquals(0f, documentCaretRevealBounds(DocumentCaretBounds(0f, 0f, 2f, 26f), 280, 8f)!!.top, 0.001f)
    }
    @Test fun largeFontAndSmallLandscapeViewportHaveBoundedTargets() {
        val caret = DocumentCaretBounds(0f, 100f, 2f, 220f)
        val rect = documentCaretRevealBounds(caret, 64, 24f)!!
        assertEquals(64f, rect.bottom - rect.top, 0.001f)
        assertEquals(220f, rect.bottom, 0.001f)
        assertEquals(0f, documentCaretRevealBounds(DocumentCaretBounds(0f, 0f, 2f, 26f), 30, -8f)!!.top, 0.001f)
    }
    @Test fun invalidCoordinatesCannotStartAScroll() {
        for (caret in listOf(
            DocumentCaretBounds(Float.NaN, 0f, 2f, 26f),
            DocumentCaretBounds(0f, Float.POSITIVE_INFINITY, 2f, 26f),
            DocumentCaretBounds(0f, -1f, 2f, 26f),
            DocumentCaretBounds(0f, 26f, 2f, 26f),
            DocumentCaretBounds(2f, 0f, 0f, 26f)
        )) assertNull(documentCaretRevealBounds(caret, 280, 8f))
        assertNull(documentCaretRevealBounds(DocumentCaretBounds(0f, 0f, 2f, 26f), 280, Float.NaN))
    }
    @Test fun offscreenNewlineAndInsertionIncludeFourPermanentPrefixItems() {
        // The property row stays present even if no Markdown preview is available.
        assertEquals(4, documentFocusItemIndex(0, false, false))
        assertEquals(5, documentFocusItemIndex(1, false, false))
        assertEquals(24, documentFocusItemIndex(20, false, false))
    }
    @Test fun visibleBlockNeverJumpsToItsTop() {
        assertNull(documentFocusItemIndex(20, false, true))
    }
    @Test fun removedBlockOrPreviewModeCannotStealFocus() {
        assertNull(documentFocusItemIndex(-1, false, false))
        assertNull(documentFocusItemIndex(2, true, false))
    }
    @Test fun consecutiveLinesStayWithinTheAvailableHeight() {
        for (line in 0..200) for (height in listOf(32, 64, 180, 280, 640)) {
            val bottom = line * 26f + 26f
            val rect = documentCaretRevealBounds(DocumentCaretBounds(0f, line * 26f, 2f, bottom), height, 8f)!!
            assertTrue(rect.top >= 0f)
            assertTrue(rect.bottom >= bottom)
            assertTrue(rect.bottom - rect.top <= height.toFloat())
        }
    }
}
"####;

pub const SCROLL_TEST_CONTENTS: &str = r####"package com.ofairyo.gridtimer.ui

import org.junit.Assert.*
import org.junit.Test

class DocumentCaretOwnershipTest {
    @Test fun dragBeforeDebounceOrLayoutSupersedesPendingReveal() {
        val initial = DocumentCaretOwner()
        val pan = initial.pan()
        assertTrue(initial.permits(initial.generation))
        assertFalse(pan.permits(initial.generation))
        assertFalse(pan.permits(pan.generation))
    }
    @Test fun finishingAnImeOrRelayoutWithoutRealInputCannotRearm() {
        val panned = DocumentCaretOwner().pan()
        assertFalse(documentCaretInputMoved("# 游戏", 4, "# 游戏", 4))
        repeat(64) { assertSame(panned, panned.pan()) }
        assertFalse(panned.permits(panned.generation))
    }
    @Test fun explicitTapOrEditRearmsWithoutRevivingOldTicket() {
        val initial = DocumentCaretOwner()
        val edit = initial.pan().edit()
        assertTrue(edit.permits(edit.generation))
        assertFalse(edit.permits(initial.generation))
        assertSame(edit, edit.edit())
        assertTrue(documentCaretInputMoved("甲", 1, "乙", 1))
        assertTrue(documentCaretInputMoved("中文", 2, "中文", 1))
    }
}
"####;

#[cfg(test)]
mod tests {
    use super::*;

    fn editor() -> &'static str {
        super::super::kotlin_sources::SOURCES
            .iter()
            .find(|source| source.path == SCREEN)
            .expect("actual document editor template")
            .contents
    }

    #[test]
    fn drift_or_duplicate_hooks_fail_instead_of_silently_skipping_fix() {
        let missing_hook =
            editor().replace("onValueChange = onTextChanged,", "onValueChange = changed,");
        assert!(render(SCREEN, &missing_hook).is_err());
        let duplicate = format!(
            "{}\n    val showingMarkdownPreview = markdownPreview && markdownPreviewText != null",
            editor()
        );
        assert!(render(SCREEN, &duplicate).is_err());
        assert!(render(SCREEN, &render(SCREEN, editor()).unwrap()).is_err());
    }
}
