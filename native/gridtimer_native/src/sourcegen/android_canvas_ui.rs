// 3.0.3.153 - 画布按连线、选中、拖动分层，模板和列表可一起滚动。
// 3.0.3.152 - 画布入口改由首页工具栏呈现。
// v3.0.2.15 - Settle programmed canvas motion with a critically damped spring.
// v3.0.2 - Readable DeepSeek answers, exact local result cards and source-first navigation.
// v3.0.1 - Render canvas QA as a real full-screen route for reliable IME layout and safe interactions.
// v3.0.1 - Recover explicit question scope, safe exit, reliable new-answer position, and precise payment intent.
// v3.0 - Full-screen canvas conversation, compact composer, evidence navigation and exact-money summaries.
// v2.13.5.13 - Canvas-grounded AI queries, location affordances and encrypted history.
// v2.13.5.11 - Animate only programmed canvas camera movements; keep direct gestures immediate.
// v2.13.5.7 - 恢复客户原始金额输入，在编辑客户中直接进入逐笔收款记录。
// v2.13.5.6 - 独立款项项目与逐笔收款票据，历史汇总不丢失。
// v2.13.5.5 - 客户卡片展示独立人民币收付款，旧卡片无损打开。
// v2.23.4.12 Android - Stabilize canvas pan and card drag through save acknowledgement.
// v2.22.49.7 Android - Reuse edge geometry and draw buffers; isolate gesture zoom recomposition.
// v2.22.49.6 Android - Keep multi-canvas creation and selection visible and guard capacity.
// v2.22.49.5 Android - Reuse committed graph lists when applying validated viewport replies.
// v2.22.49.4 Android - Touch canvas UI emitted from the Rust source tree.
pub const PATH: &str = "com/ofairyo/gridtimer/ui/KnowledgeCanvasScreen.kt";
pub const TEST_PATH: &str = "com/ofairyo/gridtimer/ui/KnowledgeCanvasTest.kt";
pub const TEST_CONTENTS: &str = r####"package com.ofairyo.gridtimer.ui

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.unit.IntSize
import com.ofairyo.gridtimer.data.*
import org.junit.Assert.*
import org.junit.Test
import kotlinx.coroutines.Dispatchers
import kotlinx.serialization.json.*
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

class KnowledgeCanvasTest {
    private class Backend : CanvasBackend {
        val entered = CountDownLatch(1); val release = CountDownLatch(1); val closed = CountDownLatch(1)
        var fail = false
        var commandReply: String? = null
        var openedWorkspace = ""
        var commandedToken = ""
        var initial = """{"ok":true,"token":"bound-account","revision":0,"canvas":{"id":"board","title":"Board","centerX":0,"centerY":0,"zoom":1,"nodes":[],"edges":[]},"canvases":[{"id":"board","title":"Board"}]}"""
        override fun open(root: String, workspace: String): String { openedWorkspace=workspace; return initial }
        override fun command(token: String, request: String): String {
            commandedToken=token; entered.countDown(); check(release.await(5,TimeUnit.SECONDS))
            return if(fail) """{"ok":false,"error":"disk full"}""" else commandReply ?: initial.replace("\"revision\":0","\"revision\":1")
        }
        override fun close(token: String) { commandedToken=token; closed.countDown() }
    }
    private fun awaitReady(model: KnowledgeCanvasModel) {
        val deadline=System.nanoTime()+TimeUnit.SECONDS.toNanos(5)
        while(model.busy && System.nanoTime()<deadline) Thread.sleep(1)
        assertFalse("canvas worker timed out",model.busy)
    }
    @Test fun closingTheScreenDrainsAnAcceptedWriteBeforeReleasingItsAccountSession() {
        val backend=Backend(); val model=KnowledgeCanvasModel("root","account-a",backend,Dispatchers.Unconfined,Dispatchers.IO)
        awaitReady(model)
        assertTrue(model.submit(buildJsonObject { put("op","view") }))
        assertTrue(backend.entered.await(5,TimeUnit.SECONDS))
        model.close()
        assertFalse(backend.closed.await(50,TimeUnit.MILLISECONDS))
        backend.release.countDown()
        assertTrue(backend.closed.await(5,TimeUnit.SECONDS))
        assertEquals("account-a",backend.openedWorkspace); assertEquals("bound-account",backend.commandedToken)
        assertEquals(1L,model.reply?.revision)
    }
    @Test fun failedSaveKeepsThePreviousCommittedStateAndDoesNotReportSuccess() {
        val backend=Backend().apply { fail=true; release.countDown() }
        val model=KnowledgeCanvasModel("root","account-a",backend,Dispatchers.Unconfined,Dispatchers.IO)
        awaitReady(model); val committed=model.reply
        assertTrue(model.submit(buildJsonObject { put("op","addNote") }))
        awaitReady(model)
        assertSame(committed,model.reply); assertFalse(model.lastSucceeded); assertTrue(model.error.isNotBlank())
        model.close(); assertTrue(backend.closed.await(5,TimeUnit.SECONDS))
    }
    @Test fun gesturesAreVisuallyQuietWithoutRelaxingTheMutationGate() {
        val backend = Backend()
        val model = KnowledgeCanvasModel("root", "account-a", backend, Dispatchers.Unconfined, Dispatchers.IO)
        awaitReady(model)
        val gesture = buildJsonObject { put("op", "gesture"); put("viewX", 8); put("viewY", 9); put("zoom", 1) }
        assertTrue(model.submit(gesture))
        assertTrue(backend.entered.await(5, TimeUnit.SECONDS))
        assertTrue(model.busy)
        assertTrue(model.state.value.quietGesture)
        assertFalse(model.submit(gesture))
        backend.release.countDown()
        awaitReady(model)
        assertFalse(model.state.value.quietGesture)
        assertTrue(model.lastSucceeded)
        model.close()
    }
    @Test fun regularEditsStillExposeTheSavingState() {
        val backend = Backend()
        val model = KnowledgeCanvasModel("root", "account-a", backend, Dispatchers.Unconfined, Dispatchers.IO)
        awaitReady(model)
        assertTrue(model.submit(buildJsonObject { put("op", "addNote") }))
        assertTrue(backend.entered.await(5, TimeUnit.SECONDS))
        assertTrue(model.busy)
        assertFalse(model.state.value.quietGesture)
        backend.release.countDown()
        awaitReady(model)
        model.close()
    }
    @Test fun dragPreviewKeepsCardAndIncidentEdgesAtTheSamePositionOnAck() {
        val original = node("a", 100f, 250f)
        val acknowledged = original.copy(x = 165f, y = 300f)
        val preview = CanvasDragPreview("a", 165f, 300f)
        assertEquals(Offset(65f, 50f), preview.offset(original))
        assertEquals(Offset.Zero, preview.offset(acknowledged))
        assertEquals(165f, original.x + preview.offset(original).x, 0f)
        assertEquals(165f, acknowledged.x + preview.offset(acknowledged).x, 0f)
    }
    @Test fun busyOrClosedCanvasCannotQueueAnotherMutation() {
        val backend=Backend(); val model=KnowledgeCanvasModel("root","account-a",backend,Dispatchers.Unconfined,Dispatchers.IO)
        awaitReady(model)
        val request=buildJsonObject { put("op","view") }
        assertTrue(model.submit(request)); assertFalse(model.submit(request))
        model.close(); assertFalse(model.submit(request)); backend.release.countDown()
        assertTrue(backend.closed.await(5,TimeUnit.SECONDS))
    }
    @Test fun customerMoneyFieldsDecodeOldCardsAndFormatCents() {
        val old = """{"id":"client","kind":"client","pageId":"","text":"旧客户\n备注","x":0,"y":0,"width":192,"height":132,"color":"blue"}"""
        val decoded = Json.decodeFromString<CanvasNode>(old)
        assertNull(decoded.paidCents); assertNull(decoded.pendingCents)
        assertTrue(decoded.charges.isEmpty())
        val revised = decoded.copy(paidCents = 150025L, pendingCents = 50L)
        val restored = Json.decodeFromString<CanvasNode>(Json.encodeToString(CanvasNode.serializer(), revised))
        assertEquals(revised, restored)
        assertEquals("¥1,500.25", canvasYuan(restored.paidCents))
        assertEquals("¥0.50", canvasYuan(restored.pendingCents))
        assertEquals("1500.25", canvasMoneyDraft(restored.paidCents))
        assertTrue(canvasMoneyValid(""))
        assertTrue(canvasMoneyValid("999999999.99"))
        assertFalse(canvasMoneyValid("1.123"))
        assertFalse(canvasMoneyValid("-1"))
    }
    @Test fun clientInstallmentsDisplayAsTotalsAndKeepLegacySummary() {
        val node = node("paid").copy(kind="client", paidCents=56000L, pendingCents=66000L,
            charges=listOf(CanvasCharge("charge", "服务费", 122000L, "石家庄", "", "",
                listOf(CanvasReceipt("first", 56000L, "2026-11-13", "线上", "微信", "")))))
        assertEquals(112000L, canvasClientPaid(node))
        assertEquals(132000L, canvasClientPending(node))
        assertEquals("已支付 ¥1,120.00\n待支付 ¥1,320.00", canvasClientPaymentSummary(node))
        assertEquals(1L, canvasEnteredCents("0.01"))
        assertNull(canvasEnteredCents(""))
    }
    private fun node(id: String, x: Float = 0f, y: Float = 0f) = CanvasNode(id,"note","","card",x,y,256f,168f,"blue")
    private fun boardReply(count: Int, active: Int, revision: Long) = Json.encodeToString(CanvasReply.serializer(), CanvasReply(ok=true, token="bound-account", revision=revision,
        canvas=CanvasBoard("b$active","Board $active",0f,0f,1f,emptyList(),emptyList()),
        canvases=List(count) { CanvasSummary("b$it","Board $it") }))
    @Test fun creationDisablesWhileSavingAndAtTheBoardLimit() {
        val backend=Backend().apply { initial=boardReply(127,0,0); commandReply=boardReply(128,127,1) }
        val model=KnowledgeCanvasModel("root","account-a",backend,Dispatchers.Unconfined,Dispatchers.IO)
        awaitReady(model); assertTrue(model.canCreateBoard)
        assertTrue(model.submit(buildJsonObject { put("op","new"); put("title","Next") }))
        assertTrue(backend.entered.await(5,TimeUnit.SECONDS)); assertFalse(model.canCreateBoard)
        backend.release.countDown(); awaitReady(model)
        assertEquals(128,model.reply!!.canvases.size); assertFalse(model.canCreateBoard)
        assertFalse(model.submit(buildJsonObject { put("op","new"); put("title","Overflow") }))
        model.close(); assertTrue(backend.closed.await(5,TimeUnit.SECONDS))
    }
    @Test fun createAndSwitchKeepBothBoardsAndFailedSwitchKeepsTheCommittedBoard() {
        val backend=Backend().apply { initial=boardReply(1,0,0); commandReply=boardReply(2,1,1); release.countDown() }
        val model=KnowledgeCanvasModel("root","account-a",backend,Dispatchers.Unconfined,Dispatchers.IO)
        awaitReady(model); assertTrue(model.canCreateBoard)
        assertTrue(model.submit(buildJsonObject { put("op","new"); put("title","Second") })); awaitReady(model)
        assertEquals("b1",model.reply!!.canvas!!.id); assertEquals(listOf("b0","b1"),model.reply!!.canvases.map { it.id })
        val committed=model.reply; backend.fail=true
        val switch=buildJsonObject { put("op","switch"); put("id","b0") }
        assertTrue(model.submit(switch)); awaitReady(model)
        assertSame(committed,model.reply); assertFalse(model.lastSucceeded)
        backend.fail=false; backend.commandReply=boardReply(2,0,2)
        assertTrue(model.submit(switch)); awaitReady(model)
        assertEquals("b0",model.reply!!.canvas!!.id); assertEquals(2,model.reply!!.canvases.size); assertTrue(model.lastSucceeded)
        model.close(); assertTrue(backend.closed.await(5,TimeUnit.SECONDS))
    }
    private fun committed() = CanvasReply(ok=true, token="account", revision=4, canvas=CanvasBoard("board","Board",0f,0f,1f,listOf(node("a"),node("b")),listOf(CanvasEdge("edge","a","b"))))
    private fun viewportReply() = CanvasReply(ok=true, token="account", revision=5, baseRevision=4, viewport=CanvasViewReply("board",20f,30f,0.8f),canUndo=true)
    @Test fun viewportReplyReusesCommittedCardsAndConnectionsAndUpdatesHistoryState() {
        val previous=committed(); val merged=mergeCanvasReply(previous,viewportReply())!!
        assertSame(previous.canvas!!.nodes,merged.canvas!!.nodes); assertSame(previous.canvas.edges,merged.canvas.edges)
        assertEquals(20f,merged.canvas.centerX,0f); assertEquals(5L,merged.revision); assertTrue(merged.canUndo)
    }
    @Test fun viewportReplyRejectsAnotherAccountBoardOrRevisionAndInvalidCoordinates() {
        val previous=committed(); val next=viewportReply()
        assertNull(mergeCanvasReply(null,next))
        assertNull(mergeCanvasReply(previous,next.copy(token="other")))
        assertNull(mergeCanvasReply(previous,next.copy(baseRevision=3)))
        assertNull(mergeCanvasReply(previous,next.copy(revision=3)))
        assertNull(mergeCanvasReply(previous,next.copy(viewport=next.viewport!!.copy(id="other"))))
        assertNull(mergeCanvasReply(previous,next.copy(viewport=next.viewport!!.copy(zoom=Float.NaN))))
        assertNull(mergeCanvasReply(previous,next.copy(viewport=next.viewport!!.copy(centerX=300000f))))
    }
    @Test fun workerAcceptsCompactSaveAndRejectsUnrelatedCompactAcknowledgement() {
        val backend=Backend().apply { release.countDown(); commandReply="""{"ok":true,"token":"bound-account","revision":1,"baseRevision":0,"viewport":{"id":"board","centerX":10,"centerY":20,"zoom":1}}""" }
        val model=KnowledgeCanvasModel("root","account-a",backend,Dispatchers.Unconfined,Dispatchers.IO)
        awaitReady(model); val initial=model.reply!!
        assertTrue(model.submit(buildJsonObject { put("op","view") })); awaitReady(model)
        assertTrue(model.lastSucceeded); assertSame(initial.canvas!!.nodes,model.reply!!.canvas!!.nodes)
        val committed=model.reply
        backend.commandReply=backend.commandReply!!.replace("\"bound-account\"","\"foreign-account\"")
        assertTrue(model.submit(buildJsonObject { put("op","view") })); awaitReady(model)
        assertFalse(model.lastSucceeded); assertSame(committed,model.reply)
        model.close(); assertTrue(backend.closed.await(5,TimeUnit.SECONDS))
    }
    @Test fun overviewContainsAllCardsAndPreservesLegacyZoomBounds() {
        val nodes = listOf(node("far-left",-9000f,-4000f),node("far-right",12000f,9000f))
        val area = IntSize(400,700)
        val overview = fitCanvasOverview(nodes,area)
        nodes.forEach { n ->
            val a = overview.screenAt(Offset(n.x,n.y))
            val b = overview.screenAt(Offset(n.x+n.width,n.y+n.height))
            assertTrue(a.x >= 23f && a.y >= 23f)
            assertTrue(b.x <= area.width-23f && b.y <= area.height-23f)
            val roundTrip = overview.worldAt(a)
            assertEquals(n.x,roundTrip.x,0.02f)
            assertEquals(n.y,roundTrip.y,0.02f)
        }
        val empty = fitCanvasOverview(emptyList(),area)
        assertTrue(empty.scale > 0f)
    }
    @Test fun zoomKeepsTheTouchedWorldPointUnderTheMovingFingers() {
        val size = IntSize(1080,1800)
        val view = CanvasViewport(300f,120f,0.9f)
        val touch = Offset(220f,460f); val pan = Offset(50f,-30f)
        val before = view.world(touch,size,3f)
        val after = view.transformed(touch,pan,1.8f,size,3f).world(touch+pan,size,3f)
        assertEquals(before.x,after.x,0.001f); assertEquals(before.y,after.y,0.001f)
    }
    @Test fun zoomLimitsCannotProduceInvalidCoordinates() {
        val size=IntSize(600,800); val view=CanvasViewport(0f,0f,1f)
        assertEquals(2.5f,view.transformed(Offset.Zero,Offset.Zero,100f,size,2f).zoom,0f)
        assertEquals(0.01f,view.transformed(Offset.Zero,Offset.Zero,0.001f,size,2f).zoom,0f)
        assertEquals(view,view.transformed(Offset.Zero,Offset.Zero,Float.NaN,size,2f))
        assertEquals(view,view.transformed(Offset.Zero,Offset(Float.NaN,0f),1f,size,2f))
    }
    @Test fun overviewZoomGridStaysBoundedAndSmallMarkersRemainSelectable() {
        val step = canvasGridStep(0.01f, 3f)
        assertTrue(step * 0.01f * 3f >= 20f)
        assertTrue(step * 0.01f * 3f < 40f)
        assertEquals(32f, canvasGridStep(1f,3f), 0f)
        val nodes = listOf(node("a",0f,0f),node("b",4000f,0f))
        val center = Offset(128f,84f)
        assertEquals("a",canvasHitAtZoom(nodes,center + Offset(650f,0f),0.01f)?.id)
        assertNull(canvasHitAtZoom(nodes,center + Offset(2500f,2500f),0.01f))
        assertNull(canvasHitAtZoom(nodes,center + Offset(650f,0f),1f))
    }
    @Test fun selectionChoosesTheTopCardAndRejectsEmptySpace() {
        val nodes=listOf(node("back"),node("front",20f,20f))
        assertEquals("front",canvasHit(nodes,Offset(50f,50f))?.id)
        assertNull(canvasHit(nodes,Offset(-1f,-1f)))
        assertEquals("back",canvasHit(nodes,Offset(0f,0f))?.id)
    }
    @Test fun viewportCullsOffscreenCardsButKeepsPartiallyVisibleOnes() {
        val view=CanvasViewport(0f,0f,1f); val size=IntSize(400,600)
        assertFalse(canvasVisible(node("far",10000f,10000f),view,size,2f))
        assertTrue(canvasVisible(node("partial",99f,0f),view,size,2f))
        assertFalse(canvasVisible(node("outside",101f,0f),view,size,2f))
    }
    @Test fun visibleConnectionsKeepCrossingEdgesAndRejectMissingOrCoincidentEndpoints() {
        val nodes=listOf(node("left",-1000f,-84f),node("right",1000f,-84f))
        val edge=CanvasEdge("crossing","left","right")
        val renderer=CanvasEdgeRenderer(nodes,listOf(edge))
        assertTrue(renderer.updateVisible(-100f,-100f,100f,100f,null,Offset.Zero)>0)
        assertEquals(0,renderer.updateVisible(-100f,1000f,100f,1200f,null,Offset.Zero))
        assertEquals(0,CanvasEdgeRenderer(nodes,listOf(edge.copy(to="missing"))).updateVisible(-2000f,-2000f,2000f,2000f,null,Offset.Zero))
        assertEquals(0,CanvasEdgeRenderer(listOf(node("left"),node("right")),listOf(edge)).updateVisible(-2000f,-2000f,2000f,2000f,null,Offset.Zero))
    }
    @Test fun draggingUpdatesIncidentConnectionsAndCancellingRestoresTheSavedGeometry() {
        val nodes=listOf(node("a"),node("b",1000f),node("c",0f,1000f),node("d",1000f,1000f))
        val renderer=CanvasEdgeRenderer(nodes,listOf(CanvasEdge("ab","a","b"),CanvasEdge("cd","c","d")))
        val buffer=renderer.visibleLines
        fun frame(drag: String? = null, delta: Offset = Offset.Zero) = renderer.updateVisible(-5000f,-5000f,5000f,5000f,drag,delta)
        val count=frame(); assertTrue(count>0); val saved=buffer.copyOf(count)
        assertEquals(count,frame("a",Offset(300f,250f)))
        assertSame(buffer,renderer.visibleLines)
        assertFalse(saved.take(count/2)==buffer.take(count/2))
        assertArrayEquals(saved.copyOfRange(count/2,count),buffer.copyOfRange(count/2,count),0f)
        assertTrue(buffer.take(count).all { it.isFinite() })
        assertEquals(count,frame()); assertArrayEquals(saved,buffer.copyOf(count),0f)
        // Drag an endpoint into a previously empty viewport, then leave without committing.
        assertEquals(0,renderer.updateVisible(0f,3000f,2000f,3200f,null,Offset.Zero))
        assertTrue(renderer.updateVisible(0f,3000f,2000f,3200f,"a",Offset(0f,3200f))>0)
        assertEquals(0,renderer.updateVisible(0f,3000f,2000f,3200f,null,Offset.Zero))
    }
    @Test fun encryptedPagePreviewsNeverExposeAnUnlockedCopy() {
        val secret = NoteEntry(id="sealed",title="secret title",content="secret body",encryption=NoteEncryptionEnvelope(keyId="key"),encryptionUnlocked=true)
        val preview=canvasPageLabel(secret)
        assertFalse(preview.toString().contains("secret"))
        assertEquals(canvasPageLabel(secret.copy(encryptionUnlocked=false)),preview)
    }
    @Test fun deletedPagesNeverLeakTheirOldPreview() {
        val deleted=NoteEntry(id="deleted",title="private removed title",content="private removed body",deletedAtEpochMillis=1L)
        assertEquals(canvasPageLabel(null),canvasPageLabel(deleted))
        assertFalse(canvasPageLabel(deleted).toString().contains("private"))
    }
}
"####;

pub fn render(path: &str, source: &str) -> Result<String, String> {
    if !path.ends_with("/NoteStudioSheet.kt") {
        return Ok(source.to_owned());
    }
    let replacements = [
        ("    var knowledgeDialogVisible by remember { mutableStateOf(false) }", "    var knowledgeDialogVisible by remember { mutableStateOf(false) }\n    val canvasWorkspaceKey = LocalNoteMediaWorkspaceKey.current\n    var canvasVisible by rememberSaveable(canvasWorkspaceKey) { mutableStateOf(false) }"),
        ("    LaunchedEffect(selectedNoteId != null) {\n        onEditingStateChange(selectedNoteId != null)\n    }", "    LaunchedEffect(selectedNoteId != null, canvasVisible) {\n        onEditingStateChange(selectedNoteId != null || canvasVisible)\n    }"),
        ("    val noteStudioContent: @Composable () -> Unit = {\n        AnimatedContent", "    val noteStudioContent: @Composable () -> Unit = {\n        if (canvasVisible && selectedNoteId == null) {\n            KnowledgeCanvasScreen(appData = appData, syncSession = syncSession, onBack = { canvasVisible = false }, onOpenPage = { note ->\n                pendingCreatedNote = null\n                if (note.isEncryptionLocked()) { unlockTarget = note; unlockError = \"\" }\n                else { unlockedNote = null; selectedNoteId = note.id; searchLocateQuery = null }\n            }, onCreatePage = { title, onCreated ->\n                val newPageId = java.util.UUID.randomUUID().toString()\n                viewModel.knowledgeContainerAction(\"create_page\", newPageId, \"\", title, canvasWorkspaceKey) { ok, _ ->\n                    if (viewModel.currentWorkspaceKey() == canvasWorkspaceKey) onCreated(if (ok) newPageId else null)\n                }\n            })\n        } else AnimatedContent"),
        ("                    onSelectFolder = viewModel::selectNoteFolder,", "                    onOpenCanvas = { canvasVisible = true },\n                    onSelectFolder = viewModel::selectNoteFolder,"),
        ("    onAskKnowledge: () -> Unit,\n    onSelectFolder:", "    onAskKnowledge: () -> Unit,\n    onOpenCanvas: () -> Unit,\n    onSelectFolder:"),
    ];
    let mut result = source.to_owned();
    for (needle, replacement) in replacements {
        if !result.contains(needle) {
            return Err(format!("canvas integration anchor missing: {needle}"));
        }
        result = result.replacen(needle, replacement, 1);
    }
    Ok(result)
}

pub const CONTENTS: &str = r####"package com.ofairyo.gridtimer.ui

import android.graphics.Paint
import android.text.StaticLayout
import android.text.TextPaint
import android.text.Layout
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.Canvas
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.*
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Undo
import androidx.compose.material.icons.automirrored.rounded.Redo
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.*
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import com.ofairyo.gridtimer.data.*
import com.ofairyo.gridtimer.core.NativeOptimizerBridge
import kotlinx.coroutines.*
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.*
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.*
import kotlin.math.*

internal object KnowledgeCanvasNative {
    init { System.loadLibrary("gridtimer_native") }
    external fun open(root: String, workspace: String): String
    external fun command(token: String, request: String): String
    external fun close(token: String)
    external fun question(token: String, scope: String, focus: String, query: String): String
}

internal interface CanvasBackend {
    fun open(root: String, workspace: String): String
    fun command(token: String, request: String): String
    fun close(token: String)
}
private object DeviceCanvasBackend : CanvasBackend {
    override fun open(root: String, workspace: String) = KnowledgeCanvasNative.open(root,workspace)
    override fun command(token: String, request: String) = KnowledgeCanvasNative.command(token,request)
    override fun close(token: String) = KnowledgeCanvasNative.close(token)
}

@Serializable internal data class CanvasReceipt(val id: String, val amountCents: Long, val receivedOn: String, val location: String, val channel: String, val note: String, val historical: Boolean = false)
@Serializable internal data class CanvasCharge(val id: String, val title: String, val totalCents: Long, val serviceLocation: String, val dueOn: String, val note: String, val receipts: List<CanvasReceipt> = emptyList())
@Serializable internal data class CanvasNode(val id: String, val kind: String, val pageId: String, val text: String, val x: Float, val y: Float, val width: Float, val height: Float, val color: String, val paidCents: Long? = null, val pendingCents: Long? = null, val charges: List<CanvasCharge> = emptyList())
@Serializable internal data class CanvasEdge(val id: String, val from: String, val to: String, val relation: String? = null)
@Serializable internal data class CanvasBoard(val id: String, val title: String, val centerX: Float, val centerY: Float, val zoom: Float, val nodes: List<CanvasNode>, val edges: List<CanvasEdge>, val template: String = "blank")
@Serializable internal data class CanvasSummary(val id: String, val title: String, val template: String = "blank")
@Serializable internal data class CanvasViewReply(val id: String, val centerX: Float, val centerY: Float, val zoom: Float)
@Serializable internal data class CanvasReply(val ok: Boolean, val token: String = "", val revision: Long = 0, val canvas: CanvasBoard? = null, val canvases: List<CanvasSummary> = emptyList(), val canUndo: Boolean = false, val canRedo: Boolean = false, val warning: String = "", val error: String = "", val viewport: CanvasViewReply? = null, val baseRevision: Long? = null)
internal data class CanvasWorkerState(val reply: CanvasReply? = null, val busy: Boolean = true, val error: String = "", val serial: Int = 0, val lastSucceeded: Boolean = false, val quietGesture: Boolean = false)

internal fun mergeCanvasReply(previous: CanvasReply?, next: CanvasReply): CanvasReply? {
    if (!next.ok || next.token.isBlank()) return null
    if (previous != null && (next.token != previous.token || next.revision < previous.revision)) return null
    if (next.canvas != null) return next.takeIf { it.viewport == null && it.baseRevision == null }
    val view = next.viewport ?: return null
    val board = previous?.canvas ?: return null
    if (view.id != board.id || next.baseRevision != previous.revision) return null
    if (!view.centerX.isFinite() || !view.centerY.isFinite() || abs(view.centerX) > 250000f || abs(view.centerY) > 250000f || !view.zoom.isFinite() || view.zoom !in 0.01f..2.5f) return null
    return next.copy(canvas = board.copy(centerX = view.centerX, centerY = view.centerY, zoom = view.zoom), viewport = null, baseRevision = null)
}

// This worker outlives a composition only long enough to finish accepted writes.
// Closing drains the accepted command and releases its native account session.
internal class KnowledgeCanvasModel(root: String, workspace: String, private val backend: CanvasBackend = DeviceCanvasBackend, uiDispatcher: CoroutineDispatcher = Dispatchers.Main.immediate, private val workDispatcher: CoroutineDispatcher = Dispatchers.IO) {
    private val updates = MutableStateFlow(CanvasWorkerState())
    val state: StateFlow<CanvasWorkerState> = updates.asStateFlow()
    val canCreateBoard: Boolean
        get() {
            val current = updates.value
            return !closed && (!current.busy || current.quietGesture) && current.reply?.let { it.canvas != null && it.canvases.size < 128 } == true
        }
    var reply: CanvasReply?
        get() = updates.value.reply
        private set(value) { updates.value = updates.value.copy(reply = value) }
    var busy: Boolean
        get() = updates.value.busy
        private set(value) { updates.value = updates.value.copy(busy = value) }
    var error: String
        get() = updates.value.error
        private set(value) { updates.value = updates.value.copy(error = value) }
    var serial: Int
        get() = updates.value.serial
        private set(value) { updates.value = updates.value.copy(serial = value) }
    var lastSucceeded: Boolean
        get() = updates.value.lastSucceeded
        private set(value) { updates.value = updates.value.copy(lastSucceeded = value) }
    private var token = ""
    private var closed = false
    private val scope = CoroutineScope(SupervisorJob() + uiDispatcher)
    private val requests = Channel<JsonObject>(1)
    private val json = Json { ignoreUnknownKeys = false }
    init {
        scope.launch {
            try {
                accept(withContext(workDispatcher) { json.decodeFromString<CanvasReply>(backend.open(root, workspace)) })
                busy = false
                for (request in requests) {
                    try { accept(withContext(workDispatcher) { json.decodeFromString<CanvasReply>(backend.command(token, request.toString())) }) }
                    catch (failure: Exception) { lastSucceeded = false; error = "画布保存失败，请重试" }
                    finally { updates.value = updates.value.copy(busy = false, quietGesture = false, serial = updates.value.serial + 1) }
                }
            } catch (failure: Exception) { error = "画布载入失败，请返回后重试"; busy = false }
            catch (failure: LinkageError) { error = "画布组件不可用，请重新安装正式版本"; busy = false }
            finally {
                closed = true; busy = false; requests.close()
                if (token.isNotBlank()) withContext(NonCancellable + workDispatcher) { runCatching { backend.close(token) } }
                scope.cancel()
            }
        }
    }
    private fun accept(next: CanvasReply) {
        val accepted = mergeCanvasReply(reply, next)
        lastSucceeded = accepted != null
        if (accepted != null) { token = accepted.token; reply = accepted; error = accepted.warning }
        else error = next.error.ifBlank { "画布操作失败" }
    }
    fun submit(request: JsonObject): Boolean {
        if (closed || busy || reply?.canvas == null) return false
        if (request["op"]?.jsonPrimitive?.contentOrNull == "new" && !canCreateBoard) return false
        // Gesture saves still use the native persistence path, but the in-flight
        // transaction must not blink the header spinner or disable the toolbar.
        val quiet = request["op"]?.jsonPrimitive?.contentOrNull == "gesture"
        updates.value = updates.value.copy(busy = true, error = "", quietGesture = quiet)
        if (!requests.trySend(request).isSuccess) {
            updates.value = updates.value.copy(busy = false, quietGesture = false, error = "画布已关闭，请重新打开")
            return false
        }
        return true
    }
    fun close() { closed = true; requests.close() }
}

private fun canvasRequest(op: String, values: JsonObjectBuilder.() -> Unit = {}) = buildJsonObject { put("op", op); values() }

// Hold the intended card position in world coordinates. The drawing offset
// automatically approaches zero when the committed model receives that position.
internal data class CanvasDragPreview(val id: String, val x: Float, val y: Float) {
    fun offset(node: CanvasNode): Offset = Offset(x - node.x, y - node.y)
}

internal data class CanvasViewport(val x: Float, val y: Float, val zoom: Float) {
    fun world(screen: Offset, size: IntSize, density: Float): Offset = Offset(x, y) + (screen - Offset(size.width / 2f, size.height / 2f)) / (zoom * density)
    fun transformed(centroid: Offset, pan: Offset, factor: Float, size: IntSize, density: Float): CanvasViewport {
        if (!factor.isFinite() || factor <= 0 || !pan.x.isFinite() || !pan.y.isFinite()) return this
        val anchor = world(centroid, size, density)
        val nextZoom = (zoom * factor).coerceIn(0.01f, 2.5f)
        val next = anchor - (centroid + pan - Offset(size.width / 2f, size.height / 2f)) / (nextZoom * density)
        return CanvasViewport(next.x.coerceIn(-250000f, 250000f), next.y.coerceIn(-250000f, 250000f), nextZoom)
    }
}

internal fun canvasHit(nodes: List<CanvasNode>, point: Offset): CanvasNode? = nodes.asReversed().firstOrNull {
    point.x >= it.x && point.x <= it.x + it.width && point.y >= it.y && point.y <= it.y + it.height
}
// Keep the dot grid below a few thousand operations even at a one-percent world view.
internal fun canvasGridStep(zoom: Float, density: Float): Float {
    if (!zoom.isFinite() || zoom <= 0f || !density.isFinite() || density <= 0f) return 64f
    var step = if (zoom < 0.6f) 64f else 32f
    while (step * zoom * density < 20f) step *= 2f
    return step
}

internal fun canvasHitAtZoom(nodes: List<CanvasNode>, point: Offset, zoom: Float): CanvasNode? {
    canvasHit(nodes, point)?.let { return it }
    if (zoom >= 0.1f || !zoom.isFinite() || zoom <= 0f) return null
    val maxDistanceSquared = (12f / zoom).let { it * it }
    return nodes.asReversed().asSequence().map { node ->
        val deltaX = node.x + node.width / 2f - point.x
        val deltaY = node.y + node.height / 2f - point.y
        node to (deltaX * deltaX + deltaY * deltaY)
    }.filter { it.second <= maxDistanceSquared }.minByOrNull { it.second }?.first
}

internal fun canvasVisible(node: CanvasNode, viewport: CanvasViewport, size: IntSize, density: Float): Boolean {
    val halfWidth = size.width / (2f * viewport.zoom * density)
    val halfHeight = size.height / (2f * viewport.zoom * density)
    return node.x + node.width >= viewport.x - halfWidth && node.x <= viewport.x + halfWidth && node.y + node.height >= viewport.y - halfHeight && node.y <= viewport.y + halfHeight
}
// The overview can fit graphs even wider than the editable one-percent view.
internal data class CanvasOverviewTransform(val originX: Float, val originY: Float, val scale: Float) {
    fun screenAt(world: Offset): Offset = Offset(originX + world.x * scale, originY + world.y * scale)
    fun worldAt(screen: Offset): Offset = Offset((screen.x - originX) / scale, (screen.y - originY) / scale)
}
internal fun fitCanvasOverview(nodes: List<CanvasNode>, size: IntSize): CanvasOverviewTransform {
    val left = nodes.minOfOrNull { it.x } ?: -128f
    val right = nodes.maxOfOrNull { it.x + it.width } ?: 128f
    val top = nodes.minOfOrNull { it.y } ?: -84f
    val bottom = nodes.maxOfOrNull { it.y + it.height } ?: 84f
    val availableWidth = (size.width.toFloat() - 48f).coerceAtLeast(1f)
    val availableHeight = (size.height.toFloat() - 48f).coerceAtLeast(1f)
    val scale = min(availableWidth / (right - left).coerceAtLeast(1f),
        availableHeight / (bottom - top).coerceAtLeast(1f)).coerceAtLeast(0.000001f)
    return CanvasOverviewTransform(
        size.width / 2f - (left + right) / 2f * scale,
        size.height / 2f - (top + bottom) / 2f * scale,
        scale
    )
}
internal fun canvasPageLabel(note: NoteEntry?): Pair<String, String> = when {
    note == null || note.isDeleted() -> "页面不可用" to "页面已删除或尚未同步"
    note.encryption != null -> "已加密页面" to "打开页面后解锁"
    else -> note.displayTitle() to note.previewBody().take(300)
}

// A committed graph owns one bounded buffer. Pan/zoom only select cached lines;
// a drag recomputes incident edges in scratch space without changing the cache.
// Referral trees use short orthogonal connectors. Unrelated freehand links
// retain the original straight-line endpoints and arrow direction.
internal class CanvasEdgeRenderer(nodes: List<CanvasNode>, edges: List<CanvasEdge>) {
    private class Endpoints(val from: CanvasNode, val to: CanvasNode, val referral: Boolean)
    private val links: List<Endpoints>
    private val lines: FloatArray
    private val bounds: FloatArray
    private val scratchLines = FloatArray(20)
    private val scratchBounds = FloatArray(4)
    val visibleLines: FloatArray
    init {
        val index = nodes.associateBy { it.id }
        links = edges.mapNotNull { edge ->
            val from = index[edge.from]; val to = index[edge.to]
            if (from == null || to == null) null
            else Endpoints(from, to, edge.relation == "referral" ||
                (edge.relation == null && from.kind == "client" && to.kind == "client"))
        }
        lines = FloatArray(links.size * 20)
        bounds = FloatArray(links.size * 4)
        visibleLines = FloatArray(lines.size)
        links.forEachIndexed { i, edge -> geometry(edge, null, Offset.Zero, lines, i * 20, bounds, i * 4) }
    }
    private fun geometry(edge: Endpoints, dragged: String?, delta: Offset, out: FloatArray, offset: Int, box: FloatArray, boxOffset: Int) {
        val from = edge.from; val to = edge.to
        val fx = from.x + if (from.id == dragged) delta.x else 0f
        val fy = from.y + if (from.id == dragged) delta.y else 0f
        val tx = to.x + if (to.id == dragged) delta.x else 0f
        val ty = to.y + if (to.id == dragged) delta.y else 0f
        val ax = fx + from.width / 2f; val ay = fy + from.height / 2f
        val bx = tx + to.width / 2f; val by = ty + to.height / 2f
        val dx = bx - ax; val dy = by - ay; val length = sqrt(dx * dx + dy * dy)
        if (length <= 0.01f) {
            box[boxOffset] = Float.POSITIVE_INFINITY; box[boxOffset + 1] = Float.POSITIVE_INFINITY
            box[boxOffset + 2] = Float.NEGATIVE_INFINITY; box[boxOffset + 3] = Float.NEGATIVE_INFINITY
            return
        }
        fun line(n: Int, x1: Float, y1: Float, x2: Float, y2: Float) {
            val k = offset + 4 * n
            out[k] = x1; out[k + 1] = y1; out[k + 2] = x2; out[k + 3] = y2
        }
        if (edge.referral && ty >= fy + from.height + 20f) {
            val midY = fy + from.height + (ty - fy - from.height) / 2f
            val startY = fy + from.height
            line(0, ax, startY, ax, midY)
            line(1, ax, midY, bx, midY)
            line(2, bx, midY, bx, ty)
            line(3, bx, ty, bx - 5f, ty - 10f)
            line(4, bx, ty, bx + 5f, ty - 10f)
        } else {
            val start = min(if (abs(dx) > 0.001f) from.width / 2f / abs(dx) else Float.MAX_VALUE,
                if (abs(dy) > 0.001f) from.height / 2f / abs(dy) else Float.MAX_VALUE)
            val end = min(if (abs(dx) > 0.001f) to.width / 2f / abs(dx) else Float.MAX_VALUE,
                if (abs(dy) > 0.001f) to.height / 2f / abs(dy) else Float.MAX_VALUE)
            val sx = ax + dx * start; val sy = ay + dy * start
            val ex = bx - dx * end; val ey = by - dy * end
            val ux = dx / length; val uy = dy / length
            line(0, sx, sy, ex, ey)
            line(1, ex, ey, ex, ey)
            line(2, ex, ey, ex, ey)
            line(3, ex, ey, ex - ux * 10f - uy * 5f, ey - uy * 10f + ux * 5f)
            line(4, ex, ey, ex - ux * 10f + uy * 5f, ey - uy * 10f - ux * 5f)
        }
        var left = Float.POSITIVE_INFINITY; var top = Float.POSITIVE_INFINITY
        var right = Float.NEGATIVE_INFINITY; var bottom = Float.NEGATIVE_INFINITY
        var i = offset
        while (i < offset + 20) {
            left = min(left, out[i]); right = max(right, out[i])
            top = min(top, out[i + 1]); bottom = max(bottom, out[i + 1]); i += 2
        }
        box[boxOffset] = left; box[boxOffset + 1] = top
        box[boxOffset + 2] = right; box[boxOffset + 3] = bottom
    }
    fun updateVisible(left: Float, top: Float, right: Float, bottom: Float, dragged: String?, delta: Offset): Int {
        var used = 0
        links.forEachIndexed { i, edge ->
            var source = lines; var offset = i * 20; var box = bounds; var boxOffset = i * 4
            if (dragged != null && (edge.from.id == dragged || edge.to.id == dragged)) {
                geometry(edge, dragged, delta, scratchLines, 0, scratchBounds, 0)
                source = scratchLines; offset = 0; box = scratchBounds; boxOffset = 0
            }
            if (box[boxOffset] <= right && box[boxOffset + 2] >= left && box[boxOffset + 1] <= bottom && box[boxOffset + 3] >= top) {
                source.copyInto(visibleLines, used, offset, offset + 20); used += 20
            }
        }
        return used
    }
}

private fun canvasIsReferral(edge: CanvasEdge, nodes: List<CanvasNode>): Boolean =
    edge.relation == "referral" || (edge.relation == null &&
        nodes.any { it.id == edge.from && it.kind == "client" } &&
        nodes.any { it.id == edge.to && it.kind == "client" })

// Display only. Rust validates every incoming decimal amount.
internal fun canvasYuan(cents: Long?): String {
    if (cents == null) return "未填写"
    val integer = java.lang.String.format(java.util.Locale.US, "%,d", cents / 100)
    return "¥$integer.${(cents % 100).toString().padStart(2, '0')}"
}
internal fun canvasMoneyDraft(cents: Long?): String =
    cents?.let { "${it / 100}.${(it % 100).toString().padStart(2, '0')}" } ?: ""
internal fun canvasMoneyValid(text: String): Boolean =
    text.isEmpty() || Regex("""^(0|[1-9][0-9]{0,8})(\.[0-9]{0,2})?$""").matches(text)
internal fun canvasClientPaid(node: CanvasNode): Long =
    (node.paidCents ?: 0L) + node.charges.sumOf { it.receipts.sumOf { receipt -> receipt.amountCents } }
internal fun canvasClientPending(node: CanvasNode): Long =
    (node.pendingCents ?: 0L) + node.charges.sumOf { it.totalCents - it.receipts.sumOf { receipt -> receipt.amountCents } }
internal fun canvasClientPaymentSummary(node: CanvasNode): String =
    if (node.paidCents == null && node.pendingCents == null && node.charges.isEmpty()) "点击查看客户资料"
    else "已支付 ${canvasYuan(canvasClientPaid(node))}\n待支付 ${canvasYuan(canvasClientPending(node))}"
internal fun canvasEnteredCents(value: String): Long? {
    if (!canvasMoneyValid(value) || value.isBlank() || value.endsWith(".")) return null
    val parts = value.split(".", limit = 2)
    return parts[0].toLongOrNull()?.times(100L)?.plus(parts.getOrElse(1) { "" }.padEnd(2, '0').toLongOrNull() ?: return null)
}

private fun canvasTint(name: String): Color = when (name) {
    "green" -> Color(0xFF2D806B); "amber" -> Color(0xFFA06A24); "pink" -> Color(0xFFAF5279); "purple" -> Color(0xFF7C61A8); else -> Color(0xFF457DA3)
}


@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun ClientMoneySheet(
    node: CanvasNode,
    enabled: Boolean,
    busy: Boolean,
    error: String,
    serial: Int,
    succeeded: Boolean,
    onDismiss: () -> Unit,
    onSubmit: (JsonObject) -> Boolean
) {
    var mode by remember(node.id) { mutableStateOf("list") }
    var selectedChargeId by remember(node.id) { mutableStateOf("") }
    var selectedReceiptId by remember(node.id) { mutableStateOf("") }
    var createId by remember(node.id) { mutableStateOf("") }
    var legacyReceiptId by remember(node.id) { mutableStateOf("") }
    var title by remember(node.id) { mutableStateOf("") }
    var amount by remember(node.id) { mutableStateOf("") }
    var serviceLocation by remember(node.id) { mutableStateOf("") }
    var dueOn by remember(node.id) { mutableStateOf("") }
    var note by remember(node.id) { mutableStateOf("") }
    var receivedOn by remember(node.id) { mutableStateOf("") }
    var receivedLocation by remember(node.id) { mutableStateOf("") }
    var channel by remember(node.id) { mutableStateOf("微信") }
    var pendingSubmit by remember(node.id) { mutableStateOf(false) }
    var expandedCharge by remember(node.id) { mutableStateOf("") }
    LaunchedEffect(serial) {
        if (pendingSubmit) {
            if (succeeded) mode = "list"
            pendingSubmit = false
        }
    }
    fun startCharge(charge: CanvasCharge?) {
        mode = "charge"; selectedChargeId = charge?.id.orEmpty()
        createId = charge?.id ?: java.util.UUID.randomUUID().toString()
        title = charge?.title.orEmpty(); amount = canvasMoneyDraft(charge?.totalCents)
        serviceLocation = charge?.serviceLocation.orEmpty()
        dueOn = charge?.dueOn.orEmpty(); note = charge?.note.orEmpty()
    }
    fun startHistoryImport() {
        mode = "legacy"; selectedChargeId = ""; selectedReceiptId = ""
        createId = java.util.UUID.randomUUID().toString()
        legacyReceiptId = java.util.UUID.randomUUID().toString()
        title = ""; serviceLocation = ""; dueOn = ""; note = ""
        receivedOn = ""; receivedLocation = ""; channel = ""
    }
    fun startReceipt(charge: CanvasCharge, receipt: CanvasReceipt?) {
        selectedChargeId = charge.id; selectedReceiptId = receipt?.id.orEmpty()
        createId = receipt?.id ?: java.util.UUID.randomUUID().toString()
        val remaining = charge.totalCents - charge.receipts.sumOf { it.amountCents }
        amount = canvasMoneyDraft(receipt?.amountCents ?: remaining)
        receivedOn = receipt?.receivedOn ?: java.time.LocalDate.now().toString()
        receivedLocation = receipt?.location.orEmpty()
        channel = receipt?.channel ?: "微信"; note = receipt?.note.orEmpty()
        mode = "receipt"; expandedCharge = charge.id
    }
    val legacyPaid = node.paidCents ?: 0L
    val legacyDue = node.pendingCents ?: 0L
    val legacyTotal = legacyPaid + legacyDue
    val charge = node.charges.firstOrNull { it.id == selectedChargeId }
    val editingReceipt = charge?.receipts?.firstOrNull { it.id == selectedReceiptId }
    val paidOnCharge = charge?.receipts?.sumOf { it.amountCents } ?: 0L
    val entered = canvasEnteredCents(amount)
    val canSubmit = enabled && !busy && !pendingSubmit && when(mode) {
        "legacy" -> legacyTotal > 0L && title.isNotBlank() && title.length <= 80 &&
            serviceLocation.length <= 100 && dueOn.length <= 10 && note.length <= 500 &&
            receivedOn.length <= 10 && receivedLocation.length <= 100 && channel.length <= 40
        "charge" -> title.isNotBlank() && title.length <= 80 && entered != null && entered > 0L &&
            (selectedChargeId.isEmpty() || entered >= paidOnCharge) &&
            serviceLocation.length <= 100 && dueOn.length <= 10 && note.length <= 500
        "receipt" -> charge != null && entered != null && entered > 0L &&
            entered <= charge.totalCents - paidOnCharge + (charge.receipts.find { it.id == selectedReceiptId }?.amountCents ?: 0L) &&
            (receivedOn.length == 10 || (editingReceipt?.historical == true && receivedOn.isBlank())) &&
            receivedLocation.length <= 100 && channel.length <= 40 && note.length <= 500
        "deleteCharge", "deleteReceipt" -> true
        else -> false
    }
    fun send() {
        val operation = when(mode) {
            "legacy" -> "importClientHistory"
            "charge" -> if (selectedChargeId.isEmpty()) "addClientCharge" else "updateClientCharge"
            "receipt" -> if (selectedReceiptId.isEmpty()) "addClientReceipt" else "updateClientReceipt"
            "deleteCharge" -> "removeClientCharge"
            "deleteReceipt" -> "removeClientReceipt"
            else -> return
        }
        val request = canvasRequest(operation) {
            put("id", node.id)
            put("chargeId", if (mode in listOf("legacy", "charge") && selectedChargeId.isEmpty()) createId else selectedChargeId)
            when (mode) {
                "legacy" -> {
                    put("title", title.trim())
                    put("serviceLocation", serviceLocation.trim()); put("dueOn", dueOn.trim())
                    put("note", note.trim())
                    put("receiptId", legacyReceiptId)
                    put("receivedOn", receivedOn.trim()); put("location", receivedLocation.trim())
                    put("channel", channel.trim()); put("receiptNote", "")
                }
                "charge" -> {
                    put("title", title.trim()); put("totalYuan", amount)
                    put("serviceLocation", serviceLocation.trim())
                    put("dueOn", dueOn.trim()); put("note", note.trim())
                }
                "receipt" -> {
                    put("receiptId", if (selectedReceiptId.isEmpty()) createId else selectedReceiptId)
                    put("amountYuan", amount); put("receivedOn", receivedOn.trim())
                    put("location", receivedLocation.trim()); put("channel", channel.trim())
                    put("note", note.trim())
                }
                "deleteReceipt" -> put("receiptId", selectedReceiptId)
            }
        }
        if (onSubmit(request)) pendingSubmit = true
    }
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    ) {
        // Reserve an IME-aware, bounded sheet so the primary action remains above the keyboard.
        Column(Modifier.fillMaxWidth().fillMaxHeight(0.88f).imePadding()
            .padding(horizontal = 20.dp).padding(bottom = 20.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                if (mode != "list") TextButton(onClick = { mode = "list" }, enabled = !busy) { Text("返回") }
                Column(Modifier.weight(1f)) {
                    Text(when(mode) {
                        "list" -> "收付款明细"
                        "legacy" -> "整理历史金额"
                        "charge" -> if (selectedChargeId.isEmpty()) "新增款项" else "编辑款项"
                        "receipt" -> if (selectedReceiptId.isEmpty()) "记录一笔收款" else "修改收款记录"
                        else -> "确认移除"
                    }, style = MaterialTheme.typography.titleLarge)
                    Text(node.text.substringBefore("\n") + " · 人民币",
                        style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                if (mode == "list") TextButton(onClick = onDismiss) { Text("完成") }
            }
            if (mode == "list") {
                Column(Modifier.fillMaxWidth().weight(1f).verticalScroll(rememberScrollState()),
                    verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        Surface(Modifier.weight(1f), color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha=0.5f),
                            shape=RoundedCornerShape(16.dp)) {
                            Column(Modifier.padding(14.dp)) {
                                Text("累计已付", style=MaterialTheme.typography.labelSmall,
                                    color=MaterialTheme.colorScheme.onSurfaceVariant)
                                Text(canvasYuan(canvasClientPaid(node)), style=MaterialTheme.typography.titleMedium)
                            }
                        }
                        Surface(Modifier.weight(1f), color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha=0.5f),
                            shape=RoundedCornerShape(16.dp)) {
                            Column(Modifier.padding(14.dp)) {
                                Text("尚待支付", style=MaterialTheme.typography.labelSmall,
                                    color=MaterialTheme.colorScheme.onSurfaceVariant)
                                Text(canvasYuan(canvasClientPending(node)), style=MaterialTheme.typography.titleMedium)
                            }
                        }
                    }
                    if (node.paidCents != null || node.pendingCents != null) {
                        Surface(color=MaterialTheme.colorScheme.surfaceVariant.copy(alpha=0.35f),
                            shape=RoundedCornerShape(12.dp)) {
                            Column(Modifier.fillMaxWidth().padding(12.dp), verticalArrangement=Arrangement.spacedBy(4.dp)) {
                                Text("历史汇总 · 尚未归入逐笔记录", style=MaterialTheme.typography.labelSmall,
                                    color=MaterialTheme.colorScheme.onSurfaceVariant)
                                Text("已付 ${canvasYuan(node.paidCents ?: 0L)}    待付 ${canvasYuan(node.pendingCents ?: 0L)}",
                                    style=MaterialTheme.typography.bodySmall)
                                Text("整理为详细项目时，总额不会增加，未知的历史收款日期保持空白。",
                                    style=MaterialTheme.typography.labelSmall,
                                    color=MaterialTheme.colorScheme.onSurfaceVariant)
                                if (legacyTotal > 0L) {
                                    OutlinedButton(onClick = { startHistoryImport() }, enabled=enabled,
                                        modifier=Modifier.fillMaxWidth()) {
                                        Text("整理历史金额 · 补充款项和收款地点")
                                    }
                                }
                            }
                        }
                    }
                    Button(onClick = { startCharge(null) }, enabled=enabled,
                        modifier=Modifier.fillMaxWidth(), shape=RoundedCornerShape(14.dp)) {
                        Text("＋ 新增款项项目")
                    }
                    if (node.charges.isEmpty()) {
                        Text("还没有逐笔款项。先新增一项服务费用，再记录实际收到的每一笔款。",
                            style=MaterialTheme.typography.bodyMedium,
                            color=MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    for (item in node.charges.asReversed()) {
                        val paid = item.receipts.sumOf { it.amountCents }
                        val pending = item.totalCents - paid
                        val status = when {
                            paid == item.totalCents -> "已结清"
                            paid > 0 -> "部分支付"
                            else -> "待支付"
                        }
                        Surface(shape=RoundedCornerShape(16.dp), color=MaterialTheme.colorScheme.surfaceVariant.copy(alpha=0.24f)) {
                            Column(Modifier.fillMaxWidth().padding(14.dp), verticalArrangement=Arrangement.spacedBy(8.dp)) {
                                Row(verticalAlignment=Alignment.CenterVertically) {
                                    Text(item.title, Modifier.weight(1f), style=MaterialTheme.typography.titleSmall)
                                    Text(status, style=MaterialTheme.typography.labelMedium,
                                        color=MaterialTheme.colorScheme.primary)
                                }
                                Text(canvasYuan(item.totalCents), style=MaterialTheme.typography.titleLarge)
                                Text("已收 ${canvasYuan(paid)}    待收 ${canvasYuan(pending)}",
                                    style=MaterialTheme.typography.bodyMedium)
                                if (item.serviceLocation.isNotBlank())
                                    Text("服务地点 · ${item.serviceLocation}", style=MaterialTheme.typography.bodySmall)
                                if (item.dueOn.isNotBlank())
                                    Text("预计付款 · ${item.dueOn}", style=MaterialTheme.typography.bodySmall)
                                if (item.note.isNotBlank())
                                    Text(item.note, style=MaterialTheme.typography.bodySmall)
                                Row(horizontalArrangement=Arrangement.spacedBy(8.dp)) {
                                    if (pending > 0L) {
                                        Button(onClick={ startReceipt(item, null) }, enabled=enabled,
                                            modifier=Modifier.weight(1f)) { Text("＋ 收款") }
                                    }
                                    OutlinedButton(onClick={ expandedCharge = if(expandedCharge==item.id) "" else item.id },
                                        modifier=Modifier.weight(1f)) {
                                        Text(if(expandedCharge==item.id) "收起" else "记录 ${item.receipts.size} 笔")
                                    }
                                }
                                if (expandedCharge == item.id) {
                                    if (item.receipts.isEmpty()) Text("暂无实际收款",
                                        style=MaterialTheme.typography.bodySmall,
                                        color=MaterialTheme.colorScheme.onSurfaceVariant)
                                    for (receipt in item.receipts.asReversed()) {
                                        Surface(onClick={ startReceipt(item,receipt) }, enabled=enabled,
                                            color=MaterialTheme.colorScheme.surface,
                                            shape=RoundedCornerShape(12.dp)) {
                                            Column(Modifier.fillMaxWidth().padding(12.dp)) {
                                                Row {
                                                    Text(canvasYuan(receipt.amountCents), Modifier.weight(1f),
                                                        style=MaterialTheme.typography.titleSmall)
                                                    Text(receipt.receivedOn.ifBlank { "日期未记录" }, style=MaterialTheme.typography.labelSmall,
                                                        color=MaterialTheme.colorScheme.onSurfaceVariant)
                                                }
                                                Text(listOf(receipt.location,receipt.channel).filter{it.isNotBlank()}.joinToString(" · "),
                                                    style=MaterialTheme.typography.bodySmall)
                                                if(receipt.note.isNotBlank()) Text(receipt.note,
                                                    style=MaterialTheme.typography.bodySmall)
                                            }
                                        }
                                    }
                                    Row(horizontalArrangement=Arrangement.spacedBy(6.dp)) {
                                        TextButton(onClick={ startCharge(item) }, enabled=enabled) { Text("编辑项目") }
                                        if (item.receipts.isEmpty())
                                            TextButton(onClick={ selectedChargeId=item.id; mode="deleteCharge" }, enabled=enabled) {
                                                Text("移除项目",color=MaterialTheme.colorScheme.error)
                                            }
                                    }
                                    if (item.receipts.isNotEmpty()) Text(
                                        "点击任一收款记录可编辑或移除",
                                        style=MaterialTheme.typography.labelSmall,
                                        color=MaterialTheme.colorScheme.onSurfaceVariant)
                                }
                            }
                        }
                    }
                    Text("仅保存在客户画布，不计入风控账本。",
                        style=MaterialTheme.typography.labelSmall,
                        color=MaterialTheme.colorScheme.onSurfaceVariant)
                }
            } else {
                Column(Modifier.fillMaxWidth().weight(1f).verticalScroll(rememberScrollState()),
                    verticalArrangement=Arrangement.spacedBy(10.dp)) {
                    when(mode) {
                        "legacy" -> {
                            Text("将原已付 " + canvasYuan(legacyPaid) + "、待付 " +
                                canvasYuan(legacyDue) + " 整理成一项。只是归类，不重复增加金额。",
                                style=MaterialTheme.typography.bodyMedium)
                            OutlinedTextField(value=title,onValueChange={title=it.take(80)},
                                label={Text("这是什么款项")},placeholder={Text("例如：文书写作费")},
                                modifier=Modifier.fillMaxWidth(),singleLine=true)
                            OutlinedTextField(value=serviceLocation,onValueChange={serviceLocation=it.take(100)},
                                label={Text("服务发生地点（可选）")},
                                modifier=Modifier.fillMaxWidth(),singleLine=true)
                            if (legacyPaid > 0L) {
                                Text("原已收 " + canvasYuan(legacyPaid) + " · 补充实际收款信息",
                                    style=MaterialTheme.typography.titleSmall)
                                OutlinedTextField(value=receivedLocation,
                                    onValueChange={receivedLocation=it.take(100)},
                                    label={Text("实际收款地点（可选）")},
                                    modifier=Modifier.fillMaxWidth(),singleLine=true)
                                OutlinedTextField(value=channel,onValueChange={channel=it.take(40)},
                                    label={Text("收款方式（可选）")},
                                    modifier=Modifier.fillMaxWidth(),singleLine=true)
                                OutlinedTextField(value=receivedOn,onValueChange={receivedOn=it.take(10)},
                                    label={Text("实际收款日期（未知可留空）")},
                                    placeholder={Text("如：2026-11-13")},
                                    modifier=Modifier.fillMaxWidth(),singleLine=true)
                                Text("未记录的历史日期不会自动写成今天。",style=MaterialTheme.typography.labelSmall,
                                    color=MaterialTheme.colorScheme.onSurfaceVariant)
                            }
                            if (legacyDue > 0L) {
                                OutlinedTextField(value=dueOn,onValueChange={dueOn=it.take(10)},
                                    label={Text("预计付尾款日期（可选）")},
                                    modifier=Modifier.fillMaxWidth(),singleLine=true)
                            }
                            OutlinedTextField(value=note,onValueChange={note=it.take(500)},
                                label={Text("原款项说明（可选）")},
                                modifier=Modifier.fillMaxWidth(),minLines=2)
                        }
                        "charge" -> {
                            OutlinedTextField(value=title,onValueChange={title=it.take(80)},
                                label={Text("款项名称")},placeholder={Text("例如：论文写作服务费")},
                                modifier=Modifier.fillMaxWidth(),singleLine=true)
                            OutlinedTextField(value=amount,onValueChange={amount=it.take(12)},
                                label={Text("应付总额（人民币）")},placeholder={Text("0.00")},
                                keyboardOptions=androidx.compose.foundation.text.KeyboardOptions(
                                    keyboardType=androidx.compose.ui.text.input.KeyboardType.Decimal),
                                isError=entered==null || entered<=0L || (selectedChargeId.isNotEmpty() && entered<paidOnCharge),
                                modifier=Modifier.fillMaxWidth(),singleLine=true)
                            OutlinedTextField(value=serviceLocation,onValueChange={serviceLocation=it.take(100)},
                                label={Text("服务发生地点（可选）")},singleLine=true,modifier=Modifier.fillMaxWidth())
                            OutlinedTextField(value=dueOn,onValueChange={dueOn=it.take(10)},
                                label={Text("预计收款日期（可选）")},placeholder={Text("2026-12-01")},
                                singleLine=true,modifier=Modifier.fillMaxWidth())
                            OutlinedTextField(value=note,onValueChange={note=it.take(500)},
                                label={Text("项目说明（可选）")},minLines=2,modifier=Modifier.fillMaxWidth())
                            Text("款项项目用于说明应收原因。实际收钱时再添加收款记录。",
                                style=MaterialTheme.typography.labelSmall,
                                color=MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        "receipt" -> {
                            Text(charge?.title.orEmpty(),style=MaterialTheme.typography.titleMedium)
                            OutlinedTextField(value=amount,onValueChange={amount=it.take(12)},
                                label={Text("本次实际收款（人民币）")},placeholder={Text("0.00")},
                                keyboardOptions=androidx.compose.foundation.text.KeyboardOptions(
                                    keyboardType=androidx.compose.ui.text.input.KeyboardType.Decimal),
                                isError=entered==null || entered<=0L,modifier=Modifier.fillMaxWidth(),singleLine=true)
                            OutlinedTextField(value=receivedOn,onValueChange={receivedOn=it.take(10)},
                                label={Text(if(editingReceipt?.historical == true) "实际收款日期（旧记录可留空）" else "实际收款日期")},
                                placeholder={Text("2026-11-13")},
                                modifier=Modifier.fillMaxWidth(),singleLine=true)
                            OutlinedTextField(value=receivedLocation,onValueChange={receivedLocation=it.take(100)},
                                label={Text("实际收款地点（可选）")},placeholder={Text("例如：湖南常德、线上")},
                                modifier=Modifier.fillMaxWidth(),singleLine=true)
                            OutlinedTextField(value=channel,onValueChange={channel=it.take(40)},
                                label={Text("收款方式（可选）")},singleLine=true,modifier=Modifier.fillMaxWidth())
                            Row(horizontalArrangement=Arrangement.spacedBy(6.dp)) {
                                for (choice in listOf("微信","支付宝","银行转账")) {
                                    SuggestionChip(onClick={channel=choice},label={Text(choice)})
                                }
                            }
                            OutlinedTextField(value=note,onValueChange={note=it.take(500)},
                                label={Text("本笔备注（可选）")},minLines=2,modifier=Modifier.fillMaxWidth())
                            if(selectedReceiptId.isNotEmpty()) {
                                TextButton(onClick={mode="deleteReceipt"},enabled=enabled) {
                                    Text("移除此笔记录",color=MaterialTheme.colorScheme.error)
                                }
                            }
                        }
                        "deleteCharge" -> Text("确定移除这项尚无收款的项目？操作后可通过画布撤销恢复。",
                            style=MaterialTheme.typography.bodyMedium)
                        "deleteReceipt" -> Text("确定移除此笔收款记录？项目已收与待收金额将重新计算，可通过画布撤销恢复。",
                            style=MaterialTheme.typography.bodyMedium)
                    }
                    if(error.isNotBlank()) Text(error,color=MaterialTheme.colorScheme.error,
                        style=MaterialTheme.typography.bodySmall)
                }
                Row(Modifier.fillMaxWidth(),horizontalArrangement=Arrangement.spacedBy(10.dp)) {
                    OutlinedButton(onClick={mode=if(mode=="deleteReceipt") "receipt" else "list"},
                        enabled=!busy,modifier=Modifier.weight(1f)) {Text("取消")}
                    Button(onClick={send()},enabled=canSubmit,modifier=Modifier.weight(1f),
                        shape=RoundedCornerShape(14.dp)) {
                        Text(if(mode.startsWith("delete")) "确认移除" else "保存")
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun KnowledgeCanvasScreen(appData: AppData, syncSession: SyncAccountSession, onBack: () -> Unit, onOpenPage: (NoteEntry) -> Unit, onCreatePage: (String, (String?) -> Unit) -> Unit) {
    val context = LocalContext.current
    val workspace = LocalNoteMediaWorkspaceKey.current
    val model = remember(workspace) { KnowledgeCanvasModel(context.filesDir.absolutePath, workspace) }
    val modelState by model.state.collectAsState()
    DisposableEffect(model) { onDispose { model.close() } }
    var selected by remember(workspace) { mutableStateOf<String?>(null) }
    var focusNodeId by remember(workspace) { mutableStateOf<String?>(null) }
    var askVisible by remember(workspace) { mutableStateOf(false) }
    var askFocusId by remember(workspace) { mutableStateOf<String?>(null) }
    var askInitialScope by remember(workspace) { mutableStateOf("all") }
    var paymentClientId by remember(workspace) { mutableStateOf<String?>(null) }
    var connectFrom by remember(workspace) { mutableStateOf<String?>(null) }
    var connectRelation by remember(workspace) { mutableStateOf("link") }
    var showLibrary by remember(workspace) { mutableStateOf(true) }
    var pendingTemplate by remember(workspace) { mutableStateOf("blank") }
    var panel by remember(workspace) { mutableStateOf("") }
    var dialog by remember(workspace) { mutableStateOf("") }
    var editorText by remember(workspace) { mutableStateOf("") }
    var editorTitle by remember(workspace) { mutableStateOf("") }
    var clientName by remember(workspace) { mutableStateOf("") }
    var clientDetails by remember(workspace) { mutableStateOf("") }
    var clientPaidInput by remember(workspace) { mutableStateOf("") }
    var clientPendingInput by remember(workspace) { mutableStateOf("") }
    var clientParentId by remember(workspace) { mutableStateOf<String?>(null) }
    var editTargetId by remember(workspace) { mutableStateOf<String?>(null) }
    var creatingPage by remember(workspace) { mutableStateOf(false) }
    var nodeSearch by remember(workspace) { mutableStateOf("") }
    var pageCreationError by remember(workspace) { mutableStateOf("") }
    var dialogRequestPending by remember(workspace) { mutableStateOf(false) }
    val canvas = modelState.reply?.canvas
    // Keep an unsent question and reading position while locating evidence on the board.
    var questionDraft by remember(workspace, canvas?.id) { mutableStateOf("") }
    val questionListState = remember(canvas?.id) { androidx.compose.foundation.lazy.LazyListState() }
    val pages = remember(appData.notes) { appData.notes.filter { it.kind == NoteEntryKind.DOCUMENT && !it.isDeleted() }.associateBy { it.id } }
    val selectedNode = canvas?.nodes?.find { it.id == selected }
    val paymentClient = canvas?.nodes?.find { it.id == paymentClientId && it.kind == "client" }
    val cardTitle: (CanvasNode) -> String = { node ->
        if (node.kind == "page") canvasPageLabel(pages[node.pageId]).first
        else node.text.substringBefore("\n").ifBlank { if (node.kind == "client") "未命名客户" else "空白便签" }
    }
    val cardBody: (CanvasNode) -> String = { node ->
        if (node.kind == "page") canvasPageLabel(pages[node.pageId]).second
        else node.text.substringAfter("\n", "").trim()
    }
    val showBusy = modelState.busy && !modelState.quietGesture
    val ready = !showBusy && canvas != null
    val boards = modelState.reply?.canvases.orEmpty()
    val createCanvas: (String) -> Unit = { template ->
        val titles = boards.map { it.title }.toSet()
        val prefix = if (template == "customer_network") "客户网络" else "画布"
        var title = prefix
        var number = 2
        while (title in titles) { title = "$prefix $number"; number++ }
        pendingTemplate = template
        editorText = title; panel = ""; dialog = "new"
    }
    val back = { if (!showBusy) { if (paymentClientId != null) paymentClientId = null else if (connectFrom != null) connectFrom = null else if (!showLibrary) { showLibrary = true; selected = null; panel = "" } else onBack() } }
    BackHandler { back() }
    LaunchedEffect(canvas?.id) { selected = null; focusNodeId = null; askVisible = false; paymentClientId = null; connectFrom = null; panel = ""; dialog = "" }
    LaunchedEffect(model.serial) {
        if (canvas?.nodes?.any { it.id == selected } != true) selected = null
        if (canvas?.nodes?.any { it.id == paymentClientId } != true) paymentClientId = null
        if (dialogRequestPending) {
            if (model.lastSucceeded) { dialog = "" }
            dialogRequestPending = false
        }
    }
    // A real route, not a full-screen Dialog: the IME must resize the canvas
    // conversation without panning the title, scope and composer off-screen.
    if (!showLibrary && askVisible && canvas != null) {
        CanvasQuestionSheet(board = canvas, model = model, pages = pages,
            workspaceKey = workspace, syncSession = syncSession,
            initialScope = askInitialScope, focusId = askFocusId,
            questionText = questionDraft, onQuestionTextChange = { questionDraft = it },
            listState = questionListState,
            onDismiss = { askVisible = false },
            onLocate = { id -> askVisible = false; focusNodeId = id; selected = null })
        return
    }

    if (showLibrary) {
        Column(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background).statusBarsPadding().navigationBarsPadding().padding(horizontal = 16.dp)) {
            Row(Modifier.fillMaxWidth().padding(vertical = 12.dp), verticalAlignment = Alignment.CenterVertically) {
                TextButton(onClick = onBack) { Text("返回") }
                DeskHeading(DeskMark.BOARD, "我的画布", Modifier.weight(1f))
                Text("${boards.size} 张", color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.labelMedium)
            }
            LazyColumn(Modifier.weight(1f), contentPadding = PaddingValues(vertical = 8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)) {
                item {
                    Text("新建画布", style = MaterialTheme.typography.titleMedium)
                    Spacer(Modifier.height(10.dp))
                    Row(Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        Surface(onClick = { createCanvas("blank") }, enabled = model.canCreateBoard,
                            modifier = Modifier.weight(1f).fillMaxHeight(),
                            shape = RoundedCornerShape(12.dp), color = MaterialTheme.colorScheme.primaryContainer) {
                            Column(Modifier.paperEdge(MaterialTheme.colorScheme.primary).padding(13.dp),
                                verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                DeskObject(DeskMark.BOARD)
                                Text("空白画布", style = MaterialTheme.typography.titleMedium)
                                Text("便签 · 页面 · 自由连线", style = MaterialTheme.typography.labelSmall)
                            }
                        }
                        Surface(onClick = { createCanvas("customer_network") }, enabled = model.canCreateBoard,
                            modifier = Modifier.weight(1f).fillMaxHeight(),
                            shape = RoundedCornerShape(12.dp), color = MaterialTheme.colorScheme.secondaryContainer) {
                            Column(Modifier.paperEdge(MaterialTheme.colorScheme.secondary).padding(13.dp),
                                verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                DeskObject(DeskMark.NETWORK)
                                Text("客户网络模板", style = MaterialTheme.typography.titleMedium)
                                Text("客户 · 推荐关系 · 收款", style = MaterialTheme.typography.labelSmall)
                            }
                        }
                    }
                    Row(Modifier.padding(top = 18.dp), verticalAlignment = Alignment.CenterVertically) {
                        Text("全部画布", Modifier.weight(1f), style = MaterialTheme.typography.titleMedium)
                        if (modelState.busy) CircularProgressIndicator(Modifier.size(18.dp), strokeWidth = 2.dp)
                    }
                    if (model.error.isNotBlank()) Text(model.error, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
                }
                items(boards, key = { it.id }) { board ->
                    Surface(onClick = {
                        if (board.id == canvas?.id) showLibrary = false
                        else if (model.submit(canvasRequest("switch") { put("id",board.id) })) showLibrary = false
                    }, enabled = ready, shape = RoundedCornerShape(12.dp), color = MaterialTheme.colorScheme.surface) {
                        Row(Modifier.fillMaxWidth().paperEdge(MaterialTheme.colorScheme.primary).padding(horizontal = 14.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically) {
                            DeskObject(if (board.template == "customer_network") DeskMark.NETWORK else DeskMark.BOARD, Modifier.size(26.dp))
                            Spacer(Modifier.width(12.dp))
                            Column(Modifier.weight(1f)) {
                                Text(board.title, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.titleMedium)
                                Text(if (board.template == "customer_network") "客户网络模板" else "通用画布", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            }
                            Text("›", style = MaterialTheme.typography.titleLarge, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }
                }
            }
        }
    } else {
    Column(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background).statusBarsPadding().navigationBarsPadding()) {
        Row(Modifier.fillMaxWidth().padding(start = 4.dp, end = 8.dp, top = 2.dp, bottom = 2.dp), verticalAlignment = Alignment.CenterVertically) {
            TextButton(onClick = back, enabled = !showBusy) { Text("返回") }
            Column(Modifier.weight(1f), horizontalAlignment = Alignment.CenterHorizontally) {
                TextButton(onClick = { panel = "boards" }, enabled = ready, contentPadding = PaddingValues(horizontal = 8.dp, vertical = 0.dp)) {
                    Text(canvas?.title ?: "画布", maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.titleMedium)
                    Text(" ⌄", style = MaterialTheme.typography.bodySmall)
                }
                Text("${canvas?.nodes?.size ?: 0} 张卡片 · ${canvas?.edges?.size ?: 0} 条关系", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            if (showBusy) CircularProgressIndicator(Modifier.padding(12.dp).size(18.dp), strokeWidth = 2.dp)
            else TextButton(onClick = { panel = "more" }, enabled = ready) { Text("更多") }
        }
        Row(Modifier.fillMaxWidth().padding(horizontal = 10.dp, vertical = 5.dp),
            horizontalArrangement = Arrangement.spacedBy(4.dp), verticalAlignment = Alignment.CenterVertically) {
            PhysicalButton(label = "添加", icon = Icons.Rounded.Add, accent = MaterialTheme.colorScheme.primary,
                filled = true, enabled = ready, modifier = Modifier.weight(1f), onClick = { panel = "addActions" })
            OutlinedButton(enabled = ready, onClick = { panel = "nodes" }, shape = RoundedCornerShape(11.dp),
                contentPadding = PaddingValues(horizontal = 12.dp), modifier = Modifier.heightIn(min = 48.dp)) { Text("查找") }
            IconButton(enabled = ready && model.reply?.canUndo == true,
                onClick = { model.submit(canvasRequest("undo")) }) {
                Icon(Icons.AutoMirrored.Rounded.Undo, contentDescription = com.ofairyo.gridtimer.i18n.localizedUiText("撤销"))
            }
            IconButton(enabled = ready && model.reply?.canRedo == true,
                onClick = { model.submit(canvasRequest("redo")) }) {
                Icon(Icons.AutoMirrored.Rounded.Redo, contentDescription = com.ofairyo.gridtimer.i18n.localizedUiText("重做"))
            }
        }
        if (model.error.isNotBlank()) Text(model.error, Modifier.padding(horizontal = 14.dp, vertical = 5.dp), color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
        if (connectFrom != null) Surface(color = MaterialTheme.colorScheme.primaryContainer, shape = RoundedCornerShape(12.dp), modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 5.dp)) {
            Row(Modifier.padding(start = 12.dp, end = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                Text(if (connectRelation == "referral") "请选择被推荐的客户" else "请选择另一张卡片以建立普通连线", Modifier.weight(1f), style = MaterialTheme.typography.bodySmall)
                TextButton(onClick = { connectFrom = null }) { Text("取消") }
            }
        }
        if (canvas != null) {
            Box(Modifier.weight(1f).fillMaxWidth()) {
            CanvasSurface(canvas, pages, model, selected, focusNodeId, connectFrom, Modifier.fillMaxSize(),
                onSelect = { focusNodeId = null; selected = it }, onConnect = { target ->
                    val from = connectFrom
                    if (from != null && from != target) {
                        if (model.submit(canvasRequest("connect") { put("from",from); put("to",target); put("relation",connectRelation) })) connectFrom = null
                    }
                },
                onAddFirst = { if (canvas.template == "customer_network") { clientName = ""; clientDetails = ""; clientPaidInput = ""; clientPendingInput = ""; clientParentId = null; dialog = "clientAdd" } else { editorTitle = ""; editorText = ""; dialog = "noteAdd" } })
            Surface(onClick = { askFocusId = null; askInitialScope = "all"; askVisible = true },
                modifier = Modifier.align(Alignment.BottomCenter).fillMaxWidth().padding(start = 14.dp, end = 14.dp, bottom = 66.dp),
                shape = RoundedCornerShape(18.dp), color = MaterialTheme.colorScheme.surface,
                tonalElevation = 2.dp, shadowElevation = 2.dp) {
                Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 13.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text("✦", color = MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.titleMedium)
                    Spacer(Modifier.width(10.dp))
                    Text("向这张画布提问…", modifier = Modifier.weight(1f), color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Text("↗", color = MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.titleMedium)
                }
            }
            }
        } else Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
            Text(if (model.busy) "正在载入画布" else "画布未能载入", color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
    }

    if (!showLibrary && paymentClient != null) {
        ClientMoneySheet(node = paymentClient, enabled = ready, busy = showBusy,
            error = model.error, serial = model.serial, succeeded = model.lastSucceeded,
            onDismiss = { paymentClientId = null }, onSubmit = { model.submit(it) })
    }
    if (!showLibrary && selectedNode != null) {
        ModalBottomSheet(onDismissRequest = { selected = null }, sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true), dragHandle = { BottomSheetDefaults.DragHandle() }) {
            Column(Modifier.fillMaxWidth().padding(horizontal = 20.dp).padding(bottom = 28.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(cardTitle(selectedNode), style = MaterialTheme.typography.titleLarge, maxLines = 2, overflow = TextOverflow.Ellipsis)
                val kindLabel = when (selectedNode.kind) { "client" -> "客户"; "page" -> "知识页面"; else -> "便签" }
                val children = canvas?.let { board -> board.edges.count { edge -> edge.from == selectedNode.id && canvasIsReferral(edge, board.nodes) } } ?: 0
                val parent = canvas?.let { board -> board.edges.firstOrNull { edge -> edge.to == selectedNode.id && canvasIsReferral(edge, board.nodes) } }
                val parentNode = canvas?.nodes?.firstOrNull { it.id == parent?.from }
                Text(if (selectedNode.kind == "client") "客户 · 直接推荐 ${children} 人" else kindLabel, style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.primary)
                if (parentNode != null) Text("推荐人：${cardTitle(parentNode)}", color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
                if (selectedNode.kind == "client") {
                    Surface(onClick = { paymentClientId = selectedNode.id; selected = null },
                        color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.4f),
                        shape = RoundedCornerShape(14.dp)) {
                        Column(Modifier.fillMaxWidth().padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                                Text("收付款信息 · 人民币", style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                Text("查看逐笔记录 ›", style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.primary)
                            }
                            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                                Text("已支付", style = MaterialTheme.typography.bodyMedium)
                                Text(canvasYuan(canvasClientPaid(selectedNode)), style = MaterialTheme.typography.bodyMedium)
                            }
                            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                                Text("待支付", style = MaterialTheme.typography.bodyMedium)
                                Text(canvasYuan(canvasClientPending(selectedNode)), style = MaterialTheme.typography.bodyMedium)
                            }
                        }
                    }
                }
                if (selectedNode.kind == "client") {
                    OutlinedButton(onClick = { paymentClientId = selectedNode.id; selected = null },
                        enabled = ready, modifier = Modifier.fillMaxWidth(),
                        shape = RoundedCornerShape(14.dp)) { Text("收付款明细 · 记录款项与实际收款") }
                }
                val body = cardBody(selectedNode)
                if (body.isNotBlank()) Text(body, style = MaterialTheme.typography.bodyMedium, maxLines = 8, overflow = TextOverflow.Ellipsis)
                else Text(if (selectedNode.kind == "client") "尚未填写客户备注" else "尚无其他内容", style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                if (selectedNode.kind == "client") {
                    Button(onClick = {
                        clientParentId = selectedNode.id; clientName = ""; clientDetails = ""; clientPaidInput = ""; clientPendingInput = ""; selected = null; dialog = "clientAdd"
                    }, enabled = ready, modifier = Modifier.fillMaxWidth(), shape = RoundedCornerShape(14.dp)) { Text("＋ 添加此客户推荐的人") }
                }
                Column(Modifier.fillMaxWidth().heightIn(max = 420.dp).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    OutlinedButton(enabled = ready, onClick = {
                        askFocusId = selectedNode.id; askInitialScope = "card"; selected = null; askVisible = true
                    }, modifier = Modifier.fillMaxWidth(), shape = RoundedCornerShape(14.dp)) { Text("✦ 询问这张卡片") }
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (selectedNode.kind == "page") {
                        OutlinedButton(onClick = { pages[selectedNode.pageId]?.let(onOpenPage); selected = null }, enabled = ready && pages[selectedNode.pageId] != null, modifier = Modifier.weight(1f)) { Text("打开页面") }
                    } else {
                        OutlinedButton(onClick = {
                            editTargetId = selectedNode.id
                            if (selectedNode.kind == "client") {
                                clientName = cardTitle(selectedNode); clientDetails = cardBody(selectedNode)
                                clientPaidInput = canvasMoneyDraft(selectedNode.paidCents)
                                clientPendingInput = canvasMoneyDraft(selectedNode.pendingCents)
                                dialog = "clientEdit"
                            } else {
                                editorTitle = cardTitle(selectedNode).take(80)
                                editorText = selectedNode.text.removePrefix(editorTitle).trimStart('\n')
                                dialog = "noteEdit"
                            }
                            selected = null
                        }, enabled = ready, modifier = Modifier.weight(1f)) { Text(if (selectedNode.kind == "client") "编辑客户" else "编辑便签") }
                    }
                    OutlinedButton(onClick = { connectRelation = "link"; connectFrom = selectedNode.id; selected = null }, enabled = ready && (canvas?.nodes?.size ?: 0) > 1, modifier = Modifier.weight(1f)) { Text("自由连线") }
                    }
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (selectedNode.kind == "client") OutlinedButton(onClick = { connectRelation = "referral"; connectFrom = selectedNode.id; selected = null }, enabled = ready && (canvas?.nodes?.count { it.kind == "client" } ?: 0) > 1, modifier = Modifier.weight(1f)) { Text("绑定推荐") }
                    OutlinedButton(onClick = { editTargetId = selectedNode.id; panel = "edges"; selected = null }, enabled = ready, modifier = Modifier.weight(1f)) { Text("管理连线") }
                    }
                    Text("更多设置", style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    TextButton(onClick = {
                        val isLarge = selectedNode.width >= 350f
                        val targetWidth = if (isLarge) { if (selectedNode.kind == "client") 192f else 256f } else 384f
                        val targetHeight = if (isLarge) { if (selectedNode.kind == "client") 132f else 168f } else 252f
                        if (model.submit(canvasRequest("resize") { put("id",selectedNode.id); put("width",targetWidth); put("height",targetHeight) })) selected = null
                    }, enabled = ready, modifier = Modifier.weight(1f)) { Text(if (selectedNode.width >= 350f) "缩小卡片" else "放大卡片") }
                    TextButton(onClick = { editTargetId = selectedNode.id; panel = "colors"; selected = null }, enabled = ready, modifier = Modifier.weight(1f)) { Text("颜色") }
                    }
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    TextButton(onClick = { editTargetId = selectedNode.id; dialog = "deleteNode"; selected = null }, enabled = ready, modifier = Modifier.weight(1f)) { Text("移除卡片", color = MaterialTheme.colorScheme.error) }
                    }
                }
                Text("卡片位置、大小和连线可以自由编辑。移除卡片不会删除原知识页面。", color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.labelSmall)
            }
        }
    }

    if (panel.isNotBlank()) {
        Dialog(onDismissRequest = { panel = "" }, properties = DialogProperties(usePlatformDefaultWidth = false)) {
            Surface(Modifier.fillMaxWidth().padding(18.dp).heightIn(max = 580.dp), shape = RoundedCornerShape(24.dp)) {
                Column(Modifier.padding(18.dp)) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(when(panel) { "addActions" -> "添加到画布"; "boards" -> "全部画布（${boards.size}）"; "pages" -> "引用已有页面"; "nodes" -> "定位卡片"; "edges" -> "卡片连线"; "colors" -> "卡片颜色"; else -> "画布工具" }, Modifier.weight(1f), style = MaterialTheme.typography.titleLarge)
                        TextButton(onClick = { panel = "" }) { Text("关闭") }
                    }
                    if (model.error.isNotBlank()) Text(model.error, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
                    when (panel) {
                        "addActions" -> {
                            Text("选择一种卡片类型", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            if (canvas?.template == "customer_network") {
                                TextButton(onClick = { panel = ""; clientName = ""; clientDetails = ""; clientPaidInput = ""; clientPendingInput = ""; clientParentId = null; dialog = "clientAdd" }, enabled = ready, modifier = Modifier.fillMaxWidth()) { Text("＋ 新建客户", Modifier.fillMaxWidth()) }
                                HorizontalDivider()
                            }
                            TextButton(onClick = { panel = ""; editorTitle = ""; editorText = ""; dialog = "noteAdd" }, enabled = ready, modifier = Modifier.fillMaxWidth()) { Text("＋ 新建便签", Modifier.fillMaxWidth()) }
                            HorizontalDivider()
                            TextButton(onClick = { panel = ""; editorText = ""; pageCreationError = ""; dialog = "pageAdd" }, enabled = ready, modifier = Modifier.fillMaxWidth()) { Text("＋ 新建知识页面", Modifier.fillMaxWidth()) }
                            HorizontalDivider()
                            TextButton(onClick = { panel = "pages" }, enabled = ready, modifier = Modifier.fillMaxWidth()) { Text("＋ 引用已有知识页面", Modifier.fillMaxWidth()) }
                            if (canvas?.template != "customer_network") {
                                HorizontalDivider()
                                TextButton(onClick = { panel = ""; clientName = ""; clientDetails = ""; clientPaidInput = ""; clientPendingInput = ""; clientParentId = null; dialog = "clientAdd" }, enabled = ready, modifier = Modifier.fillMaxWidth()) { Text("＋ 更多卡片：客户", Modifier.fillMaxWidth()) }
                            }
                        }
                        "boards" -> {
                            Button(enabled = model.canCreateBoard, onClick = { panel = ""; showLibrary = true }, modifier = Modifier.fillMaxWidth()) { Text("＋ 新建画布") }
                            if (boards.size >= 128) Text("已达 128 张画布上限", Modifier.padding(vertical = 8.dp), style = MaterialTheme.typography.bodySmall)
                            LazyColumn(modifier = Modifier.weight(1f, fill = false)) { items(boards, key = { it.id }) { board ->
                                val current = board.id == canvas?.id
                                TextButton(enabled = ready && !current, modifier = Modifier.fillMaxWidth(), onClick = { model.submit(canvasRequest("switch") { put("id",board.id) }) }) {
                                    Text(board.title, Modifier.weight(1f), maxLines = 2, overflow = TextOverflow.Ellipsis)
                                    if (current) Text("当前", Modifier.padding(start = 12.dp), color = MaterialTheme.colorScheme.primary)
                                    else if (board.template == "customer_network") Text("模板", Modifier.padding(start = 12.dp), color = MaterialTheme.colorScheme.onSurfaceVariant)
                                }
                            } }
                        }
                        "pages" -> {
                            var search by remember { mutableStateOf("") }
                            OutlinedTextField(value = search, onValueChange = { search = it.take(100) }, singleLine = true, label = { Text("搜索页面") }, modifier = Modifier.fillMaxWidth())
                            val available = remember(pages, search, canvas?.nodes) { val used = canvas?.nodes?.map { it.pageId }?.toSet().orEmpty(); pages.values.filter { it.id !in used && (search.isBlank() || canvasPageLabel(it).first.contains(search, true)) } }
                            if (available.isEmpty()) Text("没有可加入的页面", Modifier.padding(vertical = 20.dp))
                            LazyColumn { items(available, key = { it.id }) { page ->
                                TextButton(enabled = ready, modifier = Modifier.fillMaxWidth(), onClick = { model.submit(canvasRequest("addPage") { put("pageId",page.id) }); panel = "" }) { Text(canvasPageLabel(page).first, Modifier.fillMaxWidth(), maxLines = 2, overflow = TextOverflow.Ellipsis) }
                            } }
                        }
                        "nodes" -> {
                            OutlinedTextField(value = nodeSearch, onValueChange = { nodeSearch = it.take(100) }, singleLine = true, label = { Text("搜索客户、便签或页面") }, modifier = Modifier.fillMaxWidth())
                            val matches = canvas?.nodes.orEmpty().filter { node -> nodeSearch.isBlank() || cardTitle(node).contains(nodeSearch, ignoreCase = true) || cardBody(node).contains(nodeSearch, ignoreCase = true) }
                            if (matches.isEmpty()) Text(if (nodeSearch.isBlank()) "还没有卡片" else "没有找到匹配的卡片", Modifier.padding(vertical = 20.dp))
                            LazyColumn { items(matches, key = { it.id }) { node ->
                                TextButton(enabled = ready, modifier = Modifier.fillMaxWidth(), onClick = {
                                    val from = connectFrom
                                    if (from != null) {
                                        if (from != node.id && model.submit(canvasRequest("connect") { put("from",from); put("to",node.id); put("relation",connectRelation) })) {
                                            connectFrom = null; selected = null; panel = ""
                                        }
                                    } else {
                                        selected = node.id; panel = ""
                                        model.submit(canvasRequest("view") { put("x",node.x + node.width/2); put("y",node.y + node.height/2); put("zoom",1f) })
                                    }
                                }) { Text(cardTitle(node), Modifier.fillMaxWidth(), maxLines = 2, overflow = TextOverflow.Ellipsis) }
                            } }
                        }
                        "edges" -> {
                            val edges = canvas?.edges.orEmpty().filter { it.from == editTargetId || it.to == editTargetId }
                            val nodeIndex = remember(canvas?.nodes) { canvas?.nodes?.associateBy { it.id }.orEmpty() }
                            if (edges.isEmpty()) Text("这张卡片还没有连线", Modifier.padding(vertical = 20.dp))
                            LazyColumn { items(edges, key = { it.id }) { edge ->
                                val other = nodeIndex[if(edge.from == editTargetId) edge.to else edge.from]
                                Row(verticalAlignment = Alignment.CenterVertically) {
                                    Text((if(edge.from == editTargetId) "→ " else "← ") + (other?.let(cardTitle) ?: "未知卡片") + (if (canvasIsReferral(edge, canvas?.nodes.orEmpty())) " · 推荐" else " · 普通"), Modifier.weight(1f), maxLines = 2, overflow = TextOverflow.Ellipsis)
                                    TextButton(enabled = ready, onClick = { model.submit(canvasRequest("removeEdge") { put("id",edge.id) }) }) { Text("移除") }
                                }
                            } }
                        }
                        "colors" -> listOf("blue" to "蓝色","green" to "绿色","amber" to "琥珀","pink" to "粉色","purple" to "紫色").forEach { (color,label) ->
                            TextButton(enabled = ready && editTargetId != null, modifier = Modifier.fillMaxWidth(), onClick = { editTargetId?.let { id -> model.submit(canvasRequest("color") { put("id",id); put("color",color) }) }; panel = "" }) { Text(label, color = canvasTint(color)) }
                        }
                        else -> {
                            TextButton(enabled = ready && model.reply?.canUndo == true, onClick = { model.submit(canvasRequest("undo")); panel = "" }) { Text("撤销上一步") }
                            TextButton(enabled = ready && model.reply?.canRedo == true, onClick = { model.submit(canvasRequest("redo")); panel = "" }) { Text("重做") }
                            TextButton(enabled = ready && canvas?.nodes?.any { it.kind == "client" } == true, onClick = { model.submit(canvasRequest("arrangeTree")); panel = "" }) { Text("按推荐层级排列客户") }
                            TextButton(enabled = ready && !canvas?.nodes.isNullOrEmpty(), onClick = { model.submit(canvasRequest("arrange")); panel = "" }) { Text("按网格排列所有卡片") }
                            HorizontalDivider()
                            TextButton(enabled = ready, onClick = { editorText = canvas!!.title; dialog = "rename"; panel = "" }) { Text("重命名画布") }
                            TextButton(enabled = ready, onClick = { panel = "boards" }) { Text("管理全部画布") }
                            TextButton(enabled = ready, onClick = { dialog = "deleteCanvas"; panel = "" }) { Text("删除画布", color = MaterialTheme.colorScheme.error) }
                            Text("保存在当前账户的本机工作区", Modifier.padding(top = 12.dp), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }
                }
            }
        }
    }
    if (dialog.isNotBlank()) {
        val noteDialog = dialog == "noteAdd" || dialog == "noteEdit"
        val clientDialog = dialog == "clientAdd" || dialog == "clientEdit"
        val titleEdit = dialog == "new" || dialog == "rename" || dialog == "pageAdd"
        val isEditing = dialog == "clientEdit" || dialog == "noteEdit"
        AlertDialog(
            onDismissRequest = { if (!model.busy) dialog = "" },
            shape = RoundedCornerShape(24.dp),
            title = { Text(when(dialog) { "clientAdd" -> "新建客户"; "clientEdit" -> "编辑客户"; "noteAdd" -> "新建便签"; "noteEdit" -> "编辑便签"; "new" -> "新建画布"; "rename" -> "重命名画布"; "pageAdd" -> "新建知识页面"; "deleteNode" -> "移除这张卡片？"; else -> "删除整张画布？" }) },
            text = {
                // Client forms have two monetary inputs; keep Create/Save above Gboard.
                // The remaining customer fields scroll within the dialog.
                Column(Modifier.heightIn(max = if (clientDialog) 300.dp else 520.dp).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    if (clientDialog) {
                        OutlinedTextField(value = clientName, onValueChange = { clientName = it.take(80) }, label = { Text("客户姓名") }, placeholder = { Text("例如：张先生") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                        if (dialog == "clientEdit") {
                            Surface(color = MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.45f),
                                shape = RoundedCornerShape(14.dp)) {
                                Column(Modifier.fillMaxWidth().padding(10.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                    Text("收付款 · 已付 " + canvasYuan(
                                        canvas?.nodes?.firstOrNull { it.id == editTargetId }?.let(::canvasClientPaid) ?: 0L
                                    ) + " · 待付 " + canvasYuan(
                                        canvas?.nodes?.firstOrNull { it.id == editTargetId }?.let(::canvasClientPending) ?: 0L
                                    ), style = MaterialTheme.typography.labelMedium)
                                    Button(onClick = {
                                        paymentClientId = editTargetId
                                        editTargetId = null
                                        dialog = ""
                                    }, enabled = ready && canvas?.nodes?.any { it.id == editTargetId && it.kind == "client" } == true,
                                        modifier = Modifier.fillMaxWidth()) { Text("＋ 详细记录每笔款项和收款") }
                                }
                            }
                        }
                        if (clientDialog) {
                            Text(if (dialog == "clientAdd") "初始历史汇总（可不填，建议今后逐笔记录）"
                                 else "历史汇总金额 · 不包含新的逐笔记录",
                                style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            OutlinedTextField(value = clientPaidInput, onValueChange = { clientPaidInput = it.take(12) },
                                label = { Text("已支付（元）") }, placeholder = { Text("0.00") },
                                isError = !canvasMoneyValid(clientPaidInput), singleLine = true, modifier = Modifier.weight(1f),
                                keyboardOptions = androidx.compose.foundation.text.KeyboardOptions(
                                    keyboardType = androidx.compose.ui.text.input.KeyboardType.Decimal))
                            OutlinedTextField(value = clientPendingInput, onValueChange = { clientPendingInput = it.take(12) },
                                label = { Text("待支付（元）") }, placeholder = { Text("0.00") },
                                isError = !canvasMoneyValid(clientPendingInput), singleLine = true, modifier = Modifier.weight(1f),
                                keyboardOptions = androidx.compose.foundation.text.KeyboardOptions(
                                    keyboardType = androidx.compose.ui.text.input.KeyboardType.Decimal))
                        }
                        Text(if (!canvasMoneyValid(clientPaidInput) || !canvasMoneyValid(clientPendingInput)) "金额最多九位整数和两位小数" else "历史汇总独立保存，不与逐笔明细重复登记，不进入风控账本",
                            style = MaterialTheme.typography.labelSmall,
                            color = if (!canvasMoneyValid(clientPaidInput) || !canvasMoneyValid(clientPendingInput)) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        if (dialog == "clientAdd" && clientParentId != null) Text("会自动连接到所选推荐人", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.primary)
                        OutlinedTextField(value = clientDetails, onValueChange = { clientDetails = it.take(4000) }, label = { Text("客户资料与跟进记录") }, minLines = 3, modifier = Modifier.fillMaxWidth().heightIn(max = 220.dp))
                    } else if (noteDialog) {
                        OutlinedTextField(value = editorTitle, onValueChange = { editorTitle = it.take(80) }, label = { Text("标题") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                        OutlinedTextField(value = editorText, onValueChange = { editorText = it.take(7800) }, label = { Text("内容") }, minLines = 3, modifier = Modifier.fillMaxWidth().heightIn(max = 220.dp))
                    } else if (titleEdit) {
                        OutlinedTextField(value = editorText, onValueChange = { editorText = it.take(80) }, label = { Text(if (dialog == "pageAdd") "页面标题" else "画布名称") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                    } else Text(if(dialog == "deleteNode") "移除后相关连线也会消失，可以撤销。原知识页面不会删除。" else "删除此画布和卡片？其他画布及知识页面不受影响。")
                    if (model.error.isNotBlank()) Text(model.error, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
                    if (pageCreationError.isNotBlank() && dialog == "pageAdd") Text(pageCreationError, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
                }
            },
            confirmButton = {
                val allowed = ready && !creatingPage && (dialog != "new" || model.canCreateBoard) &&
                    (!titleEdit || editorText.isNotBlank()) &&
                    (!clientDialog || (clientName.isNotBlank() && canvasMoneyValid(clientPaidInput) && canvasMoneyValid(clientPendingInput))) &&
                    (!noteDialog || editorTitle.isNotBlank())
                TextButton(enabled = allowed, onClick = {
                    if (dialog == "pageAdd") {
                        creatingPage = true; pageCreationError = ""
                        onCreatePage(editorText.trim()) { createdId ->
                            creatingPage = false
                            if (createdId == null) pageCreationError = "页面创建失败，请重新尝试"
                            else if (model.submit(canvasRequest("addPage") { put("pageId", createdId) })) dialogRequestPending = true
                            else pageCreationError = "页面已创建，请在引用已有页面中加入"
                        }
                    } else {
                    val request = when(dialog) {
                        "clientAdd" -> canvasRequest("addClient") {
                            put("name",clientName.trim()); put("details",clientDetails)
                            put("paidYuan",clientPaidInput); put("pendingYuan",clientPendingInput)
                            clientParentId?.let { put("parentId",it) }
                        }
                        "clientEdit" -> canvasRequest("updateClient") {
                            put("id",editTargetId.orEmpty()); put("name",clientName.trim()); put("details",clientDetails)
                            put("paidYuan",clientPaidInput); put("pendingYuan",clientPendingInput)
                        }
                        "noteAdd" -> canvasRequest("addNote") { put("text",editorTitle.trim()+"\n"+editorText) }
                        "noteEdit" -> canvasRequest("text") { put("id",editTargetId.orEmpty()); put("text",editorTitle.trim()+"\n"+editorText) }
                        "new" -> canvasRequest("new") { put("title",editorText.trim()); put("template",pendingTemplate) }
                        "rename" -> canvasRequest("rename") { put("title",editorText.trim()) }
                        "deleteNode" -> canvasRequest("removeNode") { put("id",editTargetId.orEmpty()) }
                        else -> canvasRequest("deleteCanvas")
                    }
                    if (model.submit(request)) { dialogRequestPending = true; if (dialog == "new") showLibrary = false }
                    }
                }) { Text(if (clientDialog || noteDialog || titleEdit) { if (isEditing || dialog == "rename") "保存" else "创建" } else "删除") }
            },
            dismissButton = { TextButton(enabled = !model.busy && !creatingPage, onClick = { dialog = "" }) { Text("取消") } }
        )
    }
}

private class CanvasTextCache {
    private val paint = TextPaint(Paint.ANTI_ALIAS_FLAG).apply { textSize = 15f; color = android.graphics.Color.rgb(40,45,50) }
    private data class TextLayoutEntry(val width: Float, val height: Float, val title: String, val body: String, val color: Int, val layout: StaticLayout)
    private val cache = object : LinkedHashMap<String, TextLayoutEntry>(128, 0.75f, true) {
        override fun removeEldestEntry(eldest: MutableMap.MutableEntry<String, TextLayoutEntry>?): Boolean = size > 128
    }
    private val labels = object : LinkedHashMap<String, Pair<NoteEntry,Pair<String,String>>>(128,0.75f,true) {
        override fun removeEldestEntry(eldest: MutableMap.MutableEntry<String,Pair<NoteEntry,Pair<String,String>>>?): Boolean = size > 128
    }
    fun label(note: NoteEntry?): Pair<String,String> {
        if(note == null) return canvasPageLabel(null)
        val old = labels[note.id]
        if(old != null && old.first === note) return old.second
        return canvasPageLabel(note).also { labels[note.id] = note to it }
    }
    fun layout(node: CanvasNode, title: String, body: String, textColor: Int): StaticLayout {
        val old = cache[node.id]
        if(old != null && old.width == node.width && old.height == node.height && old.title == title && old.body == body && old.color == textColor) return old.layout
        return run {
            val drawPaint = TextPaint(paint).apply { color = textColor }
            val content = (title.take(80) + if(body.isBlank()) "" else "\n\n" + body.take(140))
            StaticLayout.Builder.obtain(content,0,content.length,drawPaint,(node.width-28).toInt().coerceAtLeast(1))
                .setAlignment(Layout.Alignment.ALIGN_NORMAL).setIncludePad(false).setLineSpacing(2f,1f)
                .setMaxLines(((node.height-30)/20).toInt().coerceAtLeast(1)).setEllipsize(android.text.TextUtils.TruncateAt.END).build()
                .also { cache[node.id] = TextLayoutEntry(node.width,node.height,title,body,textColor,it) }
        }
    }
}

@Composable
private fun CanvasSurface(canvas: CanvasBoard, pages: Map<String,NoteEntry>, model: KnowledgeCanvasModel, selected: String?, focusNodeId: String?, connectFrom: String?, modifier: Modifier, onSelect: (String?) -> Unit, onConnect: (String) -> Unit, onAddFirst: () -> Unit) {
    val modelState by model.state.collectAsState()
    val visualReady = !modelState.busy || modelState.quietGesture
    val density = LocalDensity.current.density
    var size by remember { mutableStateOf(IntSize.Zero) }
    var viewport by remember(canvas.id) { mutableStateOf(CanvasViewport(canvas.centerX,canvas.centerY,canvas.zoom)) }
    val zoomPercent = remember(canvas.id) { derivedStateOf { (viewport.zoom * 100).roundToInt() } }
    var dragPreview by remember(canvas.id) { mutableStateOf<CanvasDragPreview?>(null) }
    var overview by remember(canvas.id) { mutableStateOf(false) }
    var zoomPicker by remember(canvas.id) { mutableStateOf(false) }
    var pickerZoom by remember(canvas.id) { mutableFloatStateOf(canvas.zoom) }
    var committedViewport by remember(canvas.id) { mutableStateOf(CanvasViewport(canvas.centerX,canvas.centerY,canvas.zoom)) }
    val currentCanvas by rememberUpdatedState(canvas)
    val currentConnect by rememberUpdatedState(connectFrom)
    val currentSelect by rememberUpdatedState(onSelect)
    val currentOnConnect by rememberUpdatedState(onConnect)
    val cameraScope = rememberCoroutineScope()
    var cameraJob by remember(canvas.id) { mutableStateOf<Job?>(null) }
    var pendingProgrammaticViewport by remember(canvas.id) { mutableStateOf<CanvasViewport?>(null) }
    fun animateCamera(target: CanvasViewport) {
        cameraJob?.cancel()
        cameraJob = cameraScope.launch {
            val start = viewport
            if (start == target) return@launch
            Animatable(0f).animateTo(1f,
                animationSpec = spring(dampingRatio = Spring.DampingRatioNoBouncy, stiffness = Spring.StiffnessMedium, visibilityThreshold = 0.001f)) {
                val fraction = value.coerceIn(0f, 1f)
                viewport = CanvasViewport(
                    start.x + (target.x - start.x) * fraction,
                    start.y + (target.y - start.y) * fraction,
                    start.zoom * exp(ln(target.zoom / start.zoom) * fraction)
                )
            }
            viewport = target
        }
    }
    fun requestCamera(target: CanvasViewport): Boolean {
        val accepted = model.submit(canvasRequest("view") {
            put("x", target.x); put("y", target.y); put("zoom", target.zoom)
        })
        if (accepted) pendingProgrammaticViewport = target
        return accepted
    }
    LaunchedEffect(modelState.serial, canvas.id) {
        val next = CanvasViewport(canvas.centerX,canvas.centerY,canvas.zoom)
        if (next != committedViewport) {
            if (pendingProgrammaticViewport == next) animateCamera(next)
            else { cameraJob?.cancel(); viewport = next }
        }
        pendingProgrammaticViewport = null
        committedViewport = next
        dragPreview = null
    }
    // An added or list-selected card must not remain invisible off screen.
    LaunchedEffect(selected, focusNodeId, canvas.id, size) {
        val node = canvas.nodes.firstOrNull { it.id == (focusNodeId ?: selected) }
        if (node != null && size.width > 0 && size.height > 0) {
            val centerX = node.x + node.width / 2f
            val centerY = node.y + node.height / 2f
            val halfWidth = size.width / (2f * viewport.zoom * density)
            val halfHeight = size.height / (2f * viewport.zoom * density)
            if (abs(centerX - viewport.x) > halfWidth * 0.6f ||
                abs(centerY - viewport.y) > halfHeight * 0.6f) {
                animateCamera(viewport.copy(x = centerX, y = centerY))
            }
        }
    }
    // Retire old previews when pages change, including deletion and encryption.
    val textCache = remember(canvas.id, pages) { CanvasTextCache() }
    val paint = remember { Paint(Paint.ANTI_ALIAS_FLAG) }
    val edgeRenderer = remember(canvas.id, canvas.nodes, canvas.edges) { CanvasEdgeRenderer(canvas.nodes, canvas.edges) }
    val primary = MaterialTheme.colorScheme.primary.toArgb()
    val surface = MaterialTheme.colorScheme.surface.toArgb()
    val textColor = MaterialTheme.colorScheme.onSurface.toArgb()
    val gridColor = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.19f).toArgb()
    val lineColor = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.68f).toArgb()
    val paperShadow = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.10f).toArgb()
    val highlight = MaterialTheme.colorScheme.primaryContainer.toArgb()
    Box(modifier.background(MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.3f)).clipToBounds().onSizeChanged { size = it }) {
        Canvas(Modifier.fillMaxSize().semantics { contentDescription = "知识画布，${canvas.nodes.size} 张卡片，${canvas.edges.size} 条连线。通过卡片列表选择和编辑。" }
            .pointerInput(model,canvas.id,density) {
                awaitEachGesture {
                    val first = awaitFirstDown(requireUnconsumed = false)
                    // A finger immediately takes priority over every automatic camera move.
                    cameraJob?.cancel()
                    pendingProgrammaticViewport = null
                    if (model.busy) { do { val event = awaitPointerEvent() } while(event.changes.any { it.pressed }); return@awaitEachGesture }
                    val start = first.position
                    val hit = canvasHitAtZoom(currentCanvas.nodes,viewport.world(start,size,density),viewport.zoom)
                    val startView = viewport
                    var moving = false
                    var transformed = false
                    var total = Offset.Zero
                    var movedNode: CanvasNode? = null
                    do {
                        val event = awaitPointerEvent()
                        val pressed = event.changes.count { it.pressed }
                        if (pressed >= 2) {
                            moving = true; transformed = true
                            viewport = viewport.transformed(event.calculateCentroid(useCurrent = false),event.calculatePan(),event.calculateZoom(),size,density)
                        } else {
                            val change = if(transformed) event.changes.firstOrNull { it.pressed } else event.changes.firstOrNull { it.id == first.id }
                            if (change != null && change.pressed) {
                                total += change.positionChange()
                                if (!moving && total.getDistance() > viewConfiguration.touchSlop) moving = true
                                if (moving) {
                                    if (hit != null && !transformed && currentConnect == null) {
                                        movedNode = hit
                                        dragPreview = CanvasDragPreview(hit.id,
                                            (hit.x + total.x / (viewport.zoom * density)).coerceIn(-250000f, 250000f),
                                            (hit.y + total.y / (viewport.zoom * density)).coerceIn(-250000f, 250000f))
                                        // Dragging must never switch the selection toolbar midway
                                        // through the gesture, since that resizes the viewport.
                                    } else viewport = viewport.transformed(change.previousPosition,change.positionChange(),1f,size,density)
                                }
                            }
                        }
                        if (moving) event.changes.forEach { it.consume() }
                    } while(event.changes.any { it.pressed })
                    if (moving) {
                        val node = movedNode
                        val preview = dragPreview?.takeIf { it.id == node?.id }
                        if (viewport != startView || preview != null) {
                            val accepted = model.submit(canvasRequest("gesture") {
                                put("viewX", viewport.x); put("viewY", viewport.y); put("zoom", viewport.zoom)
                                if (node != null && preview != null) {
                                    put("id", node.id); put("x", preview.x); put("y", preview.y)
                                }
                            })
                            if (!accepted) dragPreview = null
                        }
                    } else if(hit != null && currentConnect != null) currentOnConnect(hit.id) else {
                        // A dot in the bird's-eye view is an entry point to the full card.
                        if (hit != null && viewport.zoom < 0.1f) {
                            // First tap focuses a tiny marker without opening a sheet during
                            // the pending viewport write. A second tap opens its details.
                            val focused = CanvasViewport(hit.x + hit.width / 2f, hit.y + hit.height / 2f, 1f)
                            if (model.submit(canvasRequest("gesture") {
                                put("viewX", focused.x); put("viewY", focused.y); put("zoom", focused.zoom)
                            })) pendingProgrammaticViewport = focused
                        } else currentSelect(hit?.id)
                    }
                }
            }) {
            val native = drawContext.canvas.nativeCanvas
            val scale = viewport.zoom*density
            val left = viewport.x - this.size.width/(2*scale)
            val top = viewport.y - this.size.height/(2*scale)
            val right = viewport.x + this.size.width/(2*scale)
            val bottom = viewport.y + this.size.height/(2*scale)
            native.save()
            native.translate(this.size.width/2-viewport.x*scale,this.size.height/2-viewport.y*scale)
            native.scale(scale,scale)
            paint.color = gridColor; paint.style = Paint.Style.FILL
            val step = canvasGridStep(viewport.zoom, density)
            var gx = floor(left/step)*step
            while(gx <= right) { var gy=floor(top/step)*step; while(gy<=bottom) { native.drawCircle(gx,gy,0.8f/viewport.zoom,paint); gy+=step }; gx+=step }
            paint.color = lineColor; paint.strokeWidth = (if (viewport.zoom < 0.1f) 0.65f else 2f) / viewport.zoom
            // Include half the stroke outside the viewport when culling edge geometry.
            val strokeMargin = 1f / viewport.zoom
            val preview = dragPreview
            val moved = preview?.let { target -> canvas.nodes.firstOrNull { it.id == target.id } }
            val previewOffset = if (preview != null && moved != null) preview.offset(moved) else Offset.Zero
            val lineCount = edgeRenderer.updateVisible(left-strokeMargin, top-strokeMargin, right+strokeMargin, bottom+strokeMargin, preview?.id, previewOffset)
            if (lineCount > 0) native.drawLines(edgeRenderer.visibleLines, 0, lineCount, paint)
            canvas.nodes.forEach { node ->
                val nodeX = preview?.takeIf { it.id == node.id }?.x ?: node.x
                val nodeY = preview?.takeIf { it.id == node.id }?.y ?: node.y
                if(nodeX + node.width >= left && nodeX <= right && nodeY + node.height >= top && nodeY <= bottom) {
                    if (viewport.zoom < 0.1f) {
                        val cx = nodeX + node.width / 2f
                        val cy = nodeY + node.height / 2f
                        val radius = max(min(node.width, node.height) / 2f, 2.7f / viewport.zoom)
                        paint.style=Paint.Style.FILL
                        paint.color=canvasTint(node.color).toArgb()
                        native.drawCircle(cx, cy, radius, paint)
                        if (node.id == selected || node.id == connectFrom) {
                            paint.style=Paint.Style.STROKE
                            paint.strokeWidth=1.3f / viewport.zoom
                            paint.color=primary
                            native.drawCircle(cx, cy, radius + 2f / viewport.zoom, paint)
                        }
                    } else {
                    val active = node.id == selected || node.id == focusNodeId || node.id == connectFrom
                    paint.style = Paint.Style.FILL
                    if (viewport.zoom >= 0.35f) {
                        paint.color = paperShadow
                        val lift = (if (active) 3f else 1.5f) / viewport.zoom
                        native.drawRoundRect(nodeX, nodeY + lift, nodeX + node.width, nodeY + node.height + lift, 10f, 10f, paint)
                    }
                    paint.color = if (active) highlight else surface
                    native.drawRoundRect(nodeX,nodeY,nodeX+node.width,nodeY+node.height,10f,10f,paint)
                    paint.style = Paint.Style.STROKE
                    paint.strokeWidth = (if (active) 2.5f else 1f) / viewport.zoom
                    paint.color = if (active) primary else canvasTint(node.color).copy(alpha=0.45f).toArgb()
                    native.drawRoundRect(nodeX,nodeY,nodeX+node.width,nodeY+node.height,10f,10f,paint)
                    paint.style=Paint.Style.FILL; paint.color=if (node.kind == "client") canvasTint("green").toArgb() else canvasTint(node.color).toArgb()
                    native.drawRoundRect(nodeX+12,nodeY+13,nodeX+16,nodeY+35,2f,2f,paint)
                    val textLayout = if(node.kind=="page") {
                        val label = textCache.label(pages[node.pageId]); textCache.layout(node,label.first,if (viewport.zoom < 0.35f) "" else label.second,textColor)
                    } else {
                        val title = node.text.substringBefore("\n").ifBlank { if (node.kind == "client") "未命名客户" else "空白便签" }
                        val body = node.text.substringAfter("\n", "").trim()
                        textCache.layout(node,if(node.kind == "client") "●  "+title else title,if (viewport.zoom < 0.35f) "" else if (node.kind == "client") canvasClientPaymentSummary(node) else body,textColor)
                    }
                    native.save(); native.clipRect(nodeX+20,nodeY+12,nodeX+node.width-10,nodeY+node.height-10); native.translate(nodeX+24,nodeY+14)
                    textLayout.draw(native)
                    native.restore()
                    }
                }
            }
            native.restore()
        }
        if(canvas.nodes.isEmpty()) Column(Modifier.align(Alignment.Center).padding(24.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Text(if (canvas.template == "customer_network") "整理客户和推荐关系" else "从一个想法开始", style = MaterialTheme.typography.titleMedium)
            Text(if (canvas.template == "customer_network") "客户、便签和知识页面都可以自由连接" else "添加便签或页面，自由组织卡片与连线", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            FilledTonalButton(onClick = onAddFirst, enabled = visualReady) { Text(if (canvas.template == "customer_network") "＋ 添加第一个客户" else "＋ 添加第一张便签") }
        }
        Row(Modifier.align(Alignment.BottomEnd).padding(10.dp)
            .background(MaterialTheme.colorScheme.surface, RoundedCornerShape(12.dp))
            .paperEdge(MaterialTheme.colorScheme.primary).horizontalScroll(rememberScrollState()), verticalAlignment=Alignment.CenterVertically) {
            TextButton(enabled=visualReady, onClick={
                val nodes=canvas.nodes
                if(nodes.isNotEmpty() && size.width>0 && size.height>0) {
                    val left=nodes.minOf { it.x }; val right=nodes.maxOf { it.x+it.width }; val top=nodes.minOf { it.y }; val bottom=nodes.maxOf { it.y+it.height }
                    val fitZoom=min(size.width/density/(right-left+64),size.height/density/(bottom-top+64))
                    if (fitZoom < 0.01f) overview = true
                    else requestCamera(CanvasViewport((left+right)/2, (top+bottom)/2, fitZoom.coerceIn(0.01f, 2.5f)))
                } else requestCamera(CanvasViewport(0f, 0f, 1f))
            }) { Text("适应") }
            TextButton(enabled=visualReady && canvas.nodes.isNotEmpty(), onClick={ overview = true }) { Text("总览") }
            TextButton(enabled=visualReady, onClick={ pickerZoom = viewport.zoom; zoomPicker = true }) { CanvasZoomLabel(zoomPercent) }
        }
    }

    if (zoomPicker) {
        Dialog(onDismissRequest = { zoomPicker = false }) {
            Surface(Modifier.fillMaxWidth().padding(horizontal = 16.dp), shape = RoundedCornerShape(22.dp)) {
                Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Text("缩放比例", style = MaterialTheme.typography.titleLarge)
                    Text("${(pickerZoom * 100).roundToInt()}%", style = MaterialTheme.typography.headlineMedium,
                        color = MaterialTheme.colorScheme.primary)
                    Slider(value = pickerZoom, onValueChange = {
                        pickerZoom = ((it * 100).roundToInt().coerceIn(1, 250)) / 100f
                    }, valueRange = 0.01f..2.5f)
                    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                        horizontalArrangement = Arrangement.spacedBy(2.dp)) {
                        listOf(1,10,35,100,250).forEach { preset ->
                            TextButton(onClick = { pickerZoom = preset / 100f }) { Text("${preset}%") }
                        }
                    }
                    Text("1% 查看全局，放大后编辑卡片。点击缩小节点可自动定位。",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                        TextButton(onClick = { zoomPicker = false }) { Text("取消") }
                        Button(enabled = visualReady, onClick = {
                            if (requestCamera(viewport.copy(zoom = pickerZoom))) zoomPicker = false
                        }) { Text("应用") }
                    }
                }
            }
        }
    }

    if (overview) {
        Dialog(onDismissRequest = { overview = false }, properties = DialogProperties(usePlatformDefaultWidth = false)) {
            Surface(Modifier.fillMaxWidth().fillMaxHeight(0.84f).padding(horizontal = 12.dp), shape = RoundedCornerShape(20.dp)) {
                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        DeskHeading(DeskMark.BOARD, "画布总览", Modifier.weight(1f))
                        TextButton(onClick = { overview = false }) { Text("关闭") }
                    }
                    Text("点击概览中的位置跳转。这里仅浏览，不会改变已保存的缩放范围。",
                        style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    var overviewSize by remember(canvas.id) { mutableStateOf(IntSize.Zero) }
                    val transform = remember(canvas.nodes, overviewSize) { fitCanvasOverview(canvas.nodes, overviewSize) }
                    val index = remember(canvas.nodes) { canvas.nodes.associateBy { it.id } }
                    val overviewPaint = remember { Paint(Paint.ANTI_ALIAS_FLAG) }
                    Canvas(Modifier.fillMaxWidth().weight(1f).onSizeChanged { overviewSize = it }
                        .semantics { contentDescription = "画布总览，点击任意位置跳转" }
                        .pointerInput(canvas.id, overviewSize) {
                            detectTapGestures { point ->
                                if (!model.busy && overviewSize.width > 0 && overviewSize.height > 0) {
                                    val world = transform.worldAt(point)
                                    if (requestCamera(CanvasViewport(
                                        world.x.coerceIn(-250000f, 250000f),
                                        world.y.coerceIn(-250000f, 250000f), 1f))) overview = false
                                }
                            }
                        }) {
                        val native = drawContext.canvas.nativeCanvas
                        overviewPaint.style = Paint.Style.STROKE
                        overviewPaint.strokeWidth = 1.3f
                        overviewPaint.color = lineColor
                        canvas.edges.forEach { edge ->
                            val from = index[edge.from]
                            val to = index[edge.to]
                            if (from != null && to != null) {
                                val a = transform.screenAt(Offset(from.x + from.width / 2f, from.y + from.height / 2f))
                                val b = transform.screenAt(Offset(to.x + to.width / 2f, to.y + to.height / 2f))
                                native.drawLine(a.x, a.y, b.x, b.y, overviewPaint)
                            }
                        }
                        canvas.nodes.forEach { node ->
                            val a = transform.screenAt(Offset(node.x, node.y))
                            val w = max(2.5f, node.width * transform.scale)
                            val h = max(2.5f, node.height * transform.scale)
                            overviewPaint.style = Paint.Style.FILL
                            overviewPaint.color = canvasTint(node.color).toArgb()
                            native.drawRoundRect(a.x, a.y, a.x + w, a.y + h, 2f, 2f, overviewPaint)
                            if (node.id == selected) {
                                overviewPaint.style = Paint.Style.STROKE
                                overviewPaint.strokeWidth = 2f
                                overviewPaint.color = primary
                                native.drawRoundRect(a.x - 2f, a.y - 2f, a.x + w + 2f, a.y + h + 2f, 3f, 3f, overviewPaint)
                            }
                        }
                        if (size.width > 0 && size.height > 0) {
                            val halfWidth = size.width / (2f * viewport.zoom * density)
                            val halfHeight = size.height / (2f * viewport.zoom * density)
                            val upperLeft = transform.screenAt(Offset(viewport.x - halfWidth, viewport.y - halfHeight))
                            val lowerRight = transform.screenAt(Offset(viewport.x + halfWidth, viewport.y + halfHeight))
                            overviewPaint.style = Paint.Style.STROKE
                            overviewPaint.strokeWidth = 2f
                            overviewPaint.color = primary
                            native.drawRect(upperLeft.x, upperLeft.y, lowerRight.x, lowerRight.y, overviewPaint)
                        }
                    }
                }
            }
        }
    }
}


@Serializable
private data class CanvasAskReference(
    val number: Int, val nodeId: String, val title: String
)

@Serializable
private data class CanvasAskPendingClient(
    val nodeId: String, val title: String, val pendingCents: Long
)

// Raw AI answers stay intact in encrypted history; only their visual
// presentation suppresses distracting numeric reference markers.
private fun canvasReadableAnswer(answer: String): String =
    answer.replace(Regex("""[（(]\s*(?:即\s*)?[0-9,]+(?:\.[0-9]+)?\s*分\s*[）)]"""), "")
        .replace(Regex("""\[[0-9]{1,3}]"""), "")
        .replace(Regex("""[ \t]+([，。；、！？])"""), "$1")
        .trim()

@Serializable
private data class CanvasAskTurn(
    val question: String, val answer: String, val sourceIds: List<String>,
    val revision: Long,
    // Defaults retain compatibility with encrypted conversations saved before 3.0.
    val references: List<CanvasAskReference> = emptyList(),
    val pendingCents: Long? = null,
    val pendingClientCount: Int? = null,
    val pendingClients: List<CanvasAskPendingClient> = emptyList(),
    val pendingClientsTruncated: Boolean = false
)

// Dedicated account/board-separated encrypted history. A failed decrypt never becomes an empty archive.
private object CanvasQuestionHistory {
    private const val KEY_ALIAS = "tenrate_canvas_question_v1"
    private fun file(context: android.content.Context, owner: String): android.util.AtomicFile {
        val hash = java.security.MessageDigest.getInstance("SHA-256")
            .digest(owner.toByteArray(Charsets.UTF_8)).joinToString("") { "%02x".format(it) }
        val dir = java.io.File(context.noBackupFilesDir, "canvas_questions").apply { mkdirs() }
        return android.util.AtomicFile(java.io.File(dir, hash + ".enc"))
    }
    private fun key(): javax.crypto.SecretKey {
        val store = java.security.KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (store.getKey(KEY_ALIAS, null) as? javax.crypto.SecretKey)?.let { return it }
        val generator = javax.crypto.KeyGenerator.getInstance("AES", "AndroidKeyStore")
        generator.init(android.security.keystore.KeyGenParameterSpec.Builder(KEY_ALIAS,
            android.security.keystore.KeyProperties.PURPOSE_ENCRYPT or
                android.security.keystore.KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(android.security.keystore.KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(android.security.keystore.KeyProperties.ENCRYPTION_PADDING_NONE)
            .setRandomizedEncryptionRequired(true).build())
        return generator.generateKey()
    }
    @Synchronized fun read(context: android.content.Context, owner: String): List<CanvasAskTurn> {
        val target = file(context, owner)
        if (!target.baseFile.exists() &&
            !java.io.File(target.baseFile.path + ".bak").exists()) return emptyList()
        val data = target.openRead().use { it.readBytes() }
        require(data.size in 29..2500000) { "画布问答历史文件异常" }
        val cipher = javax.crypto.Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(javax.crypto.Cipher.DECRYPT_MODE, key(),
            javax.crypto.spec.GCMParameterSpec(128, data.copyOfRange(0, 12)))
        val clear = cipher.doFinal(data.copyOfRange(12, data.size))
        return Json.decodeFromString<List<CanvasAskTurn>>(String(clear, Charsets.UTF_8))
    }
    @Synchronized fun append(context: android.content.Context, owner: String, turn: CanvasAskTurn): List<CanvasAskTurn> {
        val previous = read(context, owner)
        val next = previous + turn
        val clear = Json.encodeToString(kotlinx.serialization.builtins.ListSerializer(CanvasAskTurn.serializer()), next)
            .toByteArray(Charsets.UTF_8)
        require(clear.size <= 2200000) { "画布问答历史空间已满，请先导出历史" }
        val cipher = javax.crypto.Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(javax.crypto.Cipher.ENCRYPT_MODE, key())
        val sealed = cipher.iv + cipher.doFinal(clear)
        val target = file(context, owner)
        val output = target.startWrite()
        try {
            output.write(sealed)
            target.finishWrite(output)
        } catch (failure: Throwable) {
            target.failWrite(output)
            throw failure
        }
        return next
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun CanvasQuestionSheet(
    board: CanvasBoard, model: KnowledgeCanvasModel, pages: Map<String,NoteEntry>,
    workspaceKey: String, syncSession: SyncAccountSession,
    initialScope: String, focusId: String?,
    questionText: String, onQuestionTextChange: (String) -> Unit,
    listState: androidx.compose.foundation.lazy.LazyListState,
    onDismiss: () -> Unit, onLocate: (String) -> Unit
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val config = AiConfiguration(syncSession.aiApiKey, syncSession.aiBaseUrl, syncSession.aiModel)
    val owner = remember(workspaceKey, syncSession.userId, syncSession.serverInstanceId,
        syncSession.accountNamespace, board.id) {
        listOf(workspaceKey, syncSession.userId, syncSession.serverInstanceId,
            syncSession.accountNamespace, board.id).joinToString("|")
    }
    var queryScope by remember(board.id, initialScope) { mutableStateOf(initialScope) }
    var history by remember(owner) { mutableStateOf<List<CanvasAskTurn>>(emptyList()) }
    var historyReady by remember(owner) { mutableStateOf(false) }
    var historyError by remember(owner) { mutableStateOf("") }
    var busy by remember(board.id) { mutableStateOf(false) }
    var error by remember(board.id) { mutableStateOf("") }
    var pendingSave by remember(board.id) { mutableStateOf<CanvasAskTurn?>(null) }
    var confirmLeave by remember(board.id) { mutableStateOf(false) }
    val currentBoardId by rememberUpdatedState(model.reply?.canvas?.id)
    val currentOwner by rememberUpdatedState(owner)

    LaunchedEffect(owner) {
        historyReady = false
        try {
            history = withContext(Dispatchers.IO) { CanvasQuestionHistory.read(context, owner) }
            historyError = ""
        } catch (failure: Exception) {
            historyError = "加密历史读取失败。为保护原记录，本次禁止覆盖，请检查本机数据。"
        } finally { historyReady = true }
    }

    fun persistPending() {
        val item = pendingSave ?: return
        if (busy) return
        busy = true; error = ""
        scope.launch {
            try {
                val stored = withContext(Dispatchers.IO) { CanvasQuestionHistory.append(context, owner, item) }
                if (currentBoardId == board.id && currentOwner == owner) {
                    history = stored
                    pendingSave = null
                    onQuestionTextChange("")
                    withFrameNanos { }
                    if (history.isNotEmpty()) listState.scrollToItem(history.lastIndex)
                }
            } catch (failure: Exception) {
                error = "本轮回答未能保存。请重试保存，成功前不要关闭。"
            } finally { busy = false }
        }
    }

    fun ask() {
        val typed = questionText.trim()
        val focus = focusId.orEmpty()
        if (!historyReady || historyError.isNotBlank() || pendingSave != null || busy ||
            typed.isBlank() || typed.length > 1000 || !config.testable ||
            board.nodes.isEmpty() ||
            model.reply?.canvas?.id != board.id || model.reply?.token.isNullOrEmpty() ||
            (queryScope != "all" && focus.isEmpty())) return
        val requestScope = queryScope
        val requestToken = model.reply!!.token
        val requestConfiguration = config
        busy = true; error = ""
        scope.launch {
            try {
                val answer = withContext(Dispatchers.IO) {
                    val snapshot = org.json.JSONObject(
                        KnowledgeCanvasNative.question(requestToken, requestScope, focus, typed))
                    if (!snapshot.optBoolean("ok", false)) {
                        throw IllegalStateException(snapshot.optString("error", "无法读取画布资料"))
                    }
                    if (snapshot.optString("canvasId") != board.id) {
                        throw IllegalStateException("画布已切换，请重新提问")
                    }
                    val titles = mutableListOf("画布本地精确统计")
                    val folders = mutableListOf("当前画布")
                    val excerpts = mutableListOf(snapshot.getString("summary").take(4000))
                    val sourceIds = mutableListOf("")
                    val nodes = snapshot.optJSONArray("sources") ?: org.json.JSONArray()
                    for (index in 0 until nodes.length()) {
                        val item = nodes.getJSONObject(index)
                        val nodeId = item.optString("nodeId")
                        val kind = item.optString("kind")
                        var excerpt = item.optString("excerpt")
                        var title = item.optString("title")
                        if (kind == "page") {
                            val note = pages[item.optString("pageId")]
                            // Unlocking a page for display never authorizes transmission.
                            if (note == null || note.isDeleted() || note.encryption != null) continue
                            val plaintext = runCatching {
                                note.resolvedDocument().plainText(preserveStructure = true)
                            }.getOrNull().orEmpty()
                            if (plaintext.isBlank()) continue
                            title = note.displayTitle()
                            excerpt = plaintext
                        }
                        if (excerpt.isBlank()) continue
                        titles.add(title.take(100))
                        folders.add(if (kind == "client") "客户卡片" else if (kind == "page") "已授权知识页面" else "画布便签")
                        excerpts.add(excerpt.take(1300))
                        sourceIds.add(nodeId)
                    }
                    val historyJson = org.json.JSONArray().apply {
                        knowledgeConversationContext(history.map {
                            KnowledgeConversationTurn(it.question, it.answer)
                        }).forEach {
                            put(org.json.JSONObject().put("question", it.question).put("answer", it.answer))
                        }
                    }.toString()
                    val result = NativeOptimizerBridge.completeAndroidAiQuery(
                        apiKey = requestConfiguration.apiKey.trim(),
                        baseUrl = requestConfiguration.baseUrl.trim(),
                        model = requestConfiguration.model.trim(),
                        mode = "canvas",
                        question = typed,
                        sourceTitles = titles.toTypedArray(),
                        sourceFolders = folders.toTypedArray(),
                        sourceExcerpts = excerpts.toTypedArray(),
                        historyJson = historyJson
                    )
                    if (result?.getOrNull(0)?.toBooleanStrictOrNull() != true) {
                        throw IllegalStateException(result?.getOrNull(1).orEmpty().ifBlank { "模型未能完成回答" })
                    }
                    val response = result?.getOrNull(2).orEmpty().trim()
                    if (response.isBlank()) throw IllegalStateException("模型没有返回可读内容")
                    // Numbered citations align with the full transmitted source list:
                    // [1] denotes local Rust statistics, [2] denotes the first card.
                    val citedNumbers = Regex("""\[(\d+)]""").findAll(response)
                        .mapNotNull { it.groupValues.getOrNull(1)?.toIntOrNull() }
                        .distinct().toList()
                    val references = citedNumbers.mapNotNull { number ->
                        val index = number - 1
                        if (index !in titles.indices) null else
                            CanvasAskReference(number, sourceIds[index], titles[index])
                    }
                    val citedNodeIds = references.map { it.nodeId }
                        .filter(String::isNotBlank).distinct()
                    // A generic "remaining" question must not show customer
                    // receivables when it is asking about cards, tasks or time.
                    val pendingQuery = Regex("""待付|待收|欠款|欠多少|待付款|未付款|未付金额|未收款|应收款|还剩多少钱|还剩多少款|剩余款项|剩余金额""")
                        .containsMatchIn(typed)
                    val pendingClients = if (pendingQuery) {
                        val clients = snapshot.optJSONArray("pendingClients") ?: org.json.JSONArray()
                        (0 until clients.length()).mapNotNull { index ->
                            clients.optJSONObject(index)?.let { item ->
                                val nodeId = item.optString("nodeId")
                                val amount = item.optLong("pendingCents")
                                if (nodeId.isBlank() || amount <= 0L) null
                                else CanvasAskPendingClient(nodeId, item.optString("title"), amount)
                            }
                        }
                    } else emptyList()
                    CanvasAskTurn(typed, response, citedNodeIds,
                        snapshot.getLong("revision"), references,
                        if (pendingQuery) snapshot.getLong("totalPendingCents") else null,
                        if (pendingQuery) snapshot.getInt("pendingClientCount") else null,
                        pendingClients,
                        if (pendingQuery) snapshot.optBoolean("pendingClientsTruncated") else false)
                }
                if (currentBoardId != board.id || currentOwner != owner) return@launch
                pendingSave = answer
                try {
                    history = withContext(Dispatchers.IO) {
                        CanvasQuestionHistory.append(context, owner, answer)
                    }
                    pendingSave = null
                    onQuestionTextChange("")
                    withFrameNanos { }
                    if (history.isNotEmpty()) listState.scrollToItem(history.lastIndex)
                } catch (failure: Exception) {
                    error = "回答已生成，但本机加密保存失败。请先点击重试保存。"
                }
            } catch (failure: Exception) {
                if (currentBoardId == board.id && currentOwner == owner) {
                    error = failure.message.orEmpty().ifBlank { "本轮提问失败，请重试" }.take(180)
                }
            } finally { busy = false }
        }
    }

    var scopeExpanded by remember(board.id) { mutableStateOf(false) }
    val canSend = !busy && historyReady && historyError.isBlank() &&
        pendingSave == null && config.testable && questionText.isNotBlank() &&
        board.nodes.isNotEmpty() &&
        model.reply?.canvas?.id == board.id && model.reply?.token?.isNotEmpty() == true &&
        (queryScope == "all" || focusId != null)

    // Returning to the canvas is always discoverable. A current request or
    // uncommitted encrypted answer requires explicit confirmation to abandon.
    val requestClose: () -> Unit = {
        if (busy || pendingSave != null) confirmLeave = true else onDismiss()
    }

    BackHandler { requestClose() }
    Surface(Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.surface) {
            Column(Modifier.fillMaxSize().statusBarsPadding().navigationBarsPadding()
                .imePadding().padding(horizontal = 16.dp)) {
                Row(Modifier.fillMaxWidth().heightIn(min = 56.dp),
                    verticalAlignment = Alignment.CenterVertically) {
                    TextButton(onClick = requestClose) {
                        Text("返回画布")
                    }
                    Column(Modifier.weight(1f), horizontalAlignment = Alignment.Start) {
                        Text("画布问答", style = MaterialTheme.typography.titleMedium)
                        Text("${board.title} · ${board.nodes.size} 张卡片",
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            maxLines = 1, overflow = TextOverflow.Ellipsis)
                    }
                    TextButton(onClick = { scopeExpanded = !scopeExpanded }) {
                        Text(if (scopeExpanded) "收起说明" else "隐私说明")
                    }
                }
                // Scope selection must never be hidden behind a disclosure.
                // The selected scope is a permission boundary, not a decorative option.
                Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    FilterChip(selected = queryScope == "all", enabled = !busy,
                        onClick = { queryScope = "all" }, label = { Text("整张画布") })
                    if (focusId != null) {
                        FilterChip(selected = queryScope == "card", enabled = !busy,
                            onClick = { queryScope = "card" },
                            label = { Text("当前卡片") })
                        FilterChip(selected = queryScope == "network", enabled = !busy,
                            onClick = { queryScope = "network" },
                            label = { Text("关联网络") })
                    }
                }
                if (scopeExpanded) {
                    Text("仅发送选定范围内可授权的卡片与知识节选；加密页面不上传。客户款项与风控账本严格分离。",
                        Modifier.padding(bottom = 10.dp),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                HorizontalDivider()
                LazyColumn(Modifier.weight(1f).fillMaxWidth(), state = listState,
                    contentPadding = PaddingValues(vertical = 12.dp),
                    verticalArrangement = Arrangement.spacedBy(18.dp)) {
                    if (history.isEmpty() && pendingSave == null &&
                        historyReady && historyError.isBlank()) {
                        item {
                            Column(Modifier.fillMaxWidth().fillParentMaxHeight(0.76f)
                                .padding(horizontal = 10.dp),
                                horizontalAlignment = Alignment.CenterHorizontally,
                                verticalArrangement = Arrangement.Center) {
                                Text("✦", style = MaterialTheme.typography.displaySmall,
                                    color = MaterialTheme.colorScheme.primary)
                                Spacer(Modifier.height(12.dp))
                                if (board.nodes.isEmpty()) {
                                    Text("画布还没有内容",
                                        style = MaterialTheme.typography.titleLarge)
                                    Spacer(Modifier.height(8.dp))
                                    Text("先在画布中添加卡片或知识页面，才能根据实际资料提问。",
                                        style = MaterialTheme.typography.bodyMedium,
                                        textAlign = androidx.compose.ui.text.style.TextAlign.Center,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    Spacer(Modifier.height(18.dp))
                                    OutlinedButton(onClick = onDismiss) { Text("返回画布添加内容") }
                                } else {
                                    Text("从画布中寻找答案",
                                        style = MaterialTheme.typography.titleLarge)
                                    Spacer(Modifier.height(8.dp))
                                    Text("根据卡片、关系与允许读取的资料回答，附有来源可定位。",
                                        style = MaterialTheme.typography.bodyMedium,
                                        textAlign = androidx.compose.ui.text.style.TextAlign.Center,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    Spacer(Modifier.height(12.dp))
                                    val suggestions = if (board.template == "customer_network")
                                        listOf("哪些客户还有待收款项？", "谁推荐了谁？", "概括客户关系网络")
                                    else listOf("概括这张画布的重点", "哪些卡片之间有关联？", "有哪些事项需要跟进？")
                                    suggestions.forEach { suggestion ->
                                        AssistChip(onClick = { onQuestionTextChange(suggestion) },
                                            enabled = !busy && pendingSave == null,
                                            label = { Text(suggestion) })
                                    }
                                }
                            }
                        }
                    }
                    items(history) { turn ->
                        Column(Modifier.fillMaxWidth(),
                            verticalArrangement = Arrangement.spacedBy(10.dp)) {
                            Row(Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.End) {
                                Surface(shape = RoundedCornerShape(16.dp),
                                    color = MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.55f),
                                    modifier = Modifier.widthIn(max = 340.dp)) {
                                    Text(turn.question, Modifier.padding(
                                        horizontal = 14.dp, vertical = 11.dp),
                                        style = MaterialTheme.typography.bodyMedium)
                                }
                            }
                            Text("✦ 根据画布回答",
                                style = MaterialTheme.typography.labelMedium,
                                color = MaterialTheme.colorScheme.primary)
                            var showAllClients by remember(turn) { mutableStateOf(false) }
                            var showExplanation by remember(turn) {
                                mutableStateOf(turn.pendingCents == null || turn.pendingClients.isEmpty())
                            }
                            val evidence = if (turn.references.isNotEmpty()) turn.references
                                else turn.sourceIds.distinct().map { oldId ->
                                    val node = board.nodes.firstOrNull { it.id == oldId }
                                    CanvasAskReference(0, oldId, node?.let {
                                        if (it.kind == "page")
                                            pages[it.pageId]?.displayTitle() ?: "知识页面"
                                        else it.text.substringBefore("\n").ifBlank { "未命名卡片" }
                                    } ?: "来源卡片已移除")
                                }
                            // The Rust total and client breakdown are authoritative.
                            // DeepSeek may explain these facts but never supplies the values.
                            turn.pendingCents?.let { cents ->
                                Surface(shape = RoundedCornerShape(18.dp),
                                    color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.37f),
                                    modifier = Modifier.fillMaxWidth()) {
                                    Column(Modifier.fillMaxWidth().padding(16.dp),
                                        verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                        Text("本次查询范围 · 待收款合计",
                                            style = MaterialTheme.typography.labelMedium,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant)
                                        Text(canvasYuan(cents),
                                            style = MaterialTheme.typography.headlineLarge,
                                            color = MaterialTheme.colorScheme.onSurface)
                                        Text("${turn.pendingClientCount ?: 0} 位客户尚未结清 · 本地精确核算",
                                            style = MaterialTheme.typography.bodySmall,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant)
                                        if (turn.pendingClients.isNotEmpty()) {
                                            HorizontalDivider()
                                            val displayed = if (showAllClients)
                                                turn.pendingClients else turn.pendingClients.take(3)
                                            displayed.forEach { client ->
                                                val current = board.nodes.any { it.id == client.nodeId }
                                                if (current) {
                                                    TextButton(onClick = { onLocate(client.nodeId) },
                                                        contentPadding = PaddingValues(0.dp),
                                                        modifier = Modifier.fillMaxWidth()) {
                                                        Row(Modifier.fillMaxWidth(),
                                                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                                                            verticalAlignment = Alignment.CenterVertically) {
                                                            Text(client.title.ifBlank { "未命名客户" },
                                                                modifier = Modifier.weight(1f),
                                                                maxLines = 1, overflow = TextOverflow.Ellipsis)
                                                            Text(canvasYuan(client.pendingCents),
                                                                style = MaterialTheme.typography.bodyMedium)
                                                            Text("›", style = MaterialTheme.typography.titleLarge)
                                                        }
                                                    }
                                                } else {
                                                    Row(Modifier.fillMaxWidth(),
                                                        horizontalArrangement = Arrangement.SpaceBetween) {
                                                        Text(client.title + " · 已从画布移除",
                                                            style = MaterialTheme.typography.bodySmall)
                                                        Text(canvasYuan(client.pendingCents),
                                                            style = MaterialTheme.typography.bodySmall)
                                                    }
                                                }
                                            }
                                            if (turn.pendingClients.size > 3) {
                                                TextButton(onClick = { showAllClients = !showAllClients },
                                                    contentPadding = PaddingValues(0.dp)) {
                                                    Text(if (showAllClients) "收起明细"
                                                        else if (turn.pendingClientsTruncated) "查看前 ${turn.pendingClients.size} 位客户明细"
                                                        else "查看 ${turn.pendingClients.size} 位客户的明细")
                                                }
                                            }
                                            if (turn.pendingClientsTruncated && showAllClients) {
                                                Text("仅展示前 12 位客户；合计仍包含当前范围内的全部客户。",
                                                    style = MaterialTheme.typography.labelSmall,
                                                    color = MaterialTheme.colorScheme.onSurfaceVariant)
                                            }
                                        }
                                    }
                                }
                            }
                            if (turn.pendingCents != null && turn.pendingClients.isNotEmpty()) {
                                TextButton(onClick = { showExplanation = !showExplanation },
                                    contentPadding = PaddingValues(horizontal = 0.dp, vertical = 3.dp)) {
                                    Text(if (showExplanation) "收起 AI 分析" else "查看 AI 分析与计算说明")
                                }
                            }
                            if (showExplanation) {
                                AndroidRenderedMarkdown(
                                    if (evidence.isNotEmpty()) canvasReadableAnswer(turn.answer)
                                    else turn.answer,
                                    modifier = Modifier.fillMaxWidth())
                            }
                            if (turn.revision != model.reply?.revision) {
                                Text("回答使用的是历史画布快照，金额与当前记录可能不同",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant)
                            }
                            if (evidence.isNotEmpty()) {
                                var showEvidence by remember(turn) { mutableStateOf(false) }
                                val uniqueSources = evidence.filter { it.nodeId.isNotBlank() }
                                    .distinctBy { it.nodeId }
                                TextButton(onClick = { showEvidence = !showEvidence },
                                    contentPadding = PaddingValues(horizontal = 0.dp, vertical = 2.dp)) {
                                    Text(if (showEvidence) "收起来源"
                                        else "查看来源 · ${uniqueSources.size} 张卡片")
                                }
                                if (showEvidence) {
                                    evidence.take(10).forEach { ref ->
                                        if (ref.nodeId.isBlank()) {
                                            Text("本地画布精确统计",
                                                style = MaterialTheme.typography.labelSmall,
                                                color = MaterialTheme.colorScheme.onSurfaceVariant)
                                        } else {
                                            val node = board.nodes.firstOrNull { it.id == ref.nodeId }
                                            if (node == null) {
                                                Text("${ref.title} · 来源已移除",
                                                    style = MaterialTheme.typography.bodySmall,
                                                    color = MaterialTheme.colorScheme.onSurfaceVariant)
                                            } else {
                                                TextButton(onClick = { onLocate(ref.nodeId) },
                                                    contentPadding = PaddingValues(horizontal = 0.dp, vertical = 1.dp),
                                                    modifier = Modifier.fillMaxWidth()) {
                                                    Row(Modifier.fillMaxWidth(),
                                                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                                                        verticalAlignment = Alignment.CenterVertically) {
                                                        Text(if (node.kind == "page")
                                                            pages[node.pageId]?.displayTitle() ?: ref.title
                                                            else node.text.substringBefore("\n").ifBlank { ref.title },
                                                            maxLines = 1, overflow = TextOverflow.Ellipsis,
                                                            modifier = Modifier.weight(1f))
                                                        Text("定位 ›")
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    if (evidence.size > 10) {
                                        Text("其余来源未在此处展开",
                                            style = MaterialTheme.typography.labelSmall,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    }
                                }
                            }
                            HorizontalDivider()
                        }
                    }
                    if (pendingSave != null) {
                        item {
                            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                Text("回答已生成，但尚未安全保存",
                                    color = MaterialTheme.colorScheme.error)
                                AndroidRenderedMarkdown(pendingSave!!.answer,
                                    modifier = Modifier.fillMaxWidth())
                                TextButton(onClick = ::persistPending, enabled = !busy) {
                                    Text("重试保存回答")
                                }
                            }
                        }
                    }
                    if (busy) {
                        item {
                            Row(Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                                CircularProgressIndicator(Modifier.size(18.dp), strokeWidth = 2.dp)
                                Text("正在分析画布并整理依据",
                                    style = MaterialTheme.typography.bodySmall)
                            }
                        }
                    }
                }
                if (history.size > 1 &&
                    (listState.layoutInfo.visibleItemsInfo.lastOrNull()?.index ?: 0) < history.lastIndex) {
                    TextButton(onClick = {
                        scope.launch { listState.animateScrollToItem(history.lastIndex) }
                    }, modifier = Modifier.align(Alignment.End)) {
                        Text("回到最新回答 ↓")
                    }
                }
                if (!historyReady) Text("正在读取加密问答记录",
                    style = MaterialTheme.typography.bodySmall)
                if (historyError.isNotBlank()) Text(historyError,
                    color = MaterialTheme.colorScheme.error)
                if (error.isNotBlank()) Text(error, color = MaterialTheme.colorScheme.error)
                if (!config.testable) {
                    Text("尚未配置 AI 服务，请先在知识模块设置中完成配置。",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.error)
                }
                Row(Modifier.fillMaxWidth().padding(top = 8.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.Bottom) {
                    OutlinedTextField(value = questionText,
                        onValueChange = { onQuestionTextChange(it.take(1000)) },
                        enabled = !busy && pendingSave == null &&
                            historyError.isBlank() && board.nodes.isNotEmpty(),
                        placeholder = { Text(if (board.nodes.isEmpty()) "先添加卡片，再向画布提问" else "继续向画布提问…") },
                        minLines = 1, maxLines = 4,
                        modifier = Modifier.weight(1f),
                        shape = RoundedCornerShape(16.dp))
                    Button(onClick = ::ask, enabled = canSend,
                        modifier = Modifier.height(52.dp)
                            .semantics { contentDescription = "发送问题" },
                        shape = RoundedCornerShape(18.dp),
                        contentPadding = PaddingValues(horizontal = 14.dp)) {
                        Text("发送")
                    }
                }
                Spacer(Modifier.height(10.dp))
            }
    }
    if (confirmLeave) {
        AlertDialog(onDismissRequest = { confirmLeave = false },
            title = { Text(if (pendingSave != null) "回答还未安全保存" else "分析正在进行") },
            text = {
                Text(if (pendingSave != null)
                    "离开会放弃本轮未保存的回答，已有加密历史不会删除。建议先返回并重试保存。"
                    else "离开将停止显示本轮分析；未发送的问题会保留在画布中。")
            },
            confirmButton = {
                TextButton(onClick = { confirmLeave = false; onDismiss() }) {
                    Text("仍要返回画布")
                }
            },
            dismissButton = {
                TextButton(onClick = { confirmLeave = false }) {
                    Text("继续处理")
                }
            })
    }
}

@Composable
private fun CanvasZoomLabel(percent: State<Int>) { Text("${percent.value}%") }
"####;
