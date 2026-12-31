// 3.0.3.149 - 校验旧历史任务、便签原文、迟到的整理结果、标题边界和组字归属。
// v2.22.49.2 - Cover encrypted-note unlock cancellation and account isolation.
// v2.22.49.1 - Cover published/cold-start phase bells and collector handoff.
// v2.22.49 - Require every asynchronous verdict and join workers before startup recovery.
// v2.22.48 - Verify paused, superseded and expired bell requests and committed transitions.
// v2.22.47 - Verify structured page history, edit barriers and portable attachment kinds.
// v2.22.45 - Verify startup receipt account, history and mutation boundaries.
// v2.22.44 - Verify ordinary page retention and encrypted-session lifecycle boundaries.
// v2.22.42 - Verify timer projection, historical preservation and active-run boundaries.
pub const PATH: &str = "com/ofairyo/gridtimer/ui/TenfoldEditingTest.kt";

// Execute the repository's own transaction and finance mutation bodies with
// deterministic storage ports. The fixture never duplicates their commit logic.
pub fn finance_repository_fixture() -> String {
    let repository = super::kotlin_sources::SOURCES
        .iter()
        .find(|source| source.path.ends_with("/TimerRepository.kt"))
        .unwrap()
        .contents;
    fn section<'a>(source: &'a str, start: &str, end: &str) -> &'a str {
        let from = source.find(start).unwrap();
        let to = from + source[from..].find(end).unwrap();
        &source[from..to]
    }
    let finance = section(
        repository,
        "    suspend fun updateFinanceProfile(",
        "    suspend fun restoreFinanceProfileSafely(",
    );
    let transaction = section(
        repository,
        "    private suspend fun updateDataDetailed(",
        "    private class RevisionOverflowException",
    );
    let results = section(
        repository,
        "private data class DataUpdateAttempt(",
        "private data class NoteDraftRecovery(",
    );
    format!("{results}\n{FINANCE_FIXTURE_PREFIX}\n{finance}\n{transaction}\n}}\n")
}

pub fn render() -> String {
    format!("{CONTENTS}\n{}", finance_repository_fixture())
}

const FINANCE_FIXTURE_PREFIX: &str = r####"
private class FinanceRepositoryStorageFixture(initial: FinanceProfile) {
    private val _appData = kotlinx.coroutines.flow.MutableStateFlow(AppData(financeProfile = initial))
    val data: AppData get() = _appData.value
    var failWrites = false
    var publishedAtPersist: AppData? = null
    private val writeMutex = Mutex()
    private var activeWorkspaceKey = "guest"
    private var pendingPersistJob: kotlinx.coroutines.Job? = null
    private var dirtySnapshot: AppData? = null
    private var lastPersistedSnapshot: AppData? = null
    private val _syncSession = kotlinx.coroutines.flow.MutableStateFlow(SyncAccountSession())
    private val json = Json { encodeDefaults = true }
    private val TAG = "FinanceStorageFixture"
    private class RevisionOverflowException(message: String) : IllegalStateException(message)
    private suspend fun awaitInitialized() = Unit
    private fun now() = 1_800_000_000_000L
    private fun reportPersistenceReadOnly() = false
    private fun persistenceBlockedUpdateAttempt() = DataUpdateAttempt(false)
    private fun decodeNativeAppData(raw: String?): AppData? = raw?.let { json.decodeFromString<AppData>(it) }
    private fun stampChangedFieldRevisions(previous: AppData, next: AppData, mutationAt: Long) = next
    private fun logDiagnosticEvent(category: String, message: String, throwable: Throwable? = null) = Unit
    private fun updateSyncSession(value: SyncAccountSession) { _syncSession.value = value }
    private fun syncMicroBreakAlarm(data: AppData) = Unit
    private fun schedulePersist() = Unit
    private fun schedulePersistRetry() = Unit
    private fun persistSafelyDetailed(updated: AppData): PersistAttempt {
        publishedAtPersist = _appData.value
        return if (failWrites) PersistAttempt(false, NoteSaveFailure.STORAGE_FULL) else PersistAttempt(true)
    }
    private fun flushPersistLockedDetailed(updated: AppData) = persistSafelyDetailed(updated)
    fun observeAnotherWrite(profile: FinanceProfile) { _appData.value = _appData.value.copy(financeProfile = profile) }
"####;

pub const CONTENTS: &str = r####"package com.ofairyo.gridtimer.ui

import android.util.Log
import com.ofairyo.gridtimer.data.*
import androidx.compose.ui.unit.dp
import com.ofairyo.gridtimer.core.NativeOptimizerBridge
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.withContext
import kotlinx.coroutines.sync.withLock
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import com.ofairyo.gridtimer.data.NoteBlock
import com.ofairyo.gridtimer.data.NoteBlockType
import com.ofairyo.gridtimer.data.AppData
import com.ofairyo.gridtimer.data.NoteEntry
import com.ofairyo.gridtimer.data.NoteEncryptionEnvelope
import com.ofairyo.gridtimer.data.TimerRepository
import com.ofairyo.gridtimer.data.TimerSession
import com.ofairyo.gridtimer.data.TimerSlot
import com.ofairyo.gridtimer.data.DataTombstone
import com.ofairyo.gridtimer.data.TOMBSTONE_ENTITY_SESSION
import com.ofairyo.gridtimer.data.timerActionProjection
import com.ofairyo.gridtimer.data.mergeTimerAction
import com.ofairyo.gridtimer.data.SnapshotPrivacyRewrite
import com.ofairyo.gridtimer.data.requirePrivacySnapshotSchema
import kotlinx.serialization.encodeToString
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.async
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.coroutines.sync.Mutex
import kotlin.coroutines.intrinsics.suspendCoroutineUninterceptedOrReturn
import com.ofairyo.gridtimer.data.snapshotFutureSchema
import com.ofairyo.gridtimer.data.snapshotMediaReferences
import kotlinx.serialization.decodeFromString
import kotlinx.serialization.json.Json
import com.ofairyo.gridtimer.diagnostics.collectAnrTrace
import kotlin.coroutines.startCoroutine
import org.junit.Assert.*
import org.junit.Test
import com.ofairyo.gridtimer.notifications.AlarmDeliveryCompletion
import com.ofairyo.gridtimer.notifications.TimerBellGate
import com.ofairyo.gridtimer.data.TimerBellToken
import com.ofairyo.gridtimer.data.MicroBreakPhase
import com.ofairyo.gridtimer.data.MicroBreakTransition
import com.ofairyo.gridtimer.data.MicroBreakTransitionType
import com.ofairyo.gridtimer.data.AppDataMicroBreakResolution
import com.ofairyo.gridtimer.data.currentBellTransitions
import com.ofairyo.gridtimer.data.finishTimerTransition
import com.ofairyo.gridtimer.data.TimerBellDispatch
import com.ofairyo.gridtimer.data.resolveMicroBreak
import com.ofairyo.gridtimer.data.bellToken
import kotlinx.coroutines.launch
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.CompletableDeferred

class SyncResponseLimitTest {
    @Test fun oversizedBodyNeverReturnsAPrefix() {
        val json = "{\"msg\":\"中文😀\"}"
        val bytes = json.toByteArray()
        fun read(input: java.io.InputStream) =
            com.ofairyo.gridtimer.data.readSyncJson(input, bytes.size)
        org.junit.Assert.assertEquals(json, read(bytes.inputStream()))
        val excess = (bytes + ByteArray(8192) { 32 }).inputStream()
        org.junit.Assert.assertThrows(java.io.IOException::class.java) { read(excess) }
        org.junit.Assert.assertEquals(8191, excess.available())
        org.junit.Assert.assertThrows(java.io.IOException::class.java) {
            read(byteArrayOf(123, -61, 125).inputStream())
        }
    }

    @Test fun attachmentBudgetMatchesPaddedEncodingAndRejectsImpossibleSizes() {
        for (n in listOf(1, 2, 3, 4, 16384)) {
            org.junit.Assert.assertEquals(java.util.Base64.getEncoder().encodeToString(ByteArray(n)).length,
                com.ofairyo.gridtimer.data.mediaEncodedLength(n.toLong()))
        }
        org.junit.Assert.assertEquals(22369624, com.ofairyo.gridtimer.data.mediaEncodedLength(16777216L))
        for (n in listOf(-1L, 0L, 16777217L, Long.MAX_VALUE)) {
            org.junit.Assert.assertThrows(IllegalArgumentException::class.java) {
                com.ofairyo.gridtimer.data.mediaEncodedLength(n)
            }
        }
    }
}

class DocumentInputGuardTest {
    @Test fun hintIsOnlyAFastPathAndNeverOwnsFocus() {
        val a = NoteBlock(id = "a", type = NoteBlockType.TEXT)
        val b = NoteBlock(id = "b", type = NoteBlockType.TEXT)
        val image = a.copy(type = NoteBlockType.IMAGE)
        for (blocks in listOf(emptyList(), listOf(a, b), listOf(b, a), listOf(b),
                listOf(image), listOf(image, a), listOf(a, image))) {
            for (id in listOf("a", "b", "gone")) for (hint in -2..4) {
                assertEquals(blocks.any { it.id == id && it.type == NoteBlockType.TEXT },
                    documentAcceptsBodyInput(blocks, id, hint))
            }
        }
        var reads = 0
        val many = object : AbstractList<NoteBlock>() {
            override val size = 50000
            override fun get(index: Int): NoteBlock { reads++; return if (index == size - 1) a else b }
        }
        repeat(256) { assertTrue(documentAcceptsBodyInput(many, "a", many.lastIndex)) }
        assertEquals(256, reads)
    }

    @Test fun slashPreservesWhitespaceAndCompositionWithoutReadingOtherInput() {
        val blank = " \t\n\u3000\u00a0"
        for (previous in listOf("", blank, "字", blank + "字"))
            for (updated in listOf("", "/", "／", "字", "/1"))
                for (composing in listOf(false, true)) {
                    assertEquals(previous.isBlank() && !composing && updated == "/",
                        documentOpensSlashCommand(previous, updated, composing))
                }
        val unread = object : CharSequence {
            override val length: Int get() = error("previous paragraph must not be read")
            override fun get(index: Int): Char = error("unexpected read")
            override fun subSequence(startIndex: Int, endIndex: Int): CharSequence = error("unexpected slice")
        }
        assertFalse(documentOpensSlashCommand(unread, "x", false))
        assertFalse(documentOpensSlashCommand(unread, "/", true))
    }
}

class NoteDraftJournalWriteReceiptTest {
    @Test fun writtenDraftIsReadBackWithExactUtf8Bytes() {
        val target = java.io.File.createTempFile("note-draft", ".json")
        try {
            val content = "{\"draft\":\"便签🙂\\r\\n\\u0000" + "资料".repeat(10_000) + "\"}"
            val prepared = content.toByteArray(Charsets.UTF_8)
            target.writeBytes(prepared)
            assertEquals(content, readBackNoteDraftJournalWrite(target, prepared))
            val different = prepared.copyOf()
            different[32 * 1024] = (different[32 * 1024].toInt() xor 1).toByte()
            target.writeBytes(different)
            assertTrue(runCatching { readBackNoteDraftJournalWrite(target, prepared) }.isFailure)
            assertArrayEquals(different, target.readBytes())
        } finally {
            target.delete()
        }
    }

    @Test fun differentAndIncompleteReadbacksLeaveTheObservedFileUntouched() {
        val target = java.io.File.createTempFile("note-draft", ".json")
        try {
            val prepared = "{\"draft\":\"new\"}".toByteArray(Charsets.UTF_8)
            val previous = "{\"draft\":\"old\"}".toByteArray(Charsets.UTF_8)
            assertEquals(prepared.size, previous.size)
            for (observed in listOf(previous, prepared.copyOf(prepared.size - 1), prepared + 0.toByte())) {
                target.writeBytes(observed)
                assertTrue(runCatching { readBackNoteDraftJournalWrite(target, prepared) }.isFailure)
                assertArrayEquals(observed, target.readBytes())
            }
        } finally {
            target.delete()
        }
    }
}

class DocumentGripOwnershipTest {
    @Test fun detachedHeldGripStopsWithoutDroppingAndReleasesItsItemOnce() {
        val owner = DocumentGripOwnership()
        var continuation: kotlin.coroutines.Continuation<Unit>? = null
        var terminal: Result<Unit>? = null
        var pins = 0
        val drops = mutableListOf<Boolean>()
        val active: suspend () -> Unit = {
            owner.during {
                owner.acquire({ true }, { drops += it }, { pins++; { pins-- } })
                kotlin.coroutines.suspendCoroutine<Unit> { continuation = it }
            }
        }
        active.startCoroutine(object : kotlin.coroutines.Continuation<Unit> {
            override val context = kotlin.coroutines.EmptyCoroutineContext
            override fun resumeWith(result: Result<Unit>) { terminal = result }
        })
        assertTrue(owner.active)
        assertEquals(1, pins)
        val detach = java.util.concurrent.CancellationException("grip detached")
        requireNotNull(continuation).resumeWith(Result.failure(detach))
        assertSame(detach, requireNotNull(terminal).exceptionOrNull())
        assertFalse(owner.active)
        assertEquals(listOf(false), drops)
        assertEquals(0, pins)
        owner.finish(true)
        assertEquals(listOf(false), drops)
    }

    @Test fun onlyAcceptedGesturesPinAndAPhysicalDropCommitsOnce() {
        val owner = DocumentGripOwnership()
        val drops = mutableListOf<Boolean>()
        var pins = 0
        fun start(accept: Boolean) = owner.acquire({ accept }, { drops += it }, { pins++; { pins-- } })
        start(false)
        assertFalse(owner.active)
        assertEquals(0, pins)
        start(true)
        start(true)
        assertTrue(owner.active)
        assertEquals(1, pins)
        owner.finish(true)
        owner.finish(false)
        assertEquals(listOf(true), drops)
        assertEquals(0, pins)
        start(true)
        owner.finish(false)
        assertEquals(listOf(true, false), drops)
        assertEquals(0, pins)
    }
}

class SnapshotStorageDigestTest {
    @Test fun digestMatchesIndependentUtf8ProtocolVectors() {
        val raw = "{\"schemaVersion\":15,\"notes\":[{\"text\":\"知识🙂é\\r\\n\\u0000\"}]}"
        val owner = "访客/资料-é🙂"
        val digests = SnapshotStorageDigests
        // Independently hashed UTF-8 bytes: envelope prefix ends in a literal NUL;
        // the quoted JSON retains its literal backslash escape bytes.
        assertEquals("fcf54f7daaf08ef961aaf3d9f5e5b6a2f78fe945e0c9894872078303d105e7c5", digests.payload(raw))
        assertEquals(
            "84aa347812618e406aeebf16123648045b371746b08c85529becafc1170d9768",
            digests.envelope("snapshot_history", Long.MAX_VALUE.toString(), owner,
                15, Long.MAX_VALUE - 1, Int.MAX_VALUE, raw, 1_700_000_000_000L)
        )
    }

    @Test fun streamedEnvelopeMatchesLegacyBytesAcrossUtf16Boundaries() {
        val high = '\uD83D'
        val low = '\uDE42'
        val owner = "账户$high"
        for (raw in listOf("", "$low 末尾$high", "\u0000\r\n\t🙂e\u0301", "保存资料正文".repeat(10_000))) {
            val canonical = listOf("gridtimer-snapshot-envelope-v1", "current_snapshot", owner, owner,
                "15", "42", "1", "99", raw).joinToString("\u0000")
            assertEquals(legacyDigest(raw), SnapshotStorageDigests.payload(raw))
            assertEquals(legacyDigest(canonical),
                SnapshotStorageDigests.envelope("current_snapshot", owner, owner, 15, 42, 1, raw, 99))
        }
    }

    private fun legacyDigest(value: String): String = java.security.MessageDigest.getInstance("SHA-256")
        .digest(value.toByteArray(Charsets.UTF_8)).joinToString("") { "%02x".format(it.toInt() and 0xff) }
}

class TenfoldEditingTest {
    @Test fun partialPasteKeepsTheSelectedBoundaryEvenWhenTheFirstDigitRepeats() {
        for (limit in listOf(32, 120)) {
            val seed = "6025917438".repeat(12).take(limit - 1)
            val saved = mutableListOf<String>()
            val field = BoundedEntry(seed, limit) { saved += it }
            field.edit(TextFieldValue("68$seed", TextRange(2)))
            assertEquals(TextFieldValue("6$seed", TextRange(1)), field.value)
            assertEquals(listOf("6$seed"), saved)
            field.edit(TextFieldValue("6$seed" + "6", TextRange(limit + 1)))
            assertEquals(TextFieldValue("6$seed", TextRange(limit)), field.value)
            assertEquals(1, saved.size)
        }
        val base = TextFieldValue("a中6尾", TextRange(2, 1))
        assertEquals(TextFieldValue("a66尾", TextRange(2)),
            boundedFieldEdit(base, TextFieldValue("a686尾", TextRange(3)), 4))
        val one = TextFieldValue("🙂尾", TextRange(0))
        assertEquals(one, boundedFieldEdit(one, TextFieldValue("🙂x🙂尾", TextRange(3)), 4))
        // A stale caret must not force a valid paste onto another range.
        assertEquals("中乙丙", boundedFieldEdit(TextFieldValue("乙丙", TextRange(2)),
            TextFieldValue("中文乙丙", TextRange(2)), 3).text)
        val multiline = BoundedEntry("6尾", 4) {}
        multiline.edit(TextFieldValue("6\r\n86尾", TextRange(4)))
        assertEquals(TextFieldValue("6 6尾", TextRange(2)), multiline.value)
    }

    @Test fun archiveRequiresTheExactPayloadAndItsOriginalRowIdentity() {
        val verifier = com.ofairyo.gridtimer.data.SnapshotStorageDigests
        val raw = "原文".toByteArray(Charsets.UTF_8) + byteArrayOf(0xc0.toByte(), 0xaf.toByte())
        val digest = "22045650bd136bfab4ee5d3618d84f2848ce6cfcc330897be9a34dbb9c600976"
        val envelope = "79672c434abc8119ce626bef8a65f4235c6fe14c14ed1f18be9961df43c3e05a"
        fun valid(bytes: ByteArray = raw, id: String = "43", owner: String = "guest",
            hash: String = digest, binding: String = envelope) = try {
            verifier.verifyQuarantinedBytes("snapshot_history", id, owner, 15, 42, 1, bytes, 99, hash, binding)
            true
        } catch (_: IllegalStateException) { false }
        assertTrue(valid())
        assertTrue(valid(binding = ""))
        assertFalse(valid(id = "44"))
        assertFalse(valid(owner = "inactive"))
        assertFalse(valid(hash = "0".repeat(64)))
        assertFalse(valid(binding = envelope.drop(1)))
        assertFalse(valid(bytes = raw.toString(Charsets.UTF_8).toByteArray(Charsets.UTF_8), binding = ""))
    }

    @Test fun homeThenInputPreservesTheOriginalSuffixAndOnlyCommitsOneEdit() {
        val old = "6025917438".repeat(11) + "987654321"
        for (source in listOf(android.view.InputDevice.SOURCE_KEYBOARD, android.view.InputDevice.SOURCE_UNKNOWN)) {
            val commits = mutableListOf<String>()
            val input = BoundedEntry(old) { commits += it }
            input.edit(input.value.copy(selection = TextRange(old.length)))
            val end = input.value
            fun press(code: Int, char: Int = 0, single: Boolean = true, plain: Boolean = true) =
                directTitleEdit(input.value, source, true, false, plain, false, false, code, char, single)
            assertNull(press(android.view.KeyEvent.KEYCODE_MOVE_HOME, single = false))
            assertNull(press(android.view.KeyEvent.KEYCODE_MOVE_HOME, plain = false))
            val home = press(android.view.KeyEvent.KEYCODE_MOVE_HOME)
            assertEquals(TextRange(0), home?.selection)
            input.edit(requireNotNull(home))
            assertTrue(commits.isEmpty())
            input.edit(requireNotNull(press(android.view.KeyEvent.KEYCODE_4, '4'.code)))
            input.edit(requireNotNull(press(android.view.KeyEvent.KEYCODE_5, '5'.code)))
            input.sync(end, "stale")
            assertEquals(listOf("4$old"), commits)
            assertEquals("4$old", input.value.text)
            assertEquals(TextRange(1), input.value.selection)
            input.edit(requireNotNull(press(android.view.KeyEvent.KEYCODE_MOVE_END)))
            assertEquals(TextRange(120), input.value.selection)
            input.sync(input.value, old)
            assertEquals(end, input.value)
            assertEquals(1, commits.size)
        }
    }

    @Test fun quarantinedBytesDistinguishLiteralReplacementFromInvalidEncoding() {
        val verifier = com.ofairyo.gridtimer.data.SnapshotStorageDigests
        assertNull(verifier.lossySource("正文🙂") { error("ordinary text must not require a second read") })
        val visible = "原文\uFFFD"
        assertNull(verifier.lossySource(visible) { visible.toByteArray(Charsets.UTF_8) })
        val damaged = "原文".toByteArray(Charsets.UTF_8) + byteArrayOf(0xc0.toByte(), 0xaf.toByte())
        val decoded = damaged.toString(Charsets.UTF_8)
        val exact = verifier.lossySource(decoded) { damaged } ?: throw AssertionError("Missing original bytes")
        assertTrue(damaged.contentEquals(exact))
        assertFalse(verifier.payload(decoded) == verifier.payloadBytes(exact))
        assertEquals("22045650bd136bfab4ee5d3618d84f2848ce6cfcc330897be9a34dbb9c600976", verifier.payloadBytes(exact))
        assertEquals("79672c434abc8119ce626bef8a65f4235c6fe14c14ed1f18be9961df43c3e05a", verifier.envelopeBytes("snapshot_history", "43", "guest",
            15, 42, 1, exact, 99L))
    }

    @Test fun selectingStickyTitleReplacesTheEntirePreviousValueBeforeLayout() {
        val input = "6025917438".repeat(11) + "987654321"
        val initial = TextFieldValue("62490713", TextRange(8))
        fun select(field: TextFieldValue = initial, source: Int = android.view.InputDevice.SOURCE_KEYBOARD,
            virtual: Boolean = true, soft: Boolean = false, key: Int = android.view.KeyEvent.KEYCODE_A) =
            directTitleEdit(field, source, virtual, soft, false, false, true, key, 0)
        for (source in listOf(android.view.InputDevice.SOURCE_KEYBOARD, android.view.InputDevice.SOURCE_UNKNOWN)) {
            var live = requireNotNull(select(source = source))
            assertEquals(TextRange(0, initial.text.length), live.selection)
            for (digit in input) {
                live = requireNotNull(directTitleEdit(live, source, true, false, true, false,
                    false, android.view.KeyEvent.KEYCODE_0 + (digit - '0'), digit.code))
            }
            assertEquals(input, live.text)
            assertEquals(TextRange(input.length), live.selection)
            val extended = directTitleEdit(live.copy(selection = TextRange(0)), source,
                true, false, true, false, false, android.view.KeyEvent.KEYCODE_1, '1'.code)
            assertEquals("1" + input, extended?.text)
        }
        assertNull(select(virtual = false))
        assertNull(select(soft = true))
        assertNull(select(key = android.view.KeyEvent.KEYCODE_C))
        assertNull(select(source = android.view.InputDevice.SOURCE_DPAD))
        assertNull(select(initial.copy(composition = TextRange(1, 3))))
        assertNull(directTitleEdit(initial, android.view.InputDevice.SOURCE_KEYBOARD, true,
            false, true, false, false, android.view.KeyEvent.KEYCODE_ENTER, 10))
    }

    @Test fun untitledStickyKeepsAuthoredSourceThroughEdits() {
        val content = "\n# 原文  标题\n\n第二行  \n"
        val note = NoteEntry(id = "first", title = "", document = NoteDocument(
            blocks = listOf(NoteBlock(id = "block", type = NoteBlockType.TEXT, text = content))))
        val draft = note.toSmartisanDraft()
        assertEquals("", draft.title)
        assertEquals(content, draft.plainBody)
        fun persisted(body: String) = note.toSmartisanDraftNote(draft.title, body, draft.richBodyHtml,
            false, note.accentSeed, note.folderId, note.pinned, now = 42L)
        assertSame(note, persisted(draft.plainBody))
        val changed = persisted(content + "  新段落\n\n")
        assertEquals("", changed.title)
        assertEquals("block", changed.document.blocks.single().id)
        assertEquals(content + "  新段落\n\n", changed.toSmartisanDraft().plainBody)
        assertEquals("\n\n", note.copy(title = "保留空行").toSmartisanDraftNote("保留空行", "\n\n", "",
            false, note.accentSeed, note.folderId, note.pinned, now = 43L).toSmartisanDraft().plainBody)
    }

    @Test fun lateStickyRewriteCannotReplaceAnotherDraft() {
        val source = SmartisanNoteEditSnapshot("", "正文", "", "", false, "amber", null, false)
        val configuration = AiConfiguration("", "", "local")
        val request = StickyRewriteTarget("guest", "note", "revision", source, configuration)
        fun accepts(owner: String = "guest", id: String = "note", version: String = "revision",
            draft: SmartisanNoteEditSnapshot = source, settings: AiConfiguration = configuration) =
            request.accepts(owner, id, version, draft, settings)
        assertTrue(accepts(draft = source.copy()))
        assertFalse(accepts(draft = source.copy(plainBody = "正文 ")))
        assertFalse(accepts(draft = source.copy(title = "标题")))
        assertFalse(accepts(draft = source.copy(richTextEnabled = true)))
        assertFalse(accepts(owner = "account"))
        assertFalse(accepts(id = "other"))
        assertFalse(accepts(version = "new"))
        assertFalse(accepts(settings = configuration.copy(model = "other")))
    }

    @Test fun idleReclaimYieldsToManualStorageEvenAfterPacking() {
        fun due(now: Long, resumed: Long = 1_000L, running: Boolean = false,
            ended: Long = 0L, physical: Long = 0L, finished: Boolean = false) =
            idleReclaimDue(now, resumed, running, ended, physical, finished)
        assertTrue(due(2_000L, resumed = 0L))
        assertFalse(due(60_999L))
        assertTrue(due(61_000L))
        assertFalse(due(500_000L, resumed = 499_000L, finished = true))
        assertFalse(due(500_000L, running = true, finished = true))
        assertFalse(due(500_000L, ended = 440_001L, finished = true))
        assertTrue(due(500_000L, ended = 440_000L))
        assertFalse(due(500_000L, physical = 490_000L))
        assertTrue(due(500_000L, physical = 490_000L, finished = true))
        assertTrue(due(500_000L, physical = 440_000L))
    }

    @Test fun legacyHistoryRequiresUncompressedTextAndAnOriginalDigest() {
        val sha = "ab04".repeat(16)
        fun accepts(encoding: Int = 0, type: String = "text", bytes: Long = 24312L,
            digest: String = sha, envelope: String = "") =
            canPackLegacyHistory(encoding, type, bytes, digest, envelope)
        assertTrue(accepts())
        assertTrue(accepts(digest = sha.uppercase(), bytes = 2097152L))
        assertFalse(accepts(encoding = 1))
        assertFalse(accepts(encoding = 2))
        assertFalse(accepts(type = "blob"))
        assertFalse(accepts(bytes = 0L))
        assertFalse(accepts(bytes = 2097153L))
        assertFalse(accepts(digest = ""))
        assertFalse(accepts(digest = sha.drop(1)))
        assertFalse(accepts(digest = sha.drop(1) + "z"))
        assertFalse(accepts(envelope = " "))
        assertFalse(accepts(envelope = sha))
    }

    @Test fun fullIncomeSourceAcceptsOnlyTheAvailableReplacement() {
        val source = "x".repeat(29) + "🙂尾"
        assertEquals(source, boundedPlainField(source, "1" + source, 32))
        assertEquals("12" + source.drop(2), boundedPlainField(source, "1234" + source.drop(2), 32))
        assertEquals(source.drop(1), boundedPlainField(source.drop(1), "🙂" + source.drop(1), 32))
        assertEquals(source, boundedPlainField(source, "x".repeat(29) + "🙂1尾", 32))
        assertEquals("", boundedPlainField("", "a", 0))
        assertEquals("abc", boundedPlainField("abcd", "abc", 2))
    }

    @Test fun knowledgeTitleOverflowKeepsExistingSuffix() {
        val full = "a".repeat(117) + "🙂尾"
        assertEquals(full, boundedKnowledgeTitle(full, "新" + full))
        assertEquals("中" + full.drop(1), boundedKnowledgeTitle(full, "中文" + full.drop(1)))
        assertEquals(full, boundedKnowledgeTitle(full, full + "🙂"))
        val oneLeft = full.drop(1)
        assertEquals(oneLeft, boundedKnowledgeTitle(oneLeft, "🙂" + oneLeft))
        assertEquals("中" + oneLeft, boundedKnowledgeTitle(oneLeft, "中🙂" + oneLeft))
        assertEquals("前 后", boundedKnowledgeTitle("", "前\r\n后"))
        assertEquals(full + "长", boundedKnowledgeTitle(full + "长标题", full + "长"))
    }

    @Test fun verticalKeysRequireACollapsedCommittedCaretAndCurrentLayout() {
        val live = TextFieldValue("甲乙\n丙", TextRange(1))
        fun step(field: TextFieldValue = live, text: String? = live.text,
            source: Int = android.view.InputDevice.SOURCE_KEYBOARD, virtual: Boolean = true,
            soft: Boolean = false, plain: Boolean = true,
            key: Int = android.view.KeyEvent.KEYCODE_DPAD_UP) =
            documentVerticalStep(field, text, source, virtual, soft, plain, key)
        assertEquals(-1, step())
        assertEquals(1, step(source = android.view.InputDevice.SOURCE_UNKNOWN, key = android.view.KeyEvent.KEYCODE_DPAD_DOWN))
        assertNull(step(text = "乙甲\n丙"))
        assertNull(step(text = null))
        assertNull(step(field = live.copy(composition = TextRange(0, 1))))
        assertNull(step(field = live.copy(selection = TextRange(1, 0))))
        assertNull(step(plain = false))
        assertNull(step(virtual = false))
        assertNull(step(soft = true))
        assertNull(step(source = android.view.InputDevice.SOURCE_DPAD))
        assertNull(step(key = android.view.KeyEvent.KEYCODE_DPAD_LEFT))
    }

    @Test fun unclassifiedVirtualSpacesStayWithDigitsOutsideComposition() {
        val base = TextFieldValue("719", TextRange(1, 2))
        fun edit(live: TextFieldValue = base, virtual: Boolean = true, soft: Boolean = false,
            plain: Boolean = true, unicode: Int = ' '.code) = directDocumentEdit(live,
            android.view.InputDevice.SOURCE_UNKNOWN, virtual, soft, plain, false, android.view.KeyEvent.KEYCODE_SPACE, unicode)
        val first = edit()
        assertEquals("7 9", first?.text)
        val second = edit(requireNotNull(first))
        assertEquals("7  9", second?.text)
        assertEquals(TextRange(3), second?.selection)
        assertNull(edit(soft = true))
        assertNull(edit(virtual = false))
        assertNull(edit(plain = false))
        assertNull(edit(unicode = '7'.code))
        assertNull(edit(base.copy(composition = TextRange(0, 1))))
    }


    @Test fun hardwareBackDismissesOnlyOneKeyboardWithoutInterceptingComposition() {
        val press = DocumentKeyboardBack()
        val field = TextFieldValue("123", TextRange(3))
        val composing = field.copy(composition = TextRange(0, 3))
        assertFalse(press.begin(1, true, composing))
        assertFalse(press.begin(2, true, field.copy(selection = TextRange(0, 2))))
        assertTrue(press.begin(3, true, field))
        assertFalse(press.release(2, false, field))
        assertFalse(press.release(3, true, field))
        assertTrue(press.begin(4, true, field))
        assertFalse(press.release(4, false, composing))
        assertTrue(press.begin(5, true, field))
        assertTrue(press.release(5, false, field))
        assertFalse(press.release(5, false, field))
        assertFalse(press.begin(6, false, field))
    }

    @Test fun documentDigitSourceChangesPreserveSelectionAndRespectImeOwnership() {
        val selection = TextFieldValue("a23b", TextRange(3, 1))
        fun edit(live: TextFieldValue = selection, source: Int = android.view.InputDevice.SOURCE_UNKNOWN,
            virtual: Boolean = true, soft: Boolean = false, plain: Boolean = true,
            keyCode: Int = android.view.KeyEvent.KEYCODE_7, value: Int = '7'.code) =
            directDocumentEdit(live, source, virtual, soft, plain, false, keyCode, value)
        val changed = requireNotNull(edit())
        assertEquals("a7b", changed.text)
        assertEquals(TextRange(2), changed.selection)
        assertEquals("a77b", edit(changed, android.view.InputDevice.SOURCE_KEYBOARD)?.text)
        assertNull(edit(virtual = false))
        assertNull(edit(soft = true))
        assertNull(edit(plain = false))
        assertNull(edit(source = android.view.InputDevice.SOURCE_DPAD))
        assertNull(edit(value = '9'.code))
        assertNull(edit(keyCode = android.view.KeyEvent.KEYCODE_A, value = 'a'.code))
        assertNull(edit(selection.copy(composition = TextRange(1, 3))))
        val firstEnter = requireNotNull(edit(TextFieldValue(""),
            keyCode = android.view.KeyEvent.KEYCODE_ENTER, value = 0))
        val secondEnter = requireNotNull(edit(firstEnter,
            keyCode = android.view.KeyEvent.KEYCODE_ENTER, value = 0))
        val thirdEnter = requireNotNull(edit(secondEnter,
            keyCode = android.view.KeyEvent.KEYCODE_ENTER, value = 0))
        assertEquals("\n\n\n", thirdEnter.text)
        assertEquals(TextRange(3), thirdEnter.selection)
        assertNull(edit(TextFieldValue(""), virtual = false,
            keyCode = android.view.KeyEvent.KEYCODE_ENTER, value = 0))
        assertNull(edit(TextFieldValue(""), soft = true,
            keyCode = android.view.KeyEvent.KEYCODE_ENTER, value = 0))
    }

    @Test fun consecutiveVirtualDeleteAndDigitEditTheSameLiveDocumentBeforeRecomposition() {
        val keyboard = android.view.InputDevice.SOURCE_KEYBOARD
        val unknown = android.view.InputDevice.SOURCE_UNKNOWN
        val del = android.view.KeyEvent.KEYCODE_DEL
        val initial = "7391804025006010"
        fun apply(field: TextFieldValue, source: Int, key: Int, char: Int) =
            requireNotNull(directDocumentEdit(field, source, true, false, true, false, key, char))
        var live = TextFieldValue(initial, TextRange(initial.length))
        repeat(3000) { index ->
            val deleteSource = if (index % 2 == 0) keyboard else unknown
            live = apply(live, deleteSource, del, 0)
            assertEquals(initial.dropLast(1), live.text)
            assertEquals(TextRange(15), live.selection)
            val digit = if (index % 2 == 0) '1' else '0'
            live = apply(live, keyboard, android.view.KeyEvent.KEYCODE_0 + (digit - '0'), digit.code)
            assertEquals(initial.dropLast(1) + digit, live.text)
            assertEquals(TextRange(16), live.selection)
        }
        val afterTwo = apply(apply(live, keyboard, del, 0), keyboard, del, 0)
        assertEquals(initial.dropLast(2), afterTwo.text)
        assertEquals(TextRange(14), afterTwo.selection)
    }

    @Test fun virtualDeleteMatchesSelectedRangeOrDefersToPlatformAndBlockHandlers() {
        val keyboard = android.view.InputDevice.SOURCE_KEYBOARD
        fun del(field: TextFieldValue, source: Int = keyboard, virtual: Boolean = true,
            soft: Boolean = false, plain: Boolean = true, shifted: Boolean = false) =
            directDocumentEdit(field, source, virtual, soft, plain, shifted, android.view.KeyEvent.KEYCODE_DEL, 0)
        for (selection in listOf(TextRange(1, 3), TextRange(3, 1))) {
            val field = TextFieldValue("abcd", selection)
            val reference = androidx.compose.ui.text.input.EditProcessor()
            reference.reset(field, null)
            assertEquals(reference.apply(listOf(androidx.compose.ui.text.input.BackspaceCommand())), del(field))
        }
        val middle = TextFieldValue("abcd", TextRange(2))
        assertEquals(TextFieldValue("acd", TextRange(1)), del(middle))
        assertNull(del(middle, virtual = false))
        assertNull(del(middle, soft = true))
        assertNull(del(middle, plain = false))
        assertNull(del(middle, shifted = true))
        assertNull(del(middle, source = android.view.InputDevice.SOURCE_DPAD))
        assertNull(del(middle.copy(composition = TextRange(0, 2))))
        assertNull(del(middle.copy(selection = TextRange(0))))
        assertNull(del(TextFieldValue("")))
        for (cluster in listOf("汉", "👩‍💻", "e\u0301", "1\uFE0F\u20E3", "🇨🇳", "\r\n")) {
            val text = "a" + cluster + "b"
            assertNull(del(TextFieldValue(text, TextRange(1 + cluster.length))))
        }
        assertNull(del(TextFieldValue("a\u0301b", TextRange(1))))
    }

    @Test fun pendingStickyEnterIgnoresOnlyTheSameProcessorResultBeforeProjection() {
        val prefix = "1".repeat(206)
        val composed = TextFieldValue(prefix, TextRange(206))
        val processor = androidx.compose.ui.text.input.EditProcessor()
        processor.reset(composed, null)
        val frame = StickyEnterFrame()
        val digit = processor.apply(listOf(androidx.compose.ui.text.input.CommitTextCommand("0", 1)))
        assertTrue(frame.acceptFieldEdit(composed, digit))
        val entered = TextFieldValue(digit.text + "\n", TextRange(208))
        frame.appliedEnter(digit, entered)
        val echo = processor.apply(listOf(androidx.compose.ui.text.input.FinishComposingTextCommand()))
        // BasicTextField compares with the last composed value, not the newer app value.
        assertNotEquals(composed, echo)
        assertEquals(digit, echo)
        assertFalse(frame.acceptFieldEdit(entered, echo))
        val repeated = TextFieldValue(entered.text + "\n", TextRange(209))
        frame.appliedEnter(entered, repeated)
        assertFalse(frame.acceptFieldEdit(repeated, echo))
        processor.reset(entered, null)
        val deleted = processor.apply(listOf(androidx.compose.ui.text.input.DeleteSurroundingTextCommand(1, 0)))
        assertEquals(echo, deleted)
        assertTrue(StickyEnterFrame().acceptFieldEdit(entered, deleted))
    }

    @Test fun earlierPhysicalDigitCanReachTheProcessorAfterTheEighthEnter() {
        val prefix = (1..5).joinToString("") { row ->
            "0$row" + "12345678909876543210".repeat(2).drop(2) + "\n".repeat(listOf(1,2,3,1,1)[row - 1])
        }.dropLast(2)
        assertEquals(206, prefix.length)
        val base = TextFieldValue(prefix, TextRange(206))
        val entered = TextFieldValue(prefix + "\n", TextRange(207))
        val processor = androidx.compose.ui.text.input.EditProcessor()
        processor.reset(base, null)
        val frame = StickyEnterFrame()
        frame.observeDigit(base, '0'.code, 4, 10L)
        frame.appliedEnter(base, entered)
        assertFalse(frame.acceptFieldEdit(entered, base.copy()))
        val digit = processor.apply(listOf(androidx.compose.ui.text.input.CommitTextCommand("0", 1)))
        assertEquals(207, digit.text.length)
        val ordered = requireNotNull(frame.lateDigit(entered, digit, 100L))
        assertEquals(TextFieldValue(prefix + "0\n", TextRange(208)), ordered)
        frame.appliedEnter(digit, ordered)
        assertFalse(frame.acceptFieldEdit(ordered, digit.copy()))
        processor.reset(ordered, null)
        val deleted = processor.apply(listOf(androidx.compose.ui.text.input.DeleteSurroundingTextCommand(1, 0)))
        assertEquals(digit, deleted)
        assertTrue(StickyEnterFrame().acceptFieldEdit(ordered, deleted))
        frame.observeDigit(ordered, -1, 4, 90L) // physical Backspace before recomposition
        assertTrue(frame.acceptFieldEdit(ordered, deleted))
    }

    @Test fun delayedDigitRequiresTheExactFrameKeyTailAndUnchangedPrefix() {
        val base = TextFieldValue("甲🙂", TextRange(3))
        val entered = TextFieldValue("甲🙂\n", TextRange(4))
        val digit = TextFieldValue("甲🙂0", TextRange(4))
        fun pending(key: Int = '0'.code) = StickyEnterFrame().also {
            it.observeDigit(base, key, 4, 10L)
            it.appliedEnter(base, entered)
        }
        assertNull(pending(-1).lateDigit(entered, digit, 100L))
        assertNull(pending('1'.code).lateDigit(entered, digit, 100L))
        assertNull(pending().lateDigit(entered.copy(), digit, 100L))
        assertNull(pending().lateDigit(entered, digit.copy(composition = TextRange(3, 4)), 100L))
        assertNull(pending().lateDigit(entered, digit.copy(selection = TextRange(3)), 100L))
        assertNull(pending().lateDigit(entered, digit.copy(selection = TextRange(4, 3)), 100L))
        assertNull(pending().lateDigit(entered, TextFieldValue("乙🙂0", TextRange(4)), 100L))
        assertNull(pending().apply { cancelKey() }.lateDigit(entered, digit, 100L))
        assertNull(pending().apply { observeDigit(entered, -1, 4, 90L) }.lateDigit(entered, digit, 100L))
        assertNull(pending().lateDigit(entered, digit, 511L))
        assertNull(pending().apply { checkEnter(5, 100L) }.lateDigit(entered, digit, 100L))
        assertNull(pending().apply { checkEnter(4, 9L) }.lateDigit(entered, digit, 100L))
        val ambiguous = StickyEnterFrame()
        repeat(3) { ambiguous.observeDigit(base, '0'.code, 4, 10L) }
        ambiguous.appliedEnter(base, entered)
        assertNull(ambiguous.lateDigit(entered, digit, 100L))
        assertTrue(ambiguous.acceptFieldEdit(entered, digit))
        val repeated = TextFieldValue("甲🙂\n\n", TextRange(5))
        val frame = pending()
        frame.appliedEnter(entered, repeated)
        assertEquals(TextFieldValue("甲🙂0\n\n", TextRange(6)), frame.lateDigit(repeated, digit, 100L))
    }

    @Test fun stickyEnterPreservesDistinctEditsCompositionSelectionAndInterveningChanges() {
        val digit = TextFieldValue("甲🙂0", TextRange(4))
        val entered = TextFieldValue(digit.text + "\n", TextRange(5))
        fun pending(before: TextFieldValue = digit) = StickyEnterFrame().also {
            assertTrue(it.acceptFieldEdit(TextFieldValue(""), before))
            it.appliedEnter(before, entered)
        }
        assertTrue(pending().acceptFieldEdit(entered, digit.copy(selection = TextRange(0))))
        assertTrue(pending().acceptFieldEdit(entered, digit.copy(composition = TextRange(0, 1))))
        assertTrue(pending().acceptFieldEdit(entered, TextFieldValue("甲🙂1", TextRange(4))))
        assertTrue(pending().acceptFieldEdit(entered.copy(selection = TextRange(0)), digit))
        val selected = digit.copy(selection = TextRange(3, 1))
        assertTrue(pending(selected).acceptFieldEdit(entered, selected))
        assertTrue(StickyEnterFrame().acceptFieldEdit(entered, digit))
    }

    @Test fun onlyAnOpaqueSettledNotebookCanCoverTheHomeBackdrop() {
        fun covered(settled: Boolean = true, background: Float = 1f, scale: Float = 1f,
            alpha: Float = 1f, lift: Float = 0f, radius: Int = 0) =
            notebookCoversHomeBackdrop(settled, background, scale, alpha, lift, radius.dp)
        assertTrue(covered())
        assertFalse(covered(settled = false))
        assertFalse(covered(background = 0.9f))
        assertFalse(covered(scale = 0.99f))
        assertFalse(covered(alpha = 0.99f))
        assertFalse(covered(lift = 1f))
        assertFalse(covered(radius = 1))
    }

    @Test fun wordPageVersionPreservesPriorAttachmentAndUnrelatedPageContent() {
        val original = NoteAttachment(id = "a", kind = NoteAttachmentKind.FILE, displayName = "报告.docx",
            fileName = "note_a.docx", mimeType = "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            sizeBytes = 100L, sha256 = "1".repeat(64), createdAtEpochMillis = 1L, updatedAtEpochMillis = 1L)
        val replacement = original.copy(id = "b", fileName = "note_b.docx", sha256 = "2".repeat(64),
            createdAtEpochMillis = 2L, updatedAtEpochMillis = 2L)
        val paragraph = NoteBlock(id = "text", type = NoteBlockType.TEXT, text = "保留第二段")
        val note = requireNotNull(NoteEntry(id = "owner", kind = NoteEntryKind.DOCUMENT,
            document = NoteDocument(blocks = listOf(paragraph))).withImportedImageAttachment(original, 1L))
        val pending = PendingNoteMediaImport(note.id, replacement, 2L, original)
        val updated = requireNotNull(note.applyPendingMediaImport(pending, 2L))
        assertEquals(listOf(original), updated.versions.first().attachments)
        assertEquals(listOf(replacement), updated.versions.last().attachments)
        assertEquals(listOf(replacement), updated.attachments)
        assertEquals(2, updated.versions.size)
        assertEquals(listOf(original), note.attachments)
        assertEquals(note.resolvedDocument().blocks.map { if (it.attachmentId == original.id)
            it.copy(attachmentId = replacement.id) else it }, updated.resolvedDocument().blocks)
        assertEquals(updated, updated.applyPendingMediaImport(pending, 3L))
        val stamped = replacement.copy(updatedAtEpochMillis = 19L)
        val durable = updated.copy(attachments = listOf(stamped))
        assertTrue(durable.hasPublishedWordReplacement(pending))
        assertEquals(durable, durable.applyPendingMediaImport(pending, 20L))
        assertFalse(note.hasPublishedWordReplacement(pending))
        assertFalse(durable.hasPublishedWordReplacement(pending.copy(noteId = "other")))
        assertFalse(updated.copy(attachments = listOf(original, stamped)).hasPublishedWordReplacement(pending))
        for (invalid in listOf(stamped.copy(id = "different"), stamped.copy(fileName = original.fileName),
            stamped.copy(sizeBytes = 101L), stamped.copy(sha256 = original.sha256),
            stamped.copy(kind = NoteAttachmentKind.IMAGE))) {
            assertFalse(updated.copy(attachments = listOf(invalid)).hasPublishedWordReplacement(pending))
        }
        assertNull(note.applyPendingMediaImport(pending.copy(noteId = "other"), 2L))
        assertNull(note.applyPendingMediaImport(pending.copy(replacesWordAttachment = original.copy(sha256 = "3".repeat(64))), 2L))
        assertNull(note.copy(kind = NoteEntryKind.STICKY).applyPendingMediaImport(pending, 2L))
        assertNull(note.copy(encryption = NoteEncryptionEnvelope()).applyPendingMediaImport(pending, 2L))
    }

    @Test fun markdownReadingCannotHideStructuredOrRichContent() {
        val text = NoteBlock(id = "text", type = NoteBlockType.TEXT, text = "\\[A=P(1+r)^n\\]")
        val document = NoteDocument(markdownEnabled = true, blocks = listOf(text))
        assertNotNull(documentMarkdownPreviewText(document, document.blocks))
        assertNull(documentMarkdownPreviewText(document.copy(markdownEnabled = false), document.blocks))
        assertNull(documentMarkdownPreviewText(document.copy(richTextEnabled = true), document.blocks))
        for (type in NoteBlockType.entries.filter { it != NoteBlockType.TEXT }) {
            assertNull(documentMarkdownPreviewText(document, listOf(text, NoteBlock(id = "structured", type = type))))
        }
        assertNull(documentMarkdownPreviewText(document, emptyList()))
        assertNull(documentMarkdownPreviewText(document, listOf(text.copy(text = "  \n  "))))
    }

    @Test fun splitFormulaReadingKeepsDraftIdsAndUsesCurrentComposition() {
        val blocks = listOf(
            NoteBlock(id = "open", type = NoteBlockType.TEXT, text = "\\["),
            NoteBlock(id = "formula", type = NoteBlockType.TEXT, text = "A=P(1+r)^n"),
            NoteBlock(id = "close", type = NoteBlockType.TEXT, text = "\\]")
        )
        val note = NoteEntry(id = "answer", updatedAtEpochMillis = 1234L,
            document = NoteDocument(markdownEnabled = true, blocks = blocks))
        val fields = mutableMapOf("formula" to TextFieldValue(
            "A=P \\times (1+r)^n", TextRange(4), TextRange(2, 4)))
        val previousFields = fields.toMap()
        assertEquals("\\[\nA=P \\times (1+r)^n\n\\]", documentMarkdownPreviewText(note.document!!, blocks, fields))
        assertEquals(previousFields, fields)
        assertEquals(listOf("open", "formula", "close"), blocks.map { it.id })
        assertEquals("A=P(1+r)^n", blocks[1].text)
        assertEquals(1234L, note.updatedAtEpochMillis)
    }

    @Test fun noteUnlockRejectsDeletedRekeyedOrReplacedTargets() {
        val requested = NoteEntry(id = "protected", protectionStateRevision = 4L,
            encryption = NoteEncryptionEnvelope(keyId = "key", ciphertextBase64 = "cipher"))
        assertTrue(noteUnlockTargetMatches(requested, requested))
        assertFalse(noteUnlockTargetMatches(requested, null))
        assertFalse(noteUnlockTargetMatches(requested, requested.copy(deletedAtEpochMillis = 5L)))
        assertFalse(noteUnlockTargetMatches(requested, requested.copy(encryption = null)))
        assertFalse(noteUnlockTargetMatches(requested, requested.copy(protectionStateRevision = 5L)))
        assertFalse(noteUnlockTargetMatches(requested, requested.copy(
            encryption = requested.encryption!!.copy(wrappedKeyBase64 = "rekeyed"))))
        assertFalse(noteUnlockTargetMatches(requested, requested.copy(
            encryption = requested.encryption!!.copy(ciphertextBase64 = "synced-content"))))
    }

    @Test fun financeRepositoryFailedStorageNeverPublishesTheCandidate() = runBlocking {
        val initial = FinanceProfile(cashReserve = 100L)
        val repository = FinanceRepositoryStorageFixture(initial)
        repository.failWrites = true
        val state = FinanceProfileCommitState(initial)
        val edited = initial.copy(cashReserve = 900L)
        val generation = state.submit(edited)
        val receipt = repository.updateFinanceProfile("guest", edited)
        state.observeUpstream(repository.data.financeProfile)
        assertFalse(receipt.first)
        assertNull(receipt.second)
        assertEquals(initial, repository.publishedAtPersist!!.financeProfile)
        assertEquals(initial, repository.data.financeProfile)
        assertTrue(state.complete(generation, receipt.first, receipt.second))
        assertEquals(initial, state.profile)
    }

    @Test fun financeRepositoryReceiptKeepsItsCommittedSnapshotAcrossLaterWrites() = runBlocking {
        val initial = FinanceProfile(cashReserve = 100L)
        val repository = FinanceRepositoryStorageFixture(initial)
        val saved = initial.copy(cashReserve = 200L)
        val receipt = repository.updateFinanceProfile("guest", saved)
        assertTrue(receipt.first)
        assertEquals(initial, repository.publishedAtPersist!!.financeProfile)
        assertEquals(saved, receipt.second)
        repository.observeAnotherWrite(initial.copy(cashReserve = 300L))
        assertEquals(saved, receipt.second)
        val wrongWorkspace = repository.updateFinanceProfile("account:other", saved)
        assertFalse(wrongWorkspace.first)
        assertEquals(300L, repository.data.financeProfile.cashReserve)
    }

    @Test fun financeRejectedSaveRestoresTheLastPersistedProfile() {
        val initial = com.ofairyo.gridtimer.data.FinanceProfile(cashReserve = 100L)
        val state = FinanceProfileCommitState(initial)
        val attempt = state.submit(initial.copy(cashReserve = 900L))
        assertEquals(900L, state.profile.cashReserve)
        assertTrue(state.complete(attempt, false))
        assertEquals(initial, state.profile)
    }

    @Test fun financeOldCompletionCannotEraseNewerDraftAndFailureUsesLatestSnapshot() {
        val initial = com.ofairyo.gridtimer.data.FinanceProfile(cashReserve = 100L)
        val state = FinanceProfileCommitState(initial)
        val first = state.submit(initial.copy(cashReserve = 200L))
        val second = state.submit(initial.copy(cashReserve = 300L))
        state.observeUpstream(initial.copy(cashReserve = 200L))
        assertFalse(state.complete(first, false))
        assertEquals(300L, state.profile.cashReserve)
        assertTrue(state.complete(second, false))
        assertEquals(200L, state.profile.cashReserve)
    }

    @Test fun financeSuccessfulNormalizedSaveReleasesFutureSyncUpdates() {
        val initial = com.ofairyo.gridtimer.data.FinanceProfile(cashReserve = 100L)
        val state = FinanceProfileCommitState(initial)
        val attempt = state.submit(initial.copy(cashReserve = 200L, acquisitionFocus = "  reserve  "))
        state.observeUpstream(initial.copy(cashReserve = 200L, acquisitionFocus = "reserve"))
        val committed = initial.copy(cashReserve = 200L, acquisitionFocus = "reserve")
        assertTrue(state.complete(attempt, true, committed))
        assertEquals(committed, state.profile)
        state.observeUpstream(initial.copy(cashReserve = 250L, acquisitionFocus = "reserve"))
        assertEquals(250L, state.profile.cashReserve)
    }

    @Test fun financeSuccessBeforeUpstreamKeepsTheSavedDraftForTheNextInput() {
        val initial = com.ofairyo.gridtimer.data.FinanceProfile(cashReserve = 100L)
        val saved = initial.copy(cashReserve = 200L)
        val state = FinanceProfileCommitState(initial)
        val first = state.submit(saved)
        assertFalse(state.complete(first, true, null))
        assertTrue(state.complete(first, true, saved))
        assertEquals(saved, state.profile)
        val next = state.profile.copy(liabilityBalance = 50L)
        val second = state.submit(next)
        state.observeUpstream(saved)
        assertEquals(200L, state.profile.cashReserve)
        assertEquals(50L, state.profile.liabilityBalance)
        assertTrue(state.complete(second, true, next))
        state.observeUpstream(next)
        assertEquals(next, state.profile)
    }

    @Test fun noteUnlockPublishesOnlyTheCurrentRequestAndMatchingWorkspace() {
        val gate = NoteUnlockRequestGate()
        val accepted = gate.begin("account:a", "note")
        assertTrue(gate.finish(accepted, "account:a", "note"))
        assertFalse(gate.finish(accepted, "account:a", "note"))
        val changedWorkspace = gate.begin("account:a", "note")
        assertFalse(gate.finish(changedWorkspace, "account:b", "note"))
        val mismatchedNote = gate.begin("account:a", "note")
        assertFalse(gate.finish(mismatchedNote, "account:a", "other"))
        val old = gate.begin("account:a", "note")
        val replacement = gate.begin("account:a", "note")
        assertFalse(gate.finish(old, "account:a", "note"))
        gate.discard(old)
        assertTrue(gate.finish(replacement, "account:a", "note"))
    }

    @Test fun noteUnlockCannotReopenAfterLockOrBackgroundCancellation() {
        val gate = NoteUnlockRequestGate()
        val locked = gate.begin("account:a", "note")
        val independent = gate.begin("account:a", "other")
        gate.invalidate("account:a", "note")
        assertFalse(gate.finish(locked, "account:a", "note"))
        assertTrue(gate.finish(independent, "account:a", "other"))
        val background = gate.begin("account:a", "note")
        gate.invalidateAll()
        assertFalse(gate.finish(background, "account:a", "note"))
        val retry = gate.begin("account:a", "note")
        assertTrue(gate.finish(retry, "account:a", "note"))
    }

    @Test fun noteBackgroundCancelsInflightUnlockEvenBeforeAnyNoteWasOpened() {
        val fixture = NoteBackgroundFixture()
        try {
            val request = fixture.unlockRequests.begin("account:a", "locked-note")
            fixture.event(androidx.lifecycle.Lifecycle.Event.ON_STOP)
            fixture.event(androidx.lifecycle.Lifecycle.Event.ON_START)
            assertFalse(fixture.unlockRequests.finish(request, "account:a", "locked-note"))
            assertEquals("ordinary-note", fixture.selectedId)
            assertTrue(fixture.locked.isEmpty())
        } finally { fixture.dispose() }
    }

    @Test fun publishedPhaseStillRingsOnceWhenItsTransitionListWasConsumed() {
        val dispatch = TimerBellDispatch()
        val before = TimerSlot(id = 1, runningSinceEpochMillis = 1_000L,
            activeRunId = com.ofairyo.gridtimer.data.deterministicTimerRunId(1, 1_000L) + "-nonce",
            microBreakPhase = MicroBreakPhase.BREAK)
        val boundary = before.resolveMicroBreak(16_050L)
        val published = AppDataMicroBreakResolution(AppData(slots = listOf(boundary.slot)), emptyList())
        assertEquals(boundary.transitions, currentBellTransitions(published, 16_050L, 3_000L))
        assertTrue(dispatch.claim(boundary.slot.bellToken("a", 16_050L)!!) { true })
        assertFalse(dispatch.claim(published.data.slots.single().bellToken("a", 16_100L)!!) { true })
        val rest = boundary.slot.copy(runningSinceEpochMillis = 20_000L, microBreakPhase = MicroBreakPhase.BREAK)
        assertEquals(MicroBreakTransitionType.BREAK_STARTED, currentBellTransitions(
            AppDataMicroBreakResolution(AppData(slots = listOf(rest)), emptyList()), 20_050L, 3_000L).single().type)
    }

    @Test fun recoveredReminderRejectsManualStartsPausesExpiredAndPartialRest() {
        val start = 20_000L
        val automatic = TimerSlot(id = 1, runningSinceEpochMillis = start, activeRunId = "older-run",
            microBreakPhase = MicroBreakPhase.BREAK)
        fun candidates(slot: TimerSlot, at: Long = 20_050L) = currentBellTransitions(
            AppDataMicroBreakResolution(AppData(slots = listOf(slot)), emptyList()), at, 3_000L)
        assertEquals(1, candidates(automatic).size)
        val manual = com.ofairyo.gridtimer.data.deterministicTimerRunId(1, start)
        listOf(manual, "$manual-nonce").forEach { assertTrue(candidates(automatic.copy(activeRunId = it)).isEmpty()) }
        assertTrue(candidates(automatic.copy(runningSinceEpochMillis = null)).isEmpty())
        assertTrue(candidates(automatic.copy(activeRunId = "")).isEmpty())
        assertTrue(candidates(automatic.copy(microBreakPhaseProgressMillis = 500L)).isEmpty())
        assertTrue(candidates(automatic, 19_999L).isEmpty())
        assertTrue(candidates(automatic, 23_001L).isEmpty())
        assertTrue(candidates(automatic, 35_000L).isEmpty())
    }

    @Test fun deadlineMonitorDeliversAtStartupAndAfterCollectorReplacementBeforeWaiting() = runBlocking {
        var at = 16_050L
        val previous = TimerSlot(id = 1, runningSinceEpochMillis = 1_000L, activeRunId = "older-run",
            microBreakPhase = MicroBreakPhase.BREAK)
        val published = previous.resolveMicroBreak(at).slot
        val snapshots = kotlinx.coroutines.flow.MutableStateFlow(AppData(slots = listOf(published)))
        val received = kotlinx.coroutines.channels.Channel<MicroBreakTransition>(kotlinx.coroutines.channels.Channel.UNLIMITED)
        val observer = launch {
            com.ofairyo.gridtimer.data.monitorTimerBellDeadlines(snapshots, { at }) { result, time ->
                currentBellTransitions(result, time, 3_000L).forEach { received.send(it) }
            }
        }
        try {
            val initial = withTimeoutOrNull(2_000L) { received.receive() }
            assertNotNull("A published phase must ring before its next deadline", initial)
            assertEquals(MicroBreakTransitionType.FOCUS_RESUMED, initial!!.type)
            at = 20_050L
            snapshots.value = AppData(slots = listOf(published.copy(
                runningSinceEpochMillis = 20_000L, microBreakPhase = MicroBreakPhase.BREAK)))
            val replaced = withTimeoutOrNull(2_000L) { received.receive() }
            assertNotNull("A collector replacement must retain the current reminder", replaced)
            assertEquals(MicroBreakTransitionType.BREAK_STARTED, replaced!!.type)
        } finally { observer.cancelAndJoin(); received.close() }
    }

    @Test fun startupPipelineWaitsForTheLastVerdictBeforeReadiness() {
        val entered = java.util.concurrent.CountDownLatch(1)
        val release = java.util.concurrent.CountDownLatch(1)
        val caller = java.util.concurrent.Executors.newSingleThreadExecutor()
        val result = caller.submit(java.util.concurrent.Callable {
            com.ofairyo.gridtimer.data.verifySnapshotPipeline(2, 2) { submit ->
                submit { true }
                submit { entered.countDown(); release.await(); true }
            }
        })
        try {
            assertTrue(entered.await(5, java.util.concurrent.TimeUnit.SECONDS))
            assertFalse(result.isDone)
            release.countDown()
            assertEquals(2L, result.get(5, java.util.concurrent.TimeUnit.SECONDS).toLong())
        } finally { release.countDown(); caller.shutdownNow() }
    }

    @Test fun startupPipelineRejectsFalseAndExceptionalVerdicts() {
        val badVerdicts = listOf<() -> Boolean>({ false }, { error("invalid snapshot") })
        badVerdicts.forEach { bad ->
            assertTrue(runCatching {
                com.ofairyo.gridtimer.data.verifySnapshotPipeline(2, 3) { submit ->
                    submit { true }
                    submit(bad)
                    submit { true }
                }
            }.isFailure)
        }
    }

    @Test fun startupReadFailureJoinsItsWorkerBeforeRecoveryCanBegin() {
        val entered = java.util.concurrent.CountDownLatch(1)
        val release = java.util.concurrent.CountDownLatch(1)
        val caller = java.util.concurrent.Executors.newSingleThreadExecutor()
        val result = caller.submit(java.util.concurrent.Callable {
            runCatching {
                com.ofairyo.gridtimer.data.verifySnapshotPipeline(1, 1) { submit ->
                    submit { entered.countDown(); release.await(); true }
                    check(entered.await(5, java.util.concurrent.TimeUnit.SECONDS))
                    error("cursor read failed")
                }
            }.isFailure
        })
        try {
            assertTrue(entered.await(5, java.util.concurrent.TimeUnit.SECONDS))
            assertFalse(result.isDone)
            release.countDown()
            assertTrue(result.get(5, java.util.concurrent.TimeUnit.SECONDS))
        } finally { release.countDown(); caller.shutdownNow() }
    }

    @Test fun incompleteOrDuplicatedSnapshotPageCannotOpenTheReadyGate() {
        for ((expected, actual) in listOf(2L to 1, 1L to 2)) {
            assertTrue(runCatching {
                com.ofairyo.gridtimer.data.verifySnapshotPipeline(2, expected) { submit ->
                    repeat(actual) { submit { true } }
                }
            }.isFailure)
        }
        assertEquals(0L, com.ofairyo.gridtimer.data.verifySnapshotPipeline(1, 0) {})
    }

    @Test fun startupBufferCannotBeReusedBeforeItsVerifierFinishes() {
        val buffers = com.ofairyo.gridtimer.data.SnapshotBufferPool(2)
        val entered = java.util.concurrent.CountDownLatch(1)
        val release = java.util.concurrent.CountDownLatch(1)
        val caller = java.util.concurrent.Executors.newSingleThreadExecutor()
        val result = caller.submit(java.util.concurrent.Callable {
            com.ofairyo.gridtimer.data.verifySnapshotPipeline(2, 3) { submit ->
                buffers.submit(1, { it[0] = 11; 1 }, submit) { bytes, size ->
                    entered.countDown()
                    release.await()
                    size == 1 && bytes[0] == 11.toByte()
                }
                check(entered.await(5, java.util.concurrent.TimeUnit.SECONDS))
                buffers.submit(1, { it[0] = 22; 1 }, submit) { bytes, size ->
                    size == 1 && bytes[0] == 22.toByte()
                }
                buffers.submit(1, { it[0] = 33; 1 }, submit) { bytes, size ->
                    release.countDown()
                    size == 1 && bytes[0] == 33.toByte()
                }
            }
        })
        try {
            assertEquals(3L, result.get(5, java.util.concurrent.TimeUnit.SECONDS).toLong())
        } finally { release.countDown(); caller.shutdownNow() }
    }

    @Test fun incompleteBufferReadRejectsReadinessAndReturnsItsLease() {
        val buffers = com.ofairyo.gridtimer.data.SnapshotBufferPool(1)
        var verified = false
        assertTrue(runCatching {
            com.ofairyo.gridtimer.data.verifySnapshotPipeline(1, 1) { submit ->
                buffers.submit(2, { 1 }, submit) { _, _ -> verified = true; true }
            }
        }.isFailure)
        assertFalse(verified)
        assertEquals(1L, com.ofairyo.gridtimer.data.verifySnapshotPipeline(1, 1) { submit ->
            buffers.submit(1, { it[0] = 44; 1 }, submit) { bytes, size ->
                size == 1 && bytes[0] == 44.toByte()
            }
        })
    }

    @Test fun nativeStartupReceiptRequiresAcceptedCurrentAndUnchangedWorkspaceTransaction() {
        val window = com.ofairyo.gridtimer.data.SnapshotVerificationWindow()
        assertFalse(window.canSkipVerifiedHistory("a", 1, true))
        window.recordNativeHistory("a", 1)
        assertTrue(window.canSkipVerifiedHistory("a", 1, true))
        assertFalse(window.canSkipVerifiedHistory("a", 1, false))
        assertFalse(window.canSkipVerifiedHistory("b", 1, true))
        assertFalse(window.canSkipVerifiedHistory("a", 2, true))
        window.record("a", true, 2)
        assertFalse(window.canSkipVerifiedHistory("a", 2, true))
        assertFalse(window.canSkipVerifiedHistory("a", 1, true))
    }

    @Test fun clockAndAlarmDeliverOnlyOnceAcrossAResume() {
        val delivery = TimerBellDispatch()
        val token = TimerBellToken("a", 1, "run", MicroBreakPhase.BREAK, 0, 1_000L, 16_000L)
        assertTrue(delivery.claim(token) { true })
        assertFalse(delivery.claim(token) { true })
        assertTrue(delivery.claim(token.copy(slotId = 2)) { true })
        assertTrue(delivery.claim(token.copy(runId = "resumed", segmentStart = 5_000L)) { true })
        assertFalse(delivery.claim(token.copy(workspace = "b")) { false })
    }

    @Test fun pauseSilencesAnUncommittedRequestWithoutWaitingForWriter() = runBlocking {
        val writer = Mutex(locked = true)
        val delivery = TimerBellDispatch()
        val token = TimerBellToken("a", 1, "run", MicroBreakPhase.BREAK, 0, 1_000L, 16_000L)
        val gate = TimerBellGate()
        var stopped = 0
        val ticket = gate.open(1) { delivery.permits(token) }!!
        gate.use(ticket) { ticket.cleanup += { stopped++ } }
        delivery.beginPause("a", listOf(1))
        val pendingWrite = launch(start = CoroutineStart.UNDISPATCHED) { writer.lock(); writer.unlock() }
        gate.reconcile()
        assertEquals(1, stopped)
        assertFalse(pendingWrite.isCompleted)
        assertFalse(delivery.claim(token) { true })
        assertTrue(delivery.claim(token.copy(slotId = 2)) { true })
        writer.unlock()
        pendingWrite.join()
        delivery.endPause("a", listOf(1))
        assertTrue(delivery.claim(token.copy(runId = "resumed")) { true })
    }

    @Test fun clockProjectsRestEndWhileStoredPhaseStillSaysBreak() {
        val stored = TimerSlot(id = 1, runningSinceEpochMillis = 1_000L, activeRunId = "run",
            microBreakPhase = MicroBreakPhase.BREAK)
        val resolved = stored.resolveMicroBreak(16_050L)
        assertEquals(MicroBreakPhase.BREAK, stored.microBreakPhase)
        assertEquals(MicroBreakPhase.FOCUS, resolved.slot.microBreakPhase)
        assertEquals(MicroBreakTransitionType.FOCUS_RESUMED, resolved.transitions.single().type)
        val next = resolved.slot.bellToken("a", 16_050L)!!
        assertTrue(next.isCurrent("a", stored.resolveMicroBreak(16_100L).slot, 16_100L))
        assertFalse(next.isCurrent("a", stored.copy(runningSinceEpochMillis = null).resolveMicroBreak(16_100L).slot, 16_100L))
        val delivery = TimerBellDispatch()
        assertTrue(delivery.claim(next) { true })
        assertFalse(delivery.claim(resolved.slot.bellToken("a", 16_100L)!!) { true })
    }

    @Test fun pausedBellCannotStartAfterLoadingOrPostAnOldNotification() {
        val gate = TimerBellGate()
        var running = true
        var played = 0
        var posted = 0
        val ticket = gate.open(1) { running }!!
        running = false
        assertFalse(gate.use(ticket) { played++; posted++ })
        assertEquals(0, played)
        assertEquals(0, posted)
        assertNull(gate.open(1) { running })
    }

    @Test fun pauseStopsPlayingBellAndNotificationOnlyForThatSlot() {
        val gate = TimerBellGate()
        var running = true
        var stopped = 0
        var canceled = 0
        val first = gate.open(1) { running }!!
        val other = gate.open(2) { true }!!
        gate.use(first) { first.cleanup += { stopped++ }; first.cleanup += { canceled++ } }
        running = false
        gate.reconcile()
        gate.reconcile()
        assertEquals(1, stopped)
        assertEquals(1, canceled)
        assertFalse(gate.use(first) { fail("Paused bell restarted") })
        assertTrue(gate.use(other) {})
    }

    @Test fun supersededBellCannotCancelOrPostOverAResumedRun() {
        val gate = TimerBellGate()
        var stopped = 0
        val old = gate.open(1) { true }!!
        gate.use(old) { old.cleanup += { stopped++ } }
        val resumed = gate.open(1) { true }!!
        gate.cancelIfOwned(old)
        assertEquals(1, stopped)
        assertFalse(gate.use(old) { fail("Old run posted") })
        assertTrue(gate.use(resumed) {})
    }

    @Test fun bellTokenRejectsPauseRunPhaseCycleWorkspaceAndDeadlineChanges() {
        val slot = TimerSlot(id = 1, runningSinceEpochMillis = 1_000L, activeRunId = "run-a",
            microBreakPhase = MicroBreakPhase.BREAK, microBreakCycleIndex = 4)
        val token = TimerBellToken("account-a", 1, "run-a", MicroBreakPhase.BREAK, 4, 1_000L, 16_000L)
        assertTrue(token.isCurrent("account-a", slot.copy(title = "Changed wording"), 2_000L))
        assertTrue(token.isCurrent("account-a", slot, 15_999L))
        assertFalse(token.isCurrent("account-a", slot.copy(runningSinceEpochMillis = null), 2_000L))
        assertFalse(token.isCurrent("account-a", slot.copy(activeRunId = "run-b"), 2_000L))
        assertFalse(token.isCurrent("account-a", slot.copy(microBreakPhase = MicroBreakPhase.FOCUS), 2_000L))
        assertFalse(token.isCurrent("account-a", slot.copy(microBreakCycleIndex = 5), 2_000L))
        assertFalse(token.isCurrent("account-b", slot, 2_000L))
        assertFalse(token.isCurrent("account-a", slot, 16_000L))
        assertFalse(token.isCurrent("account-a", slot, 999L))
        assertFalse(token.isCurrent("account-a", null, 2_000L))
    }

    @Test fun delayedRestTransitionIsRejectedAndParallelSlotsAreRetained() {
        val slots = listOf(1, 2).map { TimerSlot(id = it, runningSinceEpochMillis = 20_000L,
            activeRunId = "run-$it", microBreakPhase = MicroBreakPhase.BREAK) }
        val transitions = slots.map { MicroBreakTransition(MicroBreakTransitionType.BREAK_STARTED, it.id, "Task", 20_000L) }
        val resolved = AppDataMicroBreakResolution(AppData(slots = slots), transitions)
        assertEquals(listOf(1, 2), currentBellTransitions(resolved, 21_000L, 120_000L).map { it.slotId })
        assertTrue(currentBellTransitions(resolved, 24_000L, 120_000L).isEmpty())
        assertTrue(currentBellTransitions(resolved, 35_000L, 120_000L).isEmpty())
        val paused = resolved.copy(data = AppData(slots = slots.map { it.copy(runningSinceEpochMillis = null) }))
        assertTrue(currentBellTransitions(paused, 21_000L, 120_000L).isEmpty())
        val wrongPhase = resolved.copy(transitions = transitions.map { it.copy(type = MicroBreakTransitionType.FOCUS_RESUMED) })
        assertTrue(currentBellTransitions(wrongPhase, 21_000L, 120_000L).isEmpty())
    }

    @Test fun lateCatchUpSelectsOnlyCurrentPhasePerSlot() {
        val slot = TimerSlot(id = 1, runningSinceEpochMillis = 20_000L, activeRunId = "run",
            microBreakPhase = MicroBreakPhase.BREAK)
        val old = MicroBreakTransition(MicroBreakTransitionType.FOCUS_RESUMED, 1, "Task", 5_000L)
        val latest = MicroBreakTransition(MicroBreakTransitionType.BREAK_STARTED, 1, "Task", 20_000L)
        val result = currentBellTransitions(AppDataMicroBreakResolution(AppData(slots = listOf(slot)), listOf(latest, old)), 20_100L, 120_000L)
        assertEquals(listOf(latest), result)
    }

    @Test fun committedTransitionCompletesDespiteCollectorReplacement() = runBlocking {
        val published = CompletableDeferred<Unit>()
        val release = CompletableDeferred<Unit>()
        var delivered = 0
        val worker = launch {
            finishTimerTransition {
                published.complete(Unit)
                release.await()
                delivered++
            }
        }
        published.await()
        worker.cancel()
        release.complete(Unit)
        worker.join()
        assertEquals(1, delivered)
    }

    @Test fun structuredKnowledgeSurvivesAndroidSerializationAndKeepsEditorGuard() {
        val page = Json.parseToJsonElement("""{"version":1,"tags":["项目"],"properties":{"cost":{"kind":"number","value":0.1}}}""") as kotlinx.serialization.json.JsonObject
        val block = Json.parseToJsonElement("""{"version":1,"kind":"table","table":[["名称","值"],["甲","0"]]}""") as kotlinx.serialization.json.JsonObject
        val document = com.ofairyo.gridtimer.data.NoteDocument(knowledge = page, blocks = listOf(NoteBlock(id = "table", knowledge = block)))
        val note = NoteEntry(id = "advanced", document = document, revisions = listOf(com.ofairyo.gridtimer.data.NoteRevisionSnapshot(id = "version", label = "修改前", document = document)))
        val restored = Json.decodeFromString<NoteEntry>(Json.encodeToString(note))
        assertEquals(document, restored.document)
        assertEquals(note.revisions, restored.revisions)
        assertTrue(restored.hasStructuredKnowledge())
        assertTrue(restored.copy(document = document.copy(knowledge = null)).hasStructuredKnowledge())
        assertFalse(NoteEntry(id = "plain").hasStructuredKnowledge())
    }

    @Test fun structuredAttachmentKindsSurviveAndroidSerialization() {
        for (kind in listOf("FILE", "AUDIO", "VIDEO")) {
            val source = """{"id":"file","kind":"$kind","mimeType":"application/octet-stream","sizeBytes":12}"""
            val attachment = Json.decodeFromString<com.ofairyo.gridtimer.data.NoteAttachment>(source)
            assertEquals(kind, attachment.kind.name)
            assertEquals(attachment, Json.decodeFromString<com.ofairyo.gridtimer.data.NoteAttachment>(Json.encodeToString(attachment)))
        }
    }

    @Test fun startupVerificationDoesNotTrustAnUnreadDatabase() {
        val window = com.ofairyo.gridtimer.data.SnapshotVerificationWindow()
        assertFalse(window.covers("guest", false, 1L))
        assertFalse(window.covers("guest", true, 1L))
    }

    @Test fun startupVerificationCannotCrossAccountsOrExpandToAllAccounts() {
        val window = com.ofairyo.gridtimer.data.SnapshotVerificationWindow()
        window.record("guest", true, 1L)
        assertTrue(window.covers("guest", true, 1L))
        assertFalse(window.covers("account:other", false, 1L))
        assertFalse(window.covers(null, true, 1L))
    }

    @Test fun startupCurrentVerificationCannotAuthorizeUnreadHistory() {
        val window = com.ofairyo.gridtimer.data.SnapshotVerificationWindow()
        window.record("guest", false, 1L)
        assertTrue(window.covers("guest", false, 1L))
        assertFalse(window.covers("guest", true, 1L))
        window.record("guest", true, 1L)
        assertTrue(window.covers("guest", true, 1L))
    }

    @Test fun startupVerificationRechecksAfterAnyDatabaseMutation() {
        val window = com.ofairyo.gridtimer.data.SnapshotVerificationWindow()
        window.record(null, true, 1L)
        assertTrue(window.covers("guest", true, 1L))
        assertFalse(window.covers("guest", true, 2L))
        window.record("guest", false, 2L)
        assertTrue(window.covers("guest", false, 2L))
        assertFalse(window.covers("guest", true, 2L))
        assertFalse(window.covers("account:other", false, 2L))
    }

    @Test fun startupVerificationNewTransactionHasNoPriorReceipt() {
        val first = com.ofairyo.gridtimer.data.SnapshotVerificationWindow()
        first.record("guest", true, 1L)
        val reopened = com.ofairyo.gridtimer.data.SnapshotVerificationWindow()
        assertFalse(reopened.covers("guest", true, 1L))
    }

    @Test fun startupUnsealedHistoryCannotPrimeTheFirstSave() {
        val window = com.ofairyo.gridtimer.data.SnapshotVerificationWindow()
        window.observeEnvelope(true)
        assertTrue(window.allSnapshotsSealed)
        window.observeEnvelope(false)
        assertFalse(window.allSnapshotsSealed)
        window.observeEnvelope(true)
        assertFalse(window.allSnapshotsSealed)
    }

    private class NoteBackgroundFixture(sessionId: String? = null) {
        val scope = kotlinx.coroutines.CoroutineScope(
            kotlinx.coroutines.SupervisorJob() + kotlinx.coroutines.Dispatchers.Unconfined)
        val owner = object : androidx.lifecycle.LifecycleOwner {
            override val lifecycle: androidx.lifecycle.Lifecycle
                get() = error("The observer only consumes delivered events")
        }
        var unlockedId = sessionId
        var selectedId: String? = sessionId ?: "ordinary-note"
        val locked = mutableListOf<String>()
        val unlockRequests = NoteUnlockRequestGate()
        var timeout: kotlinx.coroutines.CancellableContinuation<Unit>? = null
        val observer = NoteBackgroundLockObserver(scope, { unlockedId }, { noteId ->
            locked += noteId
            unlockedId = null
            if (selectedId == noteId) selectedId = null
        }, {
            kotlinx.coroutines.suspendCancellableCoroutine<Unit> { timeout = it }
        }, onBackground = { unlockRequests.invalidateAll() })
        fun event(event: androidx.lifecycle.Lifecycle.Event) = observer.onStateChanged(owner, event)
        fun expire(pending: kotlinx.coroutines.CancellableContinuation<Unit>? = timeout) {
            if (pending?.isActive == true) pending.resumeWith(Result.success(Unit))
        }
        fun dispose() {
            observer.dispose()
            scope.coroutineContext[kotlinx.coroutines.Job]?.cancel()
        }
    }

    @Test fun noteBackgroundKeepsOrdinaryPageAcrossHomeAndAppSwitches() {
        val fixture = NoteBackgroundFixture()
        try {
            repeat(3) {
                fixture.event(androidx.lifecycle.Lifecycle.Event.ON_PAUSE)
                fixture.event(androidx.lifecycle.Lifecycle.Event.ON_STOP)
                fixture.expire()
                assertEquals("ordinary-note", fixture.selectedId)
                assertTrue(fixture.locked.isEmpty())
                fixture.event(androidx.lifecycle.Lifecycle.Event.ON_START)
                fixture.event(androidx.lifecycle.Lifecycle.Event.ON_RESUME)
                assertEquals("ordinary-note", fixture.selectedId)
            }
        } finally { fixture.dispose() }
    }

    @Test fun noteBackgroundStillLocksEncryptedPageAfterTimeout() {
        val fixture = NoteBackgroundFixture("protected-note")
        try {
            fixture.event(androidx.lifecycle.Lifecycle.Event.ON_STOP)
            assertEquals("protected-note", fixture.selectedId)
            fixture.expire()
            fixture.expire()
            assertEquals(listOf("protected-note"), fixture.locked)
            assertNull(fixture.unlockedId)
            assertNull(fixture.selectedId)
        } finally { fixture.dispose() }
    }

    @Test fun noteBackgroundReturnBeforeTimeoutCannotCloseForegroundPage() {
        val fixture = NoteBackgroundFixture("protected-note")
        try {
            fixture.event(androidx.lifecycle.Lifecycle.Event.ON_STOP)
            val stale = fixture.timeout
            fixture.event(androidx.lifecycle.Lifecycle.Event.ON_START)
            fixture.expire(stale)
            assertEquals("protected-note", fixture.selectedId)
            assertTrue(fixture.locked.isEmpty())
            assertFalse(stale!!.isActive)
            fixture.event(androidx.lifecycle.Lifecycle.Event.ON_STOP)
            fixture.expire()
            assertEquals(listOf("protected-note"), fixture.locked)
        } finally { fixture.dispose() }
    }

    @Test fun noteBackgroundOldSessionCannotLockAnotherDocument() {
        val fixture = NoteBackgroundFixture("old-session")
        try {
            fixture.event(androidx.lifecycle.Lifecycle.Event.ON_STOP)
            fixture.unlockedId = "new-session"
            fixture.selectedId = "new-session"
            fixture.expire()
            assertEquals("new-session", fixture.selectedId)
            assertEquals("new-session", fixture.unlockedId)
            assertTrue(fixture.locked.isEmpty())
        } finally { fixture.dispose() }
    }

    @Test fun noteBackgroundDisposalCancelsPendingNavigationChange() {
        for (destroyed in listOf(false, true)) {
            val fixture = NoteBackgroundFixture("protected-note")
            try {
                fixture.event(androidx.lifecycle.Lifecycle.Event.ON_STOP)
                val stale = fixture.timeout
                if (destroyed) fixture.event(androidx.lifecycle.Lifecycle.Event.ON_DESTROY)
                else fixture.observer.dispose()
                fixture.expire(stale)
                assertFalse(stale!!.isActive)
                assertEquals("protected-note", fixture.selectedId)
                assertTrue(fixture.locked.isEmpty())
            } finally { fixture.dispose() }
        }
    }

    @Test fun noteBackgroundRepeatedStopsReplaceTheOldTimer() {
        val fixture = NoteBackgroundFixture("protected-note")
        try {
            fixture.event(androidx.lifecycle.Lifecycle.Event.ON_STOP)
            val first = fixture.timeout
            fixture.event(androidx.lifecycle.Lifecycle.Event.ON_STOP)
            fixture.expire(first)
            assertEquals("protected-note", fixture.selectedId)
            fixture.expire()
            assertEquals(listOf("protected-note"), fixture.locked)
        } finally { fixture.dispose() }
    }

    @Test fun alarmCompletionReleasesOnceAndDoesNotRetryFinishedWork() {
        val releases = java.util.concurrent.atomic.AtomicInteger()
        val retries = java.util.concurrent.atomic.AtomicInteger()
        val completion = AlarmDeliveryCompletion { releases.incrementAndGet() }
        completion.complete()
        completion.complete { retries.incrementAndGet() }
        assertEquals(1, releases.get())
        assertEquals(0, retries.get())
    }

    @Test fun alarmDeadlineReleasesEvenIfRetryFailsAndWorkFinishesLater() {
        var releases = 0
        val completion = AlarmDeliveryCompletion { releases++ }
        try {
            completion.complete { error("Retry scheduling failed") }
            fail("Expected retry failure")
        } catch (_: IllegalStateException) { }
        completion.complete()
        assertEquals(1, releases)
    }

    @Test fun alarmDeadlineAndWorkerCannotFinishTheSameReceiptTwice() {
        val releases = java.util.concurrent.atomic.AtomicInteger()
        val completion = AlarmDeliveryCompletion { releases.incrementAndGet() }
        val start = java.util.concurrent.CountDownLatch(1)
        val workers = List(16) { Thread { start.await(); completion.complete() } }
        workers.forEach(Thread::start)
        start.countDown()
        workers.forEach(Thread::join)
        assertEquals(1, releases.get())
    }

    private fun timerFixture(running: Boolean = false): AppData = AppData.default().let { data ->
        data.copy(
            slots = data.slots.map { if (it.id == 2 && running) it.copy(
                runningSinceEpochMillis = 100, activeRunId = "run-current") else it },
            sessions = List(10_000) { index -> TimerSession(id = "history-$index", slotId = 1,
                slotTitle = "保留标题", startedAtEpochMillis = index.toLong(),
                endedAtEpochMillis = index + 10L, durationMillis = 10, updatedAtEpochMillis = index + 10L) },
            notes = listOf(NoteEntry(id = "other-note", content = "保留正文")),
            tombstones = listOf(DataTombstone(entityType = TOMBSTONE_ENTITY_SESSION,
                entityId = "deleted-history", deletedAtEpochMillis = 50))
        )
    }

    @Test fun timerNotificationRequiresTheAccountThatCreatedItsAction() {
        fun accepted(expected: String?, current: String) =
            com.ofairyo.gridtimer.notifications.currentTimerNotificationWorkspace(expected, current)
        assertEquals("account-a", accepted("account-a", "account-a"))
        assertNull(accepted("account-a", "account-b"))
        assertNull(accepted(null, "account-b"))
        assertNull(accepted("", "account-b"))
        assertNull(accepted(" ", " "))
    }

    @Test fun timerStartDoesNotEncodeHistoryOrRebuildItsIndex() {
        val original = timerFixture()
        val scope = original.timerActionProjection()
        assertTrue(scope.sessions.isEmpty())
        assertTrue(scope.tombstones.isEmpty())
        assertTrue(Json.encodeToString(scope).length < 20_000)
        val started = scope.copy(slots = scope.slots.map { if (it.id == 2) it.copy(
            runningSinceEpochMillis = 100, activeRunId = "run-current") else it })
        val merged = original.mergeTimerAction(scope, started)
        assertNotNull(merged.slots.first { it.id == 2 }.runningSinceEpochMillis)
        assertSame(original.sessions, merged.sessions)
        assertSame(original.notes, merged.notes)
        assertSame(original.tombstones, merged.tombstones)
        assertEquals(original, merged.copy(slots = original.slots))
    }

    @Test fun timerProjectionKeepsActiveRunHistoryAndDeletionFloors() {
        val active = TimerSession(id = "run-current-focus-0", slotId = 2)
        val aggregate = active.copy(id = "run-current-focus-aggregate-100-200")
        val deleted = DataTombstone(entityType = TOMBSTONE_ENTITY_SESSION,
            entityId = active.id, deletedAtEpochMillis = Long.MAX_VALUE)
        val original = timerFixture(true).let { it.copy(sessions = listOf(active, aggregate) + it.sessions,
            tombstones = listOf(deleted) + it.tombstones) }
        val scope = original.timerActionProjection()
        assertEquals(listOf(active, aggregate), scope.sessions)
        assertEquals(listOf(deleted), scope.tombstones)
        assertSame(original.slots, scope.slots)
    }

    @Test fun timerPauseMergesOneSessionWithoutDroppingOtherHistory() {
        val original = timerFixture(true)
        val scope = original.timerActionProjection()
        val session = TimerSession(id = "run-current-focus-0", slotId = 2,
            durationMillis = 20, startedAtEpochMillis = 100, endedAtEpochMillis = 120,
            updatedAtEpochMillis = 20_000)
        val result = scope.copy(sessions = listOf(session), slots = scope.slots.map {
            if (it.id == 2) it.copy(runningSinceEpochMillis = null, activeRunId = "", accumulatedMillis = 20) else it })
        val merged = original.mergeTimerAction(scope, result)
        assertEquals(10_001, merged.sessions.size)
        assertEquals(session, merged.sessions.first())
        assertEquals(original.sessions.toSet(), merged.sessions.drop(1).toSet())
        assertTrue(merged.sessions.drop(1).all { saved -> original.sessions.any { it === saved } })
        assertNull(merged.slots.first { it.id == 2 }.runningSinceEpochMillis)
        assertEquals(original, merged.copy(slots = original.slots, sessions = original.sessions))
    }

    @Test fun timerReplayReplacesSameSessionAndHonorsRemovedScopedRecord() {
        val existing = TimerSession(id = "run-current-focus-0", slotId = 2, updatedAtEpochMillis = 300)
        val original = timerFixture(true).let { it.copy(sessions = listOf(existing) + it.sessions) }
        val scope = original.timerActionProjection()
        val updated = existing.copy(durationMillis = 50, updatedAtEpochMillis = 400)
        val replaced = original.mergeTimerAction(scope, scope.copy(sessions = listOf(updated)))
        assertEquals(original.sessions.size, replaced.sessions.size)
        assertEquals(updated, replaced.sessions.single { it.id == existing.id })
        val removed = original.mergeTimerAction(scope, scope.copy(sessions = emptyList()))
        assertFalse(removed.sessions.any { it.id == existing.id })
        assertEquals(original.sessions.drop(1).toSet(), removed.sessions.toSet())
    }

    @Test fun timerMergeRejectsUnrelatedSessionAndStaleState() {
        val original = timerFixture(true)
        val scope = original.timerActionProjection()
        assertThrows(IllegalStateException::class.java) {
            original.mergeTimerAction(scope, scope.copy(sessions = listOf(TimerSession(id = "other-run-focus-0"))))
        }
        val switched = original.copy(slots = original.slots.map { it.copy(title = "另一个工作区") })
        assertThrows(IllegalStateException::class.java) { switched.mergeTimerAction(scope, scope) }
        assertSame(original, original.mergeTimerAction(scope, scope))
    }

    @Test fun timerCopyChangesDoNotAffectDomainSafety() {
        for (title in listOf("开始", "继续计时", "")) {
            val original = timerFixture().let { data -> data.copy(slots = data.slots.map { it.copy(title = title) }) }
            val scope = original.timerActionProjection()
            assertTrue(scope.sessions.isEmpty())
            assertSame(original, original.mergeTimerAction(scope, scope))
        }
    }

    private fun privacyRepository(): TimerRepository {
        // Allocate without starting Android services or touching a database.
        // Tests invoke the actual compiled methods with synthetic snapshots.
        val unsafeClass = Class.forName("sun.misc.Unsafe")
        val unsafeField = unsafeClass.getDeclaredField("theUnsafe")
        unsafeField.isAccessible = true
        val unsafe = unsafeField.get(null)
        val repo = unsafeClass.getMethod("allocateInstance", Class::class.java)
            .invoke(unsafe, TimerRepository::class.java) as TimerRepository
        TimerRepository::class.java.getDeclaredField("startupDecodeScope").apply {
            isAccessible = true
            set(repo, com.ofairyo.gridtimer.data.StartupSnapshotDecodeScope<AppData>())
        }
        for (name in listOf("json", "strictPersistedJson")) {
            val field = TimerRepository::class.java.getDeclaredField(name)
            field.isAccessible = true
            field.set(repo, Json {
                ignoreUnknownKeys = name == "json"
                encodeDefaults = name != "json"
                coerceInputValues = name == "json"
            })
        }
        return repo
    }

    private fun privacyRewrite(raw: String, note: NoteEntry = protectedFixture()): SnapshotPrivacyRewrite? {
        val method = TimerRepository::class.java.getDeclaredMethod(
            "rewriteSnapshotForEncryptedNote", String::class.java, NoteEntry::class.java)
        method.isAccessible = true
        return try {
            method.invoke(privacyRepository(), raw, note) as SnapshotPrivacyRewrite?
        } catch (failure: java.lang.reflect.InvocationTargetException) {
            throw failure.cause!!
        }
    }

    private fun protectedFixture() = NoteEntry(id = "privacy-fixture", protectionStateRevision = 1,
        encryption = NoteEncryptionEnvelope(keyId = "fixture-key", protectionRevision = 1))

    @Test fun delayedPrivacyCleanupPreservesLaterPlaintextGenerations() {
        for (revision in listOf(2L, 4L, Long.MAX_VALUE)) {
            val note = NoteEntry(id = "privacy-fixture", title = "新标题", content = "取消加密后保存的新内容",
                protectionStateRevision = revision, updatedAtEpochMillis = 1)
            val raw = Json.encodeToString(AppData(notes = listOf(note)))
            val rewrite = privacyRewrite(raw, protectedFixture().copy(updatedAtEpochMillis = Long.MAX_VALUE))!!
            assertFalse(rewrite.changed)
            assertEquals(raw, rewrite.appDataJson)
        }
    }

    @Test fun olderPlaintextIsRedactedWithoutChangingAnotherNote() {
        val other = NoteEntry(id = "unrelated-note", title = "保留", content = "另一条笔记")
        val plain = NoteEntry(id = "privacy-fixture", title = "旧标题", content = "旧明文")
        val original = AppData(notes = listOf(plain, other))
        val result = privacyRewrite(Json.encodeToString(original))!!
        val data = Json.decodeFromString<AppData>(result.appDataJson)
        assertTrue(result.changed)
        assertEquals(other, data.notes.first { it.id == other.id })
        assertEquals(original, data.copy(notes = original.notes))
        val sealed = data.notes.first { it.id == plain.id }
        assertTrue(sealed.title.isEmpty() && sealed.content.isEmpty())
        assertNotNull(sealed.encryption)
        assertEquals(1L, sealed.protectionStateRevision)
    }

    @Test fun alreadyEncryptedAndMissingNotesRemainByteExact() {
        for (data in listOf(AppData(notes = listOf(protectedFixture())), AppData())) {
            val raw = Json.encodeToString(data)
            assertEquals(raw, privacyRewrite(raw)!!.appDataJson)
            assertFalse(privacyRewrite(raw)!!.changed)
        }
    }

    @Test fun laterDeletedPlaintextCannotBeResurrectedByOldCleanup() {
        val note = NoteEntry(id = "privacy-fixture", content = "已删除的新一代内容",
            protectionStateRevision = 2, deletedAtEpochMillis = 123)
        val raw = Json.encodeToString(AppData(notes = listOf(note)))
        assertEquals(raw, privacyRewrite(raw)!!.appDataJson)
    }

    @Test fun ambiguousOrInvalidProtectionGenerationsRefuseDestructiveCleanup() {
        for (revision in listOf(1L, -1L)) {
            val raw = Json.encodeToString(AppData(notes = listOf(NoteEntry(id = "privacy-fixture",
                content = "不能丢失", protectionStateRevision = revision))))
            val error = runCatching { privacyRewrite(raw) }.exceptionOrNull()
            assertTrue(error is IllegalStateException)
        }
    }

    @Test fun futureSnapshotIsRefusedBeforeUnknownFieldsCanBeDropped() {
        for (notes in listOf("[]", """[{"id":"privacy-fixture","content":"未来内容"}]""")) {
            val raw = """{"schemaVersion":16,"futureRequired":"必须保留","notes":$notes}"""
            assertTrue(runCatching { privacyRewrite(raw) }.exceptionOrNull() is IllegalStateException)
        }
    }

    @Test fun declaredFutureDatabaseSchemaAlsoRefusesCleanup() {
        requirePrivacySnapshotSchema("""{"schemaVersion":15}""", 15)
        assertTrue(runCatching { requirePrivacySnapshotSchema("""{"schemaVersion":15}""", 16) }
            .exceptionOrNull() is IllegalStateException)
        assertTrue(runCatching { requirePrivacySnapshotSchema("malformed", 16) }
            .exceptionOrNull() is IllegalStateException)
    }

    @Test fun privacyCleanupWaitsForTheNormalSnapshotWriter() = runBlocking {
        val repo = privacyRepository()
        val mutex = Mutex(locked = true)
        TimerRepository::class.java.getDeclaredField("writeMutex").apply {
            isAccessible = true
            set(repo, mutex)
        }
        val method = TimerRepository::class.java.declaredMethods.single {
            it.name == "redactEncryptedNoteRecoveryCopies"
        }.apply { isAccessible = true }
        val task = async(start = CoroutineStart.UNDISPATCHED) {
            runCatching {
                suspendCoroutineUninterceptedOrReturn<Any?> { continuation ->
                    method.invoke(repo, "guest", NoteEntry(), null, continuation)
                }
            }
        }
        // An invalid note fails inside the critical operation. It cannot reach
        // that validation while another normal snapshot writer owns the mutex.
        assertTrue(task.isActive)
        assertFalse(task.isCompleted)
        assertNull(withTimeoutOrNull(1_000L) { task.await(); true })
        mutex.unlock()
        val failure = task.await().exceptionOrNull()
        assertTrue(failure is IllegalStateException)
    }

    @Test fun projectedMediaMatchesFullDecodeAcrossAllRetainedVersions() {
        val raw = """{"schemaVersion":15,"notes":[{"id":"a","content":"正文","attachments":[{"id":"a1","fileName":"current.png"}],"revisions":[{"attachments":[{"id":"a2","fileName":"revision.png"}]}],"versions":[{"attachments":[{"id":"a3","fileName":"version.png"}]}]},{"id":"b","deletedAtEpochMillis":1,"attachments":[{"id":"b1","fileName":"recycled.png"}]}]}"""
        val full = Json { ignoreUnknownKeys = true }.decodeFromString<AppData>(raw)
        val expected = full.notes.flatMap { note -> note.attachments + note.revisions.flatMap { it.attachments } + note.versions.flatMap { it.attachments } }
        assertEquals(expected.map { it.fileName }, snapshotMediaReferences(raw).map { it.fileName })
        assertEquals(4, expected.size)
    }

    @Test fun unrelatedAttachmentNamesCannotMasqueradeAsMediaReferences() {
        val raw = """{"schemaVersion":15,"sessions":[{"attachments":[{"fileName":"unrelated.png"}]}],"notes":[{"content":"attachments","document":{"blocks":[{"attachments":[{"fileName":"not_metadata.png"}]}]},"attachments":[{"id":"real","fileName":"real.png"}]}]}"""
        assertEquals(listOf("real.png"), snapshotMediaReferences(raw).map { it.fileName })
    }

    @Test fun malformedMediaReferencesAbortPruningInsteadOfBecomingEmpty() {
        for (raw in listOf("{", """{"notes":null}""", """{"notes":[null]}""", """{"notes":[{"attachments":null}]}""", """{"notes":[{"versions":[{"attachments":[7]}]}]}""")) {
            assertTrue("Unexpected empty fallback for $raw", runCatching { snapshotMediaReferences(raw) }.isFailure)
        }
        assertTrue(snapshotMediaReferences("{}").isEmpty())
    }

    @Test fun rawAndVerifiedDeclaredFutureSchemasBothBlockOlderStartup() {
        assertNull(snapshotFutureSchema("""{"schemaVersion":15,"notes":[]}""", 15))
        assertEquals(16, snapshotFutureSchema("""{"schemaVersion":16,"notes":[]}""", 15))
        assertEquals(17, snapshotFutureSchema("""{"schemaVersion":15,"notes":[]}""", 17))
        assertEquals(Int.MAX_VALUE, snapshotFutureSchema("""{"schemaVersion":9223372036854775807}"""))
        assertEquals(18, snapshotFutureSchema("malformed", 18))
    }

    @Test fun schemaProjectionUsesTopLevelVersionOnly() {
        val raw = """{"notes":[{"schemaVersion":999,"content":"schemaVersion:999"}],"schemaVersion":15}"""
        assertNull(snapshotFutureSchema(raw))
        assertNull(snapshotFutureSchema("{}"))
    }

    @Test fun oldAcknowledgementsCannotReplaceNewTyping() {
        val draft = TimerFieldDraft("")
        val first = draft.edit(TextFieldValue("9", TextRange(1)))!!
        val last = draft.edit(TextFieldValue("90", TextRange(1)))!!
        draft.accept(TimerFieldReceipt("9", 1))
        draft.acknowledge(first, TimerFieldReceipt("9", 1))
        assertEquals("90", draft.value.text)
        draft.acknowledge(last, TimerFieldReceipt("90", 2))
        assertEquals(TextRange(1), draft.value.selection)
        draft.acknowledge(first, TimerFieldReceipt("9", 1))
        assertEquals("90", draft.value.text)
    }

    @Test fun unchangedRepositoryValueStillAcknowledgesClearingTheDraft() {
        val draft = TimerFieldDraft("")
        val first = draft.edit(TextFieldValue("9"))!!
        val cleared = draft.edit(TextFieldValue(""))!!
        draft.acknowledge(first, TimerFieldReceipt("9", 1))
        assertEquals("", draft.value.text)
        draft.acknowledge(cleared, TimerFieldReceipt("", 2))
        draft.accept(TimerFieldReceipt("来自同步", 3))
        assertEquals("来自同步", draft.value.text)
    }

    @Test fun composingChineseIsLocalUntilCommitted() {
        val draft = TimerFieldDraft("")
        val composing = TextFieldValue("测试", TextRange(2), TextRange(0, 2))
        assertNull(draft.edit(composing))
        draft.accept(TimerFieldReceipt("旧内容", 0))
        assertEquals(composing, draft.value)
        val committed = draft.commit()!!
        assertEquals("测试", committed.text)
        assertNull(draft.value.composition)
        draft.acknowledge(committed, TimerFieldReceipt("测试", 1))
        assertEquals(TextRange(2), draft.value.selection)
    }

    @Test fun priorSaveDoesNotInterruptANewComposition() {
        val draft = TimerFieldDraft("")
        val old = draft.edit(TextFieldValue("a"))!!
        val composing = TextFieldValue("a中文", TextRange(3), TextRange(1, 3))
        assertNull(draft.edit(composing))
        draft.acknowledge(old, TimerFieldReceipt("a", 1))
        assertEquals(composing, draft.value)
        val last = draft.edit(composing.copy(composition = null))!!
        draft.acknowledge(last, TimerFieldReceipt("a中文", 2))
        assertEquals("a中文", draft.value.text)
    }

    @Test fun selectingTextDoesNotTriggerAnotherWrite() {
        val draft = TimerFieldDraft("中文909")
        assertNull(draft.edit(TextFieldValue("中文909", TextRange(1, 4))))
        assertNull(draft.commit())
        assertEquals(TextRange(1, 4), draft.value.selection)
    }

    @Test fun rejectedSaveKeepsDraftAndCanBeRetried() {
        val draft = TimerFieldDraft("旧")
        val failed = draft.edit(TextFieldValue("新😀"))!!
        draft.acknowledge(failed, null)
        assertEquals("新😀", draft.value.text)
        assertTrue(draft.saveFailed)
        draft.accept(TimerFieldReceipt("旧", 0))
        assertEquals("新😀", draft.value.text)
        val retry = draft.retry()!!
        draft.acknowledge(retry, TimerFieldReceipt("新😀", 1))
        assertFalse(draft.saveFailed)
        assertNull(draft.retry())
    }

    @Test fun normalizationKeepsTheCaretInsideUnicodeText() {
        val draft = TimerFieldDraft("")
        val submission = draft.edit(TextFieldValue("  中文😀", TextRange(6)))!!
        assertEquals("中文😀", submission.text)
        draft.acknowledge(submission, TimerFieldReceipt("中文😀", 1))
        assertEquals(TextRange(4), draft.value.selection)
        assertEquals("中文😀", draft.value.text)
    }

    @Test fun sevenDigitsSurviveEveryDelayedIntermediateSave() {
        val draft = TimerFieldDraft("")
        val submissions = "9091203".indices.map { index ->
            draft.edit(TextFieldValue("9091203".take(index + 1), TextRange(index + 1)))!!
        }
        submissions.dropLast(1).forEach {
            draft.accept(TimerFieldReceipt(it.text, it.generation))
            draft.acknowledge(it, TimerFieldReceipt(it.text, it.generation))
            assertEquals("9091203", draft.value.text)
        }
        draft.acknowledge(submissions.last(), TimerFieldReceipt("9091203", 7))
        assertEquals("9091203", draft.value.text)
    }

    @Test fun aDelayedFlowEmissionAfterTheLatestReceiptCannotRollBackText() {
        val draft = TimerFieldDraft("", 100)
        val first = draft.edit(TextFieldValue("9"))!!
        val latest = draft.edit(TextFieldValue("9091203", TextRange(3)))!!
        draft.acknowledge(latest, TimerFieldReceipt("9091203", 102))
        draft.accept(TimerFieldReceipt("9", 101))
        draft.acknowledge(first, TimerFieldReceipt("9", 101))
        assertEquals("9091203", draft.value.text)
        assertEquals(TextRange(3), draft.value.selection)
        draft.accept(TimerFieldReceipt("同步新标题", 103))
        assertEquals("同步新标题", draft.value.text)
    }

    @Test fun anExplicitWriteRejectionIsNotAcknowledgedAsAnEmptySuccess() {
        val draft = TimerFieldDraft("旧标题", 10)
        val clear = draft.edit(TextFieldValue(""))!!
        draft.acknowledge(clear, null)
        assertTrue(draft.saveFailed)
        assertEquals("", draft.value.text)
        val retry = draft.retry()!!
        draft.acknowledge(retry, TimerFieldReceipt("", 11))
        assertFalse(draft.saveFailed)
    }

    @Test fun anUnexpectedStoredValuePreservesTheUsersDraft() {
        val draft = TimerFieldDraft("旧", 10)
        val request = draft.edit(TextFieldValue("保留中文😀"))!!
        draft.acknowledge(request, TimerFieldReceipt("另一个工作区", 20))
        assertTrue(draft.saveFailed)
        draft.accept(TimerFieldReceipt("另一个工作区", 20))
        assertEquals("保留中文😀", draft.value.text)
    }

    @Test fun anrTraceKeepsReadableTextAndClosesTheStream() {
        var closed = false
        val source = "main 线程\n等待消息😀"
        val input = object : java.io.ByteArrayInputStream(source.toByteArray(Charsets.UTF_8)) {
            override fun close() { closed = true; super.close() }
        }
        val result = collectAnrTrace { input }
        assertTrue(closed)
        assertTrue(result.contains("trace_status=captured"))
        assertTrue(result.contains("trace_truncated=false"))
        assertTrue(result.endsWith(source))
    }

    @Test fun anrTraceRetainsABoundedPrefixWhileScanningForMain() {
        val input = java.io.ByteArrayInputStream(ByteArray(512 * 1024) { 65 })
        val result = collectAnrTrace { input }
        assertTrue(result.contains("trace_truncated=true"))
        assertTrue(result.contains("trace_bytes=131072"))
        assertEquals(0, input.available())
        assertTrue(result.contains("trace_main_found=false"))
        assertTrue(result.length < 132000)
    }

    @Test fun missingOrUnreadableAnrTraceDoesNotDiscardExitMetadata() {
        assertEquals("trace_status=not_available", collectAnrTrace { null })
        assertTrue(collectAnrTrace { throw SecurityException("denied") }.contains("read_failed"))
        var closed = false
        val input = object : java.io.InputStream() {
            override fun read(): Int = throw java.io.IOException("unavailable")
            override fun close() { closed = true }
        }
        assertTrue(collectAnrTrace { input }.contains("IOException"))
        assertTrue(closed)
    }

    @Test fun anrMainAfterTheOldLimitIsCapturedWithItsStack() {
        val prefix = "background stack line\n".repeat(8000)
        val main = "\"main\" prio=5 tid=19 Blocked\n  at test.Save.await(测试.kt:9)\n\n"
        val result = collectAnrTrace { (prefix + main + "\"other\" daemon tid=2\n").byteInputStream() }
        assertTrue(result.contains("trace_main_found=true"))
        assertTrue(result.contains("trace_main_section\n$main"))
        assertFalse(result.substringAfter("trace_main_section").contains("\"other\""))
        assertTrue(result.length < 132000)
    }

    @Test fun malformedUnendingTraceHasABoundedReadAndAllocation() {
        val input = java.io.ByteArrayInputStream(ByteArray(5 * 1024 * 1024) { 65 })
        val result = collectAnrTrace { input }
        assertEquals(1024 * 1024 - 1, input.available())
        assertTrue(result.contains("trace_scan_truncated=true"))
        assertTrue(result.contains("trace_main_found=false"))
        assertTrue(result.length < 132000)
    }

    @Test fun staleOverLimitCallbacksKeepTheAcceptedLastCharacter() {
        val earlierFrame = TextFieldValue("12345678901234567890123", TextRange(23))
        val next = TextFieldValue("1234567890123456789012345", TextRange(25))
        assertEquals("123456789012345678901234", boundedFieldEdit(earlierFrame, next, 24).text)
        assertEquals(TextRange(24), boundedFieldEdit(earlierFrame, next, 24).selection)
    }

    @Test fun excessInsertionDoesNotDestroyTheExistingSuffix() {
        val base = TextFieldValue("abcdefghijklmnopqrstuvwx", TextRange(4))
        val inserted = TextFieldValue("abcd12345efghijklmnopqrstuvwx", TextRange(9))
        val result = boundedFieldEdit(base, inserted, 24)
        assertEquals(base.text, result.text)
        assertEquals(TextRange(4), result.selection)
        val replacing = TextFieldValue("abcd12345678klmnopqrstuvwx", TextRange(12))
        assertEquals("abcd123456klmnopqrstuvwx", boundedFieldEdit(base, replacing, 24).text)
    }

    @Test fun truncationNeverSplitsAnEmojiSurrogatePair() {
        val result = boundedFieldEdit(TextFieldValue("abc"), TextFieldValue("abc😀", TextRange(5)), 4)
        assertEquals("abc", result.text)
        assertEquals(TextRange(3), result.selection)
        assertEquals("abc😀", boundedFieldEdit(TextFieldValue("abc"), TextFieldValue("abc😀"), 5).text)
    }

    @Test fun chineseCompositionCanGrowThenCommitIntoTheRemainingSpace() {
        val draft = TimerFieldDraft("12345678901234567890ABCD", maxLength = 24)
        val composing = TextFieldValue("12345678901234567890zhongwenCD", TextRange(28), TextRange(20, 28))
        assertNull(draft.edit(composing))
        assertEquals(composing, draft.value)
        val committed = draft.edit(TextFieldValue("12345678901234567890中文CD", TextRange(22)))!!
        assertEquals("12345678901234567890中文CD", committed.text)
        assertEquals(TextRange(22), draft.value.selection)
    }

    @Test fun leavingAComposingFieldAlsoHonoursTheLengthLimit() {
        val draft = TimerFieldDraft("abcdefghijklmnopqrstuv", maxLength = 24)
        assertNull(draft.edit(TextFieldValue("abcdefghijklmnopqrstuv中文测试", TextRange(26), TextRange(22, 26))))
        assertEquals("abcdefghijklmnopqrstuv中文", draft.commit()!!.text)
        assertNull(draft.value.composition)
        assertEquals(TextRange(24), draft.value.selection)
    }

    @Test fun legacyOverlongTextCanBeEditedWithoutLosingUnchangedContent() {
        val legacy = "a".repeat(30)
        assertEquals(legacy.dropLast(1), boundedFieldEdit(TextFieldValue(legacy), TextFieldValue(legacy.dropLast(1)), 24).text)
    }

    private fun initial(pinned: Boolean, title: String = "页面") = NoteDraftState(
        title = title, accentSeed = "amber", pinned = pinned, folderId = null,
        markdownEnabled = true,
        blocks = listOf(NoteBlock(id = "text", type = NoteBlockType.TEXT, text = "正文"))
    )

    @Test fun aCleanNewVisitRefreshesRestoredPinMetadata() {
        val model = DocumentEditorSessionViewModel()
        val old = model.session("note", "workspace", "visit-1", initial(true), false)
        val restored = model.session("note", "workspace", "visit-2", initial(false), false)
        assertNotSame(old, restored)
        assertFalse(restored.pinned.value)
    }

    @Test fun configurationChangesKeepTheEditingSession() {
        val model = DocumentEditorSessionViewModel()
        val old = model.session("note", "workspace", "same-visit", initial(true), false)
        old.titleText.value = "未提交中文"
        val rotated = model.session("note", "workspace", "same-visit", initial(false), false)
        assertSame(old, rotated)
        assertEquals("未提交中文", rotated.titleText.value)
    }

    @Test fun anUnsavedVisitRemainsRecoverable() {
        for (state in listOf(DocumentEditorSaveState.SAVING, DocumentEditorSaveState.FAILED)) {
            val model = DocumentEditorSessionViewModel()
            val old = model.session("note", "workspace", "visit-1", initial(true), false)
            old.titleText.value = "保留草稿"
            old.saveState.value = state
            val reopened = model.session("note", "workspace", "visit-2", initial(false), false)
            assertSame(old, reopened)
            assertEquals("保留草稿", reopened.titleText.value)
        }
    }

    @Test fun equalNoteIdsInDifferentAccountsHaveDifferentSessions() {
        val model = DocumentEditorSessionViewModel()
        val first = model.session("note", "one", "visit", initial(true), false)
        first.saveState.value = DocumentEditorSaveState.FAILED
        val second = model.session("note", "two", "visit", initial(false), false)
        assertNotSame(first, second)
        assertFalse(second.pinned.value)
    }

    @Test fun anOldExitCallbackCannotClearTheNewSession() {
        val model = DocumentEditorSessionViewModel()
        val old = model.session("note", "workspace", "one", initial(true), false)
        val current = model.session("note", "workspace", "two", initial(false), false)
        model.clear("note", "workspace", old)
        assertSame(current, model.session("note", "workspace", "two", initial(true), false))
    }

    @Test fun anAcknowledgedLocalSaveAllowsFreshMetadataOnReentry() {
        val model = DocumentEditorSessionViewModel()
        val old = model.session("note", "workspace", "one", initial(true), false)
        old.saveState.value = DocumentEditorSaveState.LOCAL_SAVED
        val current = model.session("note", "workspace", "two", initial(false, "恢复标题"), false)
        assertEquals("恢复标题", current.titleText.value)
        assertFalse(current.pinned.value)
    }

    @Test fun untouchedNormalizedDocumentsIgnoreCursorAndSelectionChanges() {
        val normalizedDocuments = listOf(
            initial(false).copy(blocks = listOf(NoteBlock(id = "empty_canvas", type = NoteBlockType.TEXT))),
            initial(false),
            initial(false).copy(blocks = listOf(
                NoteBlock(id = "image", type = NoteBlockType.IMAGE, attachmentId = "photo", caption = "原图"),
                NoteBlock(id = "contact", type = NoteBlockType.CONTACT, contactName = "联系人")
            ))
        )
        for (start in normalizedDocuments) {
            val session = DocumentEditorSession(start, false)
            assertTrue(session.canLeaveUnmodified(start, requiresBlankDeletion = false, workspaceMatches = true))
            val selected = start.copy(activeTextBlockId = start.blocks.first().id,
                selections = mapOf(start.blocks.first().id to TextRange(0, 1)))
            assertTrue(session.canLeaveUnmodified(selected, requiresBlankDeletion = false, workspaceMatches = true))
            assertFalse(session.exitSaveGate.isDurableAtEpoch(0L))
            assertFalse(session.exitSaveGate.hasPendingPersistence())
        }
    }

    @Test fun persistentDocumentChangesCannotUseTheUntouchedVisitExit() {
        val text = NoteBlock(id = "text", type = NoteBlockType.TEXT, text = "正文")
        val image = NoteBlock(id = "image", type = NoteBlockType.IMAGE, attachmentId = "photo", caption = "原图")
        val start = initial(false).copy(blocks = listOf(text, image))
        val session = DocumentEditorSession(start, false)
        val changes = mapOf(
            "title" to start.copy(title = "新标题"),
            "accent" to start.copy(accentSeed = "blue"),
            "pin" to start.copy(pinned = true),
            "folder" to start.copy(folderId = "folder"),
            "markdown" to start.copy(markdownEnabled = false),
            "text" to start.copy(blocks = listOf(text.copy(text = "新的正文"), image)),
            "image" to start.copy(blocks = listOf(text, image.copy(attachmentId = "replacement"))),
            "caption" to start.copy(blocks = listOf(text, image.copy(caption = "修改说明")))
        )
        for ((field, changed) in changes) {
            assertFalse(field, session.canLeaveUnmodified(changed,
                requiresBlankDeletion = false, workspaceMatches = true))
        }
    }

    @Test fun acceptedWritesRestoresAndWorkspaceBoundariesRequireTheDurablePath() {
        val start = initial(false)
        val reverted = DocumentEditorSession(start, false)
        // Restoring the entry text after an accepted edit does not cancel its storage obligation.
        reverted.saveRequestGeneration.value = 1L
        assertFalse(reverted.canLeaveUnmodified(start, requiresBlankDeletion = false, workspaceMatches = true))
        reverted.saveState.value = DocumentEditorSaveState.FAILED
        assertFalse(reverted.canLeaveUnmodified(start, requiresBlankDeletion = false, workspaceMatches = true))

        val restoring = DocumentEditorSession(start, false)
        restoring.pendingRevisionRestore.value = NoteRevisionSnapshot(title = "历史标题")
        assertFalse(restoring.canLeaveUnmodified(start, requiresBlankDeletion = false, workspaceMatches = true))

        val pending = DocumentEditorSession(start, false)
        pending.exitSaveGate.beginPersistence(draft = NoteEntry(id = "note"),
            requiresBlankDeletion = false, queueEpoch = 1L, onComplete = {})
        assertFalse(pending.canLeaveUnmodified(start, requiresBlankDeletion = false, workspaceMatches = true))

        val untouched = DocumentEditorSession(start, false)
        assertFalse(untouched.canLeaveUnmodified(start, requiresBlankDeletion = false, workspaceMatches = false))
        assertFalse(untouched.canLeaveUnmodified(start, requiresBlankDeletion = true, workspaceMatches = true))
    }

    @Test fun externalImageDeletionKeepsUnsavedTextSelectionAndComposition() {
        val image = NoteBlock(id = "image", type = NoteBlockType.IMAGE, attachmentId = "removed")
        val pending = image.copy(id = "pending", attachmentId = "pending:operation")
        val start = initial(false).copy(blocks = initial(false).blocks + image + pending)
        val session = DocumentEditorSession(start, false)
        session.acceptAttachmentIds(setOf("removed"))
        val typed = TextFieldValue("未提交中文", TextRange(3), TextRange(0, 3))
        session.textFieldStates["text"] = typed
        session.titleText.value = "本地标题"
        session.undoStack.add(start)
        session.redoStack.add(start)
        session.acceptAttachmentIds(emptySet())
        assertEquals(listOf("text", "pending"), session.blocks.value.map { it.id })
        assertEquals(typed, session.textFieldStates["text"])
        assertEquals("本地标题", session.titleText.value)
        assertTrue((session.undoStack + session.redoStack).all { draft -> draft.blocks.none { it.attachmentId == "removed" } })
        assertEquals(1L, session.saveRequestGeneration.value)
    }

    @Test fun replacingAFileKeepsItsBlockThroughEditsUndoAndRedo() {
        val attachment = NoteBlock(id = "doc", type = NoteBlockType.IMAGE, attachmentId = "before", caption = "说明")
        val other = attachment.copy(id = "removed", attachmentId = "deleted")
        val start = initial(false).copy(blocks = initial(false).blocks + attachment + other)
        val session = DocumentEditorSession(start, false)
        session.acceptAttachmentIds(setOf("before", "deleted"))
        val liveText = TextFieldValue("未提交", TextRange(2), TextRange(0, 2))
        session.textFieldStates["text"] = liveText
        session.undoStack.add(start)
        session.redoStack.add(start)
        val published = attachment.copy(attachmentId = "after", caption = "文件名")
        session.acceptAttachmentIds(setOf("after"), listOf(published))
        val expected = initial(false).blocks + attachment.copy(attachmentId = "after")
        assertEquals(expected, session.blocks.value)
        assertEquals(expected, session.undoStack.single().blocks)
        assertEquals(expected, session.redoStack.single().blocks)
        assertEquals(liveText, session.textFieldStates["text"])
        assertEquals(1L, session.saveRequestGeneration.value)
        session.acceptAttachmentIds(setOf("after"), listOf(published))
        assertEquals(1L, session.saveRequestGeneration.value)
    }

    @Test fun firstAttachmentObservationDoesNotRemoveUnknownLegacyBlocks() {
        val image = NoteBlock(id = "image", type = NoteBlockType.IMAGE, attachmentId = "legacy")
        val session = DocumentEditorSession(initial(false).copy(blocks = listOf(image)), false)
        session.acceptAttachmentIds(emptySet())
        assertEquals(listOf(image), session.blocks.value)
    }

    @Test fun deletingTheLastImageLeavesAnEditableEmptyCanvas() {
        val image = NoteBlock(id = "image", type = NoteBlockType.IMAGE, attachmentId = "removed")
        val session = DocumentEditorSession(initial(false).copy(blocks = listOf(image)), false)
        session.acceptAttachmentIds(setOf("removed"))
        session.acceptAttachmentIds(emptySet())
        assertEquals(1, session.blocks.value.size)
        assertEquals(NoteBlockType.TEXT, session.blocks.value.single().type)
        assertEquals("", session.blocks.value.single().text)
    }
}
"####;
