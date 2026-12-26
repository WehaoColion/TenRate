// v3.0.2.109 - Ordering persistence is irrelevant to empty or singleton visible membership.
// v3.0.2.88 - Share the parent ancestry proof across siblings when building the directory order scope.
//! Workspace-local directory presentation order. Never writes shared page data.

pub const PATH: &str = "com/ofairyo/gridtimer/data/KnowledgeDirectoryOrder.kt";
pub const TEST_PATH: &str = "com/ofairyo/gridtimer/data/KnowledgeDirectoryOrderTest.kt";

pub const CONTENTS: &str = r####"package com.ofairyo.gridtimer.data

import android.content.Context
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import java.security.MessageDigest

internal const val KNOWLEDGE_DIRECTORY_DRAG_LABEL = "长按拖动排序"

/** Directory frames have no active editor record; their access is a collection boundary. */
internal fun knowledgeDirectoryCollectionMayInteract(
    currentFrame: Boolean,
    collectionFrame: Boolean,
    visible: Boolean,
    busy: Boolean
): Boolean = currentFrame && collectionFrame && visible && !busy

internal data class KnowledgeDirectoryOrderItem(val id: String, val canDrag: Boolean)

// No sibling-wide map is needed to open an unsorted folder. This view
// belongs to one sealed index only, never a global cache of workspace data.
private class DirectoryRows(
    private val index: KnowledgeHierarchy,
    private val parent: String?,
    private val pathClear: Boolean
) : AbstractList<KnowledgeDirectoryOrderItem>(), java.util.RandomAccess {
    private val nodes = index.children(parent)
    override val size: Int get() = nodes.size
    override fun get(index: Int): KnowledgeDirectoryOrderItem {
        val node = nodes[index]
        return KnowledgeDirectoryOrderItem(node.id, pathClear && node.isWritableDirectoryRow(this.index))
    }
    val ids: List<String> = object : AbstractList<String>(), java.util.RandomAccess {
        override val size: Int get() = nodes.size
        override fun get(index: Int): String = nodes[index].id
    }
    val validIds by lazy { ids.all { it.isNotBlank() } && ids.toHashSet().size == ids.size }
    fun sharesSource(other: DirectoryRows): Boolean =
        index === other.index && parent == other.parent && pathClear == other.pathClear
}

internal data class KnowledgeDirectoryOrderScope(
    val workspaceKey: String,
    val parentId: String?,
    val parentPathIds: List<String>,
    val canReorder: Boolean,
    val items: List<KnowledgeDirectoryOrderItem>
) {
    // This is a presentation decision only: it cannot grant reorder rights.
    // Even read-only directories need their stored layout if multiple rows exist.
    val requiresStoredOrder: Boolean get() = items.size > 1

    /** Default date order may change after a content edit; membership and permissions may not. */
    fun isSameSnapshot(other: KnowledgeDirectoryOrderScope): Boolean =
        workspaceKey == other.workspaceKey && parentId == other.parentId &&
            parentPathIds == other.parentPathIds && canReorder == other.canReorder &&
            items.size == other.items.size &&
            ((items is DirectoryRows && other.items is DirectoryRows && items.sharesSource(other.items)) ||
                items.associate { it.id to it.canDrag } == other.items.associate { it.id to it.canDrag })

    internal fun frozen(): KnowledgeDirectoryOrderScope = copy(
        parentPathIds = parentPathIds.toList(), items = if (items is DirectoryRows) items else items.toList())

    internal fun valid(): Boolean = workspaceKey.isNotBlank() &&
        (parentId == null || parentId.isNotBlank()) &&
        (if (items is DirectoryRows) items.validIds else
            items.all { it.id.isNotBlank() } && items.map { it.id }.distinct().size == items.size) &&
        parentPathIds.all { it.isNotBlank() } && parentPathIds.distinct().size == parentPathIds.size
}

// The UI asks only for composed rows; never index every draggable sibling just to paint handles.
// Check the canonical parent edge because a transient preview/pending ID can outlive a move.
private fun KnowledgeHierarchyNode.isWritableDirectoryRow(index: KnowledgeHierarchy): Boolean =
    writable && id !in index.issues

internal fun KnowledgeDirectoryOrderScope.hasVisibleDragHandle(
    index: KnowledgeHierarchy, node: KnowledgeHierarchyNode, displayedCount: Int
): Boolean = canReorder && displayedCount > 1 && node.parentId == parentId &&
    node.isWritableDirectoryRow(index)

internal fun knowledgeDirectoryOrderScope(
    index: KnowledgeHierarchy,
    workspaceKey: String,
    parentId: String?,
    canInteract: Boolean = true
): KnowledgeDirectoryOrderScope {
    val location = parentId?.let(index::location)
    val validParent = parentId == null || (location?.available == true && location.issue == null)
    // Every direct child shares this exact ancestry. A child-specific issue
    // remains disqualifying, as does an issue anywhere on the parent path.
    // Avoid constructing a location, ancestry list and cycle set per sibling
    // on the main thread when opening a large directory or starting a drag.
    val parentNode = parentId?.let(index.nodes::get)
    val pathIds = if (parentNode == null) emptyList() else
        checkNotNull(location).ancestors.map { it.id } + parentNode.id
    val parentPathClear = location?.issue == null
    val parentWritable = parentId == null || (parentNode?.writable == true &&
        parentPathClear && checkNotNull(location).ancestors.all { it.writable })
    return KnowledgeDirectoryOrderScope(
        workspaceKey = workspaceKey,
        parentId = parentId,
        parentPathIds = pathIds,
        canReorder = canInteract && validParent && parentWritable,
        items = if (index.hasCanonicalChildren) DirectoryRows(index, parentId, parentPathClear)
        else index.children(parentId).map { node ->
            KnowledgeDirectoryOrderItem(node.id,
                parentPathClear && node.isWritableDirectoryRow(index))
        }
    )
}

/** Deleted or moved IDs disappear from this projection; new siblings are appended. */
internal fun knowledgeDirectoryOrderedIds(scope: KnowledgeDirectoryOrderScope, savedIds: List<String>): List<String> {
    val rows = scope.items
    val original = if (rows is DirectoryRows) rows.ids else rows.map { it.id }
    if (!scope.requiresStoredOrder || (savedIds.isEmpty() && rows is DirectoryRows)) return original
    val remaining = original.toCollection(LinkedHashSet<String>())
    val ordered = ArrayList<String>(remaining.size)
    savedIds.forEach { if (remaining.remove(it)) ordered.add(it) }
    remaining.forEach { ordered.add(it) }
    return ordered
}

private fun directoryOrderIsPermutation(scope: KnowledgeDirectoryOrderScope, ids: List<String>): Boolean =
    scope.valid() && ids.size == scope.items.size && ids.distinct().size == ids.size &&
        ids.toSet() == scope.items.map { it.id }.toSet()

// No other sibling changes relative order during a one-row drag. Each view
// captures one target position, so a LazyColumn never sees a mutable list.
private class KnowledgeDirectoryDragPreview(
    private val initialIds: List<String>,
    private val origin: Int,
    private val position: Int
) : AbstractList<String>(), java.util.RandomAccess {
    override val size: Int get() = initialIds.size
    override fun get(index: Int): String {
        if (index !in indices) throw IndexOutOfBoundsException("Index $index, size $size")
        return when {
            index == position -> initialIds[origin]
            origin < position && index >= origin && index < position -> initialIds[index + 1]
            position < origin && index > position && index <= origin -> initialIds[index - 1]
            else -> initialIds[index]
        }
    }
}

internal class KnowledgeDirectoryDragSession private constructor(
    val expectedScope: KnowledgeDirectoryOrderScope,
    private val initialIds: List<String>,
    val draggedId: String
) {
    private val initialPositions = HashMap<String, Int>(initialIds.size).apply {
        initialIds.forEachIndexed { index, id -> put(id, index) }
    }
    private val origin = initialPositions.getValue(draggedId)
    private var position = origin
    var isActive: Boolean = true
        private set
    var previewIds: List<String> = initialIds
        private set

    // Remove the original row, then account for its new insertion point.
    // This same inverse mapping serves only the bounded visible hit targets.
    fun indexInPreview(id: String): Int {
        val original = initialPositions[id] ?: return -1
        if (original == origin) return position
        val withoutDragged = if (original < origin) original else original - 1
        return if (withoutDragged < position) withoutDragged else withoutDragged + 1
    }

    /** True only when the target position changed. Invalid snapshots consume the gesture. */
    fun move(currentScope: KnowledgeDirectoryOrderScope, targetId: String): Boolean {
        if (!isActive) return false
        if (!expectedScope.isSameSnapshot(currentScope) || !currentScope.valid()) {
            cancel()
            return false
        }
        // Match removeAt(old) / add(target's pre-move index) exactly.
        val next = indexInPreview(targetId)
        if (next < 0) {
            cancel()
            return false
        }
        if (position == next) return false
        position = next
        previewIds = if (position == origin) initialIds
            else KnowledgeDirectoryDragPreview(initialIds, origin, position)
        return true
    }

    /** A release can be consumed once; navigation, cancellation and no-op drops never commit. */
    fun finish(currentScope: KnowledgeDirectoryOrderScope): List<String>? {
        if (!isActive) return null
        isActive = false
        if (!expectedScope.isSameSnapshot(currentScope) || !currentScope.valid()) return null
        return if (position == origin) null else previewIds.toList()
    }

    fun cancel() {
        isActive = false
        position = origin
        previewIds = initialIds
    }

    companion object {
        fun start(scope: KnowledgeDirectoryOrderScope, shownIds: List<String>, draggedId: String): KnowledgeDirectoryDragSession? {
            if (!scope.canReorder || scope.items.size < 2 ||
                scope.items.none { it.id == draggedId && it.canDrag } ||
                !directoryOrderIsPermutation(scope, shownIds)) return null
            // This list escapes as the initial preview. Copy and seal it once.
            val initial = java.util.Collections.unmodifiableList(ArrayList(shownIds))
            return KnowledgeDirectoryDragSession(scope.frozen(), initial, draggedId)
        }
    }
}

/** Publish only the exact order whose durable writer succeeded under the still-current boundary. */
internal fun persistKnowledgeDirectoryOrder(
    expectedScope: KnowledgeDirectoryOrderScope,
    currentScope: KnowledgeDirectoryOrderScope?,
    ids: List<String>,
    write: (List<String>) -> Boolean
): List<String>? {
    if (currentScope == null || !expectedScope.isSameSnapshot(currentScope) ||
        !currentScope.canReorder || currentScope.items.none { it.canDrag } ||
        !directoryOrderIsPermutation(currentScope, ids)) return null
    val proposed = ids.toList()
    return if (write(proposed)) proposed else null
}

/** Local layout only: no AppData, note save, history revision or synchronization call. */
internal object KnowledgeDirectoryOrderStore {
    private const val PREFERENCES = "knowledge_directory_order_v1"
    private val access = Mutex()

    private fun key(workspaceKey: String, parentId: String?): String {
        require(workspaceKey.isNotBlank() && (parentId == null || parentId.isNotBlank()))
        val identity = JsonArray(listOf(JsonPrimitive(workspaceKey),
            if (parentId == null) kotlinx.serialization.json.JsonNull else JsonPrimitive(parentId))).toString()
        return MessageDigest.getInstance("SHA-256").digest(identity.toByteArray(Charsets.UTF_8))
            .joinToString("") { "%02x".format(it.toInt() and 0xff) }
    }

    /** Corruption and I/O errors propagate so the caller disables sorting until a successful retry. */
    suspend fun load(context: Context, workspaceKey: String, parentId: String?): List<String> =
        withContext(Dispatchers.IO) {
            access.withLock {
                currentCoroutineContext().ensureActive()
                val preferences = context.applicationContext.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)
                val raw = preferences.getString(key(workspaceKey, parentId), null) ?: return@withLock emptyList()
                val array = Json.parseToJsonElement(raw) as? JsonArray
                    ?: throw IllegalStateException("Directory order is not an array.")
                val ids = array.map { value ->
                    val primitive = value as? JsonPrimitive
                        ?: throw IllegalStateException("Directory order contains a non-string identity.")
                    require(primitive.isString && primitive.content.isNotBlank()) {
                        "Directory order contains an invalid identity."
                    }
                    primitive.content
                }
                require(ids.distinct().size == ids.size) { "Directory order contains duplicate identities." }
                ids
            }
        }

    /** The provider reads current workspace/StateFlow state, not a captured UI hierarchy snapshot. */
    suspend fun commit(
        context: Context,
        expectedScope: KnowledgeDirectoryOrderScope,
        currentScopeProvider: () -> KnowledgeDirectoryOrderScope?,
        ids: List<String>
    ): Boolean = withContext(Dispatchers.IO) {
        access.withLock {
            currentCoroutineContext().ensureActive()
            val preferences = context.applicationContext.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)
            val storageKey = key(expectedScope.workspaceKey, expectedScope.parentId)
            val previous = preferences.getString(storageKey, null)
            val encoded = JsonArray(ids.map { JsonPrimitive(it) }).toString()
            currentCoroutineContext().ensureActive()
            persistKnowledgeDirectoryOrder(expectedScope, currentScopeProvider(), ids) {
                var committed = false
                try {
                    committed = preferences.edit().putString(storageKey, encoded).commit()
                } finally {
                    if (!committed) {
                        // SharedPreferences updates memory before disk. Restore the last durable view,
                        // even if disk remains unavailable; other store reads hold the same mutex.
                        val restore = preferences.edit()
                        if (previous == null) restore.remove(storageKey) else restore.putString(storageKey, previous)
                        restore.commit()
                    }
                }
                committed
            } != null
        }
    }
}
"####;

pub const TEST_CONTENTS: &str = r####"package com.ofairyo.gridtimer.data

import kotlinx.serialization.json.*
import org.junit.Assert.*
import org.junit.Test

class KnowledgeDirectoryOrderTest {
    private fun scope() = KnowledgeDirectoryOrderScope("workspace-a", "parent", listOf("ancestor", "parent"), true,
        listOf("page", "folder", "legacy").map { KnowledgeDirectoryOrderItem(it, true) })

    private fun session(source: KnowledgeDirectoryOrderScope = scope()) =
        requireNotNull(KnowledgeDirectoryDragSession.start(source, source.items.map { it.id }, "page"))

    @Test fun collectionInteractionAllowsRecordlessDirectoryAndRejectsStaleHiddenBusyOrEditorFrames() {
        val index = buildKnowledgeHierarchy(listOf(
            NoteEntry(id = "page", kind = NoteEntryKind.DOCUMENT),
            NoteEntry(id = "other", kind = NoteEntryKind.DOCUMENT)), emptyList())
        // The current collection has no editor target or selected editor record.
        val allowed = knowledgeDirectoryCollectionMayInteract(
            currentFrame = true, collectionFrame = true, visible = true, busy = false)
        val current = knowledgeDirectoryOrderScope(index, "workspace-a", null, canInteract = allowed)
        assertNotNull(KnowledgeDirectoryDragSession.start(current, current.items.map { it.id }, "page"))
        val blocked = listOf(
            knowledgeDirectoryCollectionMayInteract(false, true, true, false),
            knowledgeDirectoryCollectionMayInteract(true, false, true, false),
            knowledgeDirectoryCollectionMayInteract(true, true, false, false),
            knowledgeDirectoryCollectionMayInteract(true, true, true, true))
        blocked.forEach { mayInteract ->
            val scope = knowledgeDirectoryOrderScope(index, "workspace-a", null, canInteract = mayInteract)
            assertNull(KnowledgeDirectoryDragSession.start(scope, scope.items.map { it.id }, "page"))
        }
    }

    @Test fun canonicalDragRejectsChangedAccessAndWorkspaceEvenWithIdenticalRows() {
        val index = buildKnowledgeHierarchy(listOf(
            NoteEntry(id = "one", kind = NoteEntryKind.DOCUMENT),
            NoteEntry(id = "two", kind = NoteEntryKind.DOCUMENT)), emptyList())
        val start = knowledgeDirectoryOrderScope(index, "owner", null)
        val ids = knowledgeDirectoryOrderedIds(start, emptyList())
        assertEquals(setOf("one", "two"), ids.toSet())
        assertEquals(ids.reversed(), knowledgeDirectoryOrderedIds(start, ids.reversed()))
        for (stale in listOf(knowledgeDirectoryOrderScope(index, "other", null),
                knowledgeDirectoryOrderScope(index, "owner", null, canInteract = false))) {
            val drag = requireNotNull(KnowledgeDirectoryDragSession.start(start, ids, ids.first()))
            assertTrue(drag.move(knowledgeDirectoryOrderScope(index, "owner", null), ids.last()))
            assertNull(drag.finish(stale))
            assertFalse(drag.isActive)
        }
    }

    @Test fun projectionKeepsSavedSiblingsAndAppendsNewItemsWithoutDuplicatesOrCrossLevelIds() {
        val source = scope().copy(items = scope().items + KnowledgeDirectoryOrderItem("new-page", true))
        assertEquals(listOf("legacy", "page", "folder", "new-page"),
            knowledgeDirectoryOrderedIds(source, listOf("removed", "legacy", "legacy", "other-level", "page")))
        assertEquals(source.items.map { it.id }, knowledgeDirectoryOrderedIds(source, emptyList()))
        val repeated = source.copy(items = source.items + source.items.first())
        assertEquals(source.items.map { it.id }, knowledgeDirectoryOrderedIds(repeated, emptyList()))
        assertEquals(listOf("new-page", "page", "folder", "legacy"),
            knowledgeDirectoryOrderedIds(repeated, listOf("removed", "new-page", "new-page", "page")))
    }

    @Test fun trivialMembershipCannotNeedOrderButGrowthRestoresDurablePreference() {
        val full = scope()
        val saved = listOf("legacy", "folder", "page")
        val empty = full.copy(items = emptyList())
        val single = full.copy(items = full.items.take(1))
        assertFalse(empty.requiresStoredOrder)
        assertFalse(single.requiresStoredOrder)
        assertTrue(full.requiresStoredOrder)
        assertTrue(full.copy(canReorder = false).requiresStoredOrder)
        assertEquals(emptyList<String>(), knowledgeDirectoryOrderedIds(empty, saved))
        assertEquals(listOf("page"), knowledgeDirectoryOrderedIds(single, saved))
        assertEquals(saved, knowledgeDirectoryOrderedIds(full, saved))
        assertNull(KnowledgeDirectoryDragSession.start(single, listOf("page"), "page"))
    }

    @Test fun sameLevelReleaseProducesOnePermutationAndConsumesTheSession() {
        val source = scope()
        val drag = session(source)
        assertTrue(drag.move(source, "legacy"))
        assertEquals(listOf("folder", "legacy", "page"), drag.previewIds)
        assertEquals(listOf("folder", "legacy", "page"), drag.finish(source))
        assertNull(drag.finish(source))
        assertFalse(drag.move(source, "folder"))
        assertEquals(listOf("page", "folder", "legacy"), source.items.map { it.id })
    }

    @Test fun frozenIndexedPreviewMatchesTheOldExactPermutationInBothDirections() {
        for (count in 2..12) {
            val ids = (0 until count).map { "row-$it" }
            val original = scope().copy(items = ids.map { KnowledgeDirectoryOrderItem(it, true) }.reversed())
            val sameMembershipDifferentDefault = original.copy(items = original.items.reversed())
            for (dragged in ids) {
                val input = ids.toMutableList()
                val session = requireNotNull(KnowledgeDirectoryDragSession.start(original, input, dragged))
                input.reverse() // The drag owns the initial visible order, not the caller's list.
                val expected = ids.toMutableList()
                for (target in ids + ids.asReversed() + listOf(ids.last(), ids.first(), dragged)) {
                    val previous = session.previewIds
                    val snapshot = expected.toList()
                    val from = expected.indexOf(dragged)
                    val to = expected.indexOf(target)
                    if (from != to) expected.add(to, expected.removeAt(from))
                    assertEquals(from != to, session.move(sameMembershipDifferentDefault, target))
                    assertEquals(snapshot, previous) // Older lazy item providers retain the old projection.
                    assertEquals(expected, session.previewIds)
                    expected.forEachIndexed { index, id -> assertEquals(index, session.indexInPreview(id)) }
                    assertEquals(-1, session.indexInPreview("foreign-depth"))
                    assertSame(session.previewIds, session.previewIds)
                    if (from == to) assertSame(previous, session.previewIds)
                }
                assertEquals(expected.takeIf { it != ids }, session.finish(original))
            }
        }
    }

    @Test fun inverseDoesNotAdmitMissingIdOrInPlacePermissionChanges() {
        val mutableItems = scope().items.toMutableList()
        val source = scope().copy(items = mutableItems)
        val drag = session(source)
        mutableItems[0] = mutableItems.first().copy(canDrag = false)
        assertFalse(drag.move(source, "legacy"))
        assertFalse(drag.isActive)
        assertNull(drag.finish(source))

        val ordinary = session()
        val initial = ordinary.previewIds
        assertEquals(-1, ordinary.indexInPreview("missing"))
        assertTrue(ordinary.isActive)
        assertFalse(ordinary.move(scope(), "missing"))
        assertFalse(ordinary.isActive)
        assertSame(initial, ordinary.previewIds)
        assertNull(ordinary.finish(scope()))
    }

    @Test fun cancelAfterMovingNeverReturnsACommitAndRestoresThePreview() {
        val drag = session()
        drag.move(scope(), "legacy")
        drag.cancel()
        assertFalse(drag.isActive)
        assertEquals(listOf("page", "folder", "legacy"), drag.previewIds)
        assertNull(drag.finish(scope()))
        assertFalse(drag.move(scope(), "folder"))
    }

    @Test fun unchangedAndReturnedToOriginalPositionsDoNotCommit() {
        assertNull(session().finish(scope()))
        val drag = session()
        assertFalse(drag.move(scope(), "page"))
        assertTrue(drag.move(scope(), "legacy"))
        assertTrue(drag.move(scope(), "folder"))
        assertNull(drag.finish(scope()))
    }

    @Test fun staleWorkspaceParentPathMembershipAndPermissionsRejectReleaseAndWrite() {
        val original = scope()
        val changed = listOf(original.copy(workspaceKey = "workspace-b"), original.copy(parentId = "other"),
            original.copy(parentPathIds = listOf("other-ancestor", "parent")), original.copy(canReorder = false),
            original.copy(items = original.items.dropLast(1)),
            original.copy(items = original.items + KnowledgeDirectoryOrderItem("new", true)),
            original.copy(items = original.items.map { if (it.id == "page") it.copy(canDrag = false) else it }))
        changed.forEach { current ->
            val drag = session(original)
            drag.move(original, "legacy")
            assertNull(drag.finish(current))
            var writes = 0
            assertNull(persistKnowledgeDirectoryOrder(original, current, original.items.map { it.id }.reversed()) { writes++; true })
            assertEquals(0, writes)
            val moving = session(original)
            assertFalse(moving.move(current, "legacy"))
            assertFalse(moving.isActive)
            assertNull(moving.finish(original))
        }
    }

    @Test fun readOnlyEmptySingleUnknownAndMalformedItemsCannotStartDragging() {
        val source = scope()
        val ids = source.items.map { it.id }
        assertNull(KnowledgeDirectoryDragSession.start(source.copy(canReorder = false), ids, "page"))
        assertNull(KnowledgeDirectoryDragSession.start(source.copy(items = source.items.map { it.copy(canDrag = false) }), ids, "page"))
        assertNull(KnowledgeDirectoryDragSession.start(source.copy(items = emptyList()), emptyList(), "page"))
        assertNull(KnowledgeDirectoryDragSession.start(source.copy(items = source.items.take(1)), listOf("page"), "page"))
        assertNull(KnowledgeDirectoryDragSession.start(source, ids, "unknown"))
        assertNull(KnowledgeDirectoryDragSession.start(source, listOf("page", "page", "legacy"), "page"))
        assertNull(KnowledgeDirectoryDragSession.start(source.copy(items = source.items + source.items.first()), ids, "page"))
        listOf(source.copy(canReorder = false), source.copy(items = source.items.map { it.copy(canDrag = false) })).forEach { protected ->
            assertNull(persistKnowledgeDirectoryOrder(protected, protected, ids.reversed()) {
                fail("Protected scopes must never reach storage."); true
            })
        }
    }

    @Test fun failedDurableWriteNeverPublishesAndInvalidOrdersNeverReachTheWriter() {
        val source = scope()
        val proposed = listOf("folder", "legacy", "page")
        var published = source.items.map { it.id }
        var attempts = 0
        persistKnowledgeDirectoryOrder(source, source, proposed) { attempts++; false }?.let { published = it }
        assertEquals(1, attempts)
        assertEquals(listOf("page", "folder", "legacy"), published)
        listOf(listOf("page", "folder"), listOf("page", "page", "legacy"), listOf("page", "folder", "foreign")).forEach { ids ->
            assertNull(persistKnowledgeDirectoryOrder(source, source, ids) { attempts++; true })
        }
        assertNull(persistKnowledgeDirectoryOrder(source, null, proposed) { attempts++; true })
        assertEquals(1, attempts)
        assertEquals(proposed, persistKnowledgeDirectoryOrder(source, source, proposed) { true })
    }

    @Test fun storageExceptionCannotPublishAnOrder() {
        val original = scope().items.map { it.id }
        var published = original
        try {
            persistKnowledgeDirectoryOrder(scope(), scope(), original.reversed()) { throw java.io.IOException("disk unavailable") }
                ?.let { published = it }
            fail("Storage errors must reach the caller.")
        } catch (_: java.io.IOException) { }
        assertEquals(original, published)
    }

    @Test fun contentDrivenDefaultOrderChangeDoesNotInvalidateManualOrderOrGesture() {
        val source = scope()
        val current = source.copy(items = source.items.reversed())
        assertTrue(source.isSameSnapshot(current))
        assertEquals(listOf("legacy", "page", "folder"),
            knowledgeDirectoryOrderedIds(current, listOf("legacy", "page", "folder")))
        val drag = session(source)
        drag.move(source, "legacy")
        assertEquals(listOf("folder", "legacy", "page"), drag.finish(current))
    }

    @Test fun scopeFactoryPreservesContentTimesHistoryAndRejectsProtectedOrDamagedLocations() {
        fun page(id: String, parent: String? = null, locked: Boolean = false, folder: Boolean = false) = NoteEntry(
            id = id, kind = NoteEntryKind.DOCUMENT, title = id, content = "unchanged body",
            createdAtEpochMillis = 100, updatedAtEpochMillis = 200,
            revisions = listOf(NoteRevisionSnapshot(id = "revision-$id")),
            versions = listOf(NoteVersionSnapshot(id = "version-$id")),
            document = NoteDocument(knowledge = buildJsonObject {
                put("version", 1); if (parent != null) put("parentId", parent); put("locked", locked)
                if (folder) put("properties", buildJsonObject {
                    put(KNOWLEDGE_CONTAINER_KIND_PROPERTY, buildJsonObject { put("kind", "text"); put("value", "folder") })
                })
            }))
        val notes = listOf(page("parent"), page("page", "parent"), page("folder", "parent", folder = true), page("locked", locked = true),
            page("orphan", "missing"), page("readonly-child", "locked"))
        val before = notes.toList()
        val index = buildKnowledgeHierarchy(notes, listOf(NoteFolder(id = "legacy", name = "Legacy")))
        val source = knowledgeDirectoryOrderScope(index, "workspace-a", "parent")
        val drag = requireNotNull(KnowledgeDirectoryDragSession.start(source, source.items.map { it.id }, "page"))
        drag.move(source, "folder")
        assertNotNull(drag.finish(source))
        assertEquals(before, notes)
        notes.forEach { assertSame(it, index.nodes.getValue(it.id).note) }
        assertFalse(knowledgeDirectoryOrderScope(index, "workspace-a", "locked").canReorder)
        assertFalse(knowledgeDirectoryOrderScope(index, "workspace-a", "missing").canReorder)
        assertFalse(knowledgeDirectoryOrderScope(index, "workspace-a", "readonly-child").canReorder)
        assertFalse(knowledgeDirectoryOrderScope(index, "workspace-a", "parent", canInteract = false).canReorder)
        val root = knowledgeDirectoryOrderScope(index, "workspace-a", null)
        assertFalse(root.items.first { it.id == "locked" }.canDrag)
        assertFalse(root.items.first { it.id == "orphan" }.canDrag)
        assertTrue(root.items.first { it.id == "legacy" }.canDrag)
        // Compare the shared proof with the authoritative per-node location
        // on all scopes, including inaccessible and damaged paths.
        for (parent in listOf<String?>(null, "missing") + index.nodes.keys) {
            val projected = knowledgeDirectoryOrderScope(index, "workspace-a", parent)
            assertEquals(parent?.let { index.breadcrumbs(it).map { node -> node.id } }.orEmpty(), projected.parentPathIds)
            assertEquals(index.children(parent).map { node ->
                KnowledgeDirectoryOrderItem(node.id, node.writable && index.location(node.id).issue == null)
            }, projected.items)
            // Oracle: the old scope-wide membership, including stale IDs rendered after moving.
            for (interactive in listOf(true, false)) {
                val visibleScope = knowledgeDirectoryOrderScope(index, "workspace-a", parent, interactive)
                val previous = visibleScope.items.filter { it.canDrag }.mapTo(hashSetOf()) { it.id }
                for (visibleCount in listOf(0, 1, 2, 512)) for (row in index.nodes.values) {
                    assertEquals(visibleScope.canReorder && visibleCount > 1 && row.id in previous,
                        visibleScope.hasVisibleDragHandle(index, row, visibleCount))
                }
            }
            val loc = parent?.let(index::location)
            val validParent = parent == null || (loc?.available == true && loc.issue == null)
            assertEquals(validParent && index.mayCreateInside(parent), projected.canReorder)
        }
    }
}
"####;
