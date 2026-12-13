//! Android adapter for the Rust timer projection. The state holder is scoped
//! by workspace and the exact immutable inputs, never by the number of rows.
pub const CONTENTS: &str = r####"package com.ofairyo.gridtimer.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.key
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import com.ofairyo.gridtimer.core.NativeOptimizerBridge
import com.ofairyo.gridtimer.data.AppData
import com.ofairyo.gridtimer.data.ArchivedTask
import com.ofairyo.gridtimer.data.Category
import com.ofairyo.gridtimer.data.TimerSession
import com.ofairyo.gridtimer.data.saturatedDurationAdd
import com.ofairyo.gridtimer.data.isTimerAppendTo
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

internal class TimerReferenceKey(private val value: Any) {
    override fun equals(other: Any?): Boolean = other is TimerReferenceKey && value === other.value
    override fun hashCode(): Int = System.identityHashCode(value)
}

internal class TimerSlotHistory(
    val count: Int = 0,
    val archived: Int = 0,
    val longest: TimerSession? = null,
    val todayDuration: Long = 0L,
    val todayCount: Int = 0,
    val recent: List<TimerSession> = emptyList()
) {
    val latest get() = recent.firstOrNull()
}

private val emptySlotHistory = TimerSlotHistory()

internal class TimerHistory(
    val latest: TimerSession? = null,
    val peak: TimerSession? = null,
    val todayTotal: Long = 0L,
    val todayCount: Int = 0,
    val busiestSlotId: Int? = null,
    val busiestDuration: Long = 0L,
    private val slots: Map<Int, TimerSlotHistory> = emptyMap()
) {
    operator fun get(id: Int): TimerSlotHistory = slots[id] ?: emptySlotHistory
}

private val emptyTimerHistory = TimerHistory()

// Main-dispatcher only. This is scoped to one workspace, archive snapshot
// and local day. Keep at most the last complete source until its successor
// is published. Leaving the timer surface also releases that source.
private class LastTimerProjection {
    private var source: List<TimerSession>? = null
    private var summary: TimerHistory? = null

    fun publish(input: List<TimerSession>, result: TimerHistory) {
        source = input
        summary = result
    }

    fun preview(input: List<TimerSession>): TimerHistory? {
        val old = source ?: return null
        return if (input.isTimerAppendTo(old)) summary else null
    }
}

internal class AppDataUiIndex(
    private val categories: Map<String, Category>,
    private val projection: State<TimerHistory?>,
    val clock: State<Long>
) {
    fun categoryFor(categoryId: String?): Category? = categoryId?.let(categories::get)
    val history: TimerHistory get() = projection.value ?: emptyTimerHistory
}

@Composable
internal fun rememberAppDataUiIndex(
    workspace: String, appData: AppData, clock: State<Long>, day: Pair<Long, Long>, active: Boolean
): AppDataUiIndex = key(workspace) {
    val sessions = appData.sessions
    val archives = appData.archivedTasks
    val categories = remember(TimerReferenceKey(appData.categories)) {
        appData.categories.associateBy(Category::id)
    }
    val last = remember(TimerReferenceKey(archives), day, active) { LastTimerProjection() }
    // Replace the state holder itself when input changes. A late completion
    // belongs to the old holder, even for a same-length replacement or undo.
    val projection = key(TimerReferenceKey(sessions), TimerReferenceKey(archives), day) {
        produceState<TimerHistory?>(initialValue = null, key1 = active) {
            if (active && value == null) {
                value = withContext(Dispatchers.Default) {
                    loadTimerHistory(sessions, archives, day, appData.slots.size)
                }
            }
            if (active) value?.let { last.publish(sessions, it) }
        }
    }
    val visible = remember(projection, last) {
        val previous = last.preview(sessions)
        if (previous == null) projection
        else androidx.compose.runtime.derivedStateOf { projection.value ?: previous }
    }
    remember(TimerReferenceKey(categories), visible, clock) {
        AppDataUiIndex(categories, visible, clock)
    }
}

private fun loadTimerHistory(
    sessions: List<TimerSession>, archives: List<ArchivedTask>, day: Pair<Long, Long>, slotCount: Int
): TimerHistory {
    if (sessions.isEmpty() && archives.isEmpty()) return emptyTimerHistory
    val start = android.os.SystemClock.elapsedRealtimeNanos()
    val ids = IntArray(sessions.size)
    val ended = LongArray(sessions.size)
    val durations = LongArray(sessions.size)
    sessions.forEachIndexed { i, row ->
        ids[i] = row.slotId
        ended[i] = row.endedAtEpochMillis
        durations[i] = row.durationMillis
    }
    val words = NativeOptimizerBridge.projectTimerHistory(
        ids, ended, durations, IntArray(archives.size) { archives[it].originalSlotId },
        day.first, day.second
    )
    val projection = words?.let { decodeTimerHistory(it, sessions, archives.size) }
        ?: return fallbackTimerHistory(sessions, archives, day)
    if (HomePerformanceTrace.shouldSampleUiIndexComparison()) {
        val sampleStart = android.os.SystemClock.elapsedRealtimeNanos()
        fallbackTimerHistory(sessions, archives, day)
        HomePerformanceTrace.recordUiIndexComparison(
            nativeElapsedNanos = sampleStart - start,
            kotlinBaselineElapsedNanos = android.os.SystemClock.elapsedRealtimeNanos() - sampleStart,
            slotCount = slotCount, sessionCount = sessions.size, archivedTaskCount = archives.size
        )
    }
    return projection
}

// Match TimerProjection::encode. Reject a partial, inconsistent or foreign
// index before publishing any of its records to an interactive screen.
private fun decodeTimerHistory(
    words: LongArray, sessions: List<TimerSession>, archiveSize: Int
): TimerHistory? {
    if (words.size < 6) return null
    fun session(position: Int): TimerSession? {
        val i = words[position]
        return if (i in 0L until sessions.size.toLong()) sessions[i.toInt()] else null
    }
    val latest = session(0)
    val peak = session(1)
    if (sessions.isNotEmpty() && (latest == null || peak == null)) return null
    val slots = linkedMapOf<Int, TimerSlotHistory>()
    var offset = 6
    var rowCount = 0L
    var archivedCount = 0L
    var dayCount = 0L
    var dayTotal = 0L
    while (offset < words.size) {
        if (words.size - offset < 7) return null
        val id = words[offset].toInt()
        val count = words[offset + 1]
        val archived = words[offset + 2]
        val longest = session(offset + 3)
        val total = words[offset + 4]
        val today = words[offset + 5]
        val size = words[offset + 6]
        offset += 7
        if (id in slots || count !in 0L..sessions.size.toLong() ||
            archived !in 0L..archiveSize.toLong() || today !in 0L..count || total < 0L ||
            size != minOf(count, 20L) || size > (words.size - offset).toLong() ||
            (count > 0 && longest?.slotId != id)) return null
        val recent = ArrayList<TimerSession>(size.toInt())
        repeat(size.toInt()) {
            val row = session(offset++) ?: return null
            if (row.slotId != id) return null
            recent.add(row)
        }
        slots[id] = TimerSlotHistory(count.toInt(), archived.toInt(), longest, total, today.toInt(), recent)
        rowCount += count
        archivedCount += archived
        dayCount += today
        dayTotal = saturatedDurationAdd(dayTotal, total)
    }
    if (rowCount != sessions.size.toLong() || archivedCount != archiveSize.toLong() ||
        dayCount != words[3] || dayTotal != words[2]) return null
    val busiest = words[4].toInt().takeIf { dayCount > 0L }
    if (busiest != null && slots[busiest]?.todayDuration != words[5]) return null
    return TimerHistory(latest, peak, dayTotal, dayCount.toInt(), busiest, words[5], slots)
}

// Preserve offline behavior when a native library is unavailable. This path
// also runs on the worker and never holds a complete per-slot history.
private fun fallbackTimerHistory(
    sessions: List<TimerSession>, archives: List<ArchivedTask>, day: Pair<Long, Long>
): TimerHistory {
    val counts = sessions.groupingBy { it.slotId }.eachCount()
    val archived = archives.groupingBy { it.originalSlotId }.eachCount()
    val byDay = linkedMapOf<Int, Long>()
    val perDay = mutableMapOf<Int, Int>()
    val peaks = mutableMapOf<Int, TimerSession>()
    val recent = mutableMapOf<Int, MutableList<TimerSession>>()
    for (row in sessions) {
        val id = row.slotId
        val peak = peaks[id]
        if (peak == null || row.durationMillis > peak.durationMillis) peaks[id] = row
        if (row.endedAtEpochMillis in day.first until day.second) {
            byDay[id] = saturatedDurationAdd(byDay[id] ?: 0L,
                row.durationMillis.coerceIn(0L, 10L * 365 * 24 * 60 * 60 * 1_000))
            perDay[id] = (perDay[id] ?: 0) + 1
        }
        val items = recent.getOrPut(id) { ArrayList(20) }
        if (items.size == 20 && items.last().endedAtEpochMillis >= row.endedAtEpochMillis) continue
        if (items.size == 20) items.removeAt(19)
        val at = items.indexOfFirst { it.endedAtEpochMillis < row.endedAtEpochMillis }
        items.add(if (at < 0) items.size else at, row)
    }
    val slots = (counts.keys + archived.keys).associateWith { id ->
        TimerSlotHistory(counts[id] ?: 0, archived[id] ?: 0, peaks[id], byDay[id] ?: 0L,
            perDay[id] ?: 0, recent[id].orEmpty())
    }
    val busiest = byDay.maxByOrNull { it.value }
    return TimerHistory(
        sessions.maxByOrNull(TimerSession::endedAtEpochMillis),
        sessions.maxByOrNull(TimerSession::durationMillis),
        byDay.values.fold(0L, ::saturatedDurationAdd), perDay.values.sum(),
        busiest?.key, busiest?.value ?: 0L, slots
    )
}
"####;
