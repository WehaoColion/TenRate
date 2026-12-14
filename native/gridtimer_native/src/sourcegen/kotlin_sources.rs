Warning: truncated output (original token count: 657206)
... 1580246 bytes omitted ...

// v2.23.2.21 - Keep recent sticky summaries in the visible list scope.
// v2.23.2.6 - Preview Markdown and mathematical formulas without rewriting note source.
// v2.23.2.5 - Bridge Android direct questions separately and allow empty knowledge collections.
// v2.23.2.4 - Expose the actual editor focus and interactions to the question dialog.
// v2.22.49.13 - Keep the paper title visible above the keyboard while editing its first line.
// v2.22.49.12 - Keep the note caret visible and fit six formatting actions in one row.
// v2.22.49.3 - Reserve layout space for the document editor toolbar above the keyboard.
// v2.22.49 - Keep undo and redo compatible with API 26 while compiling SDK 35.
// v2.22.52 - Structured knowledge workspace.
// v2.22.39 - Align timer status fallback wording with the native engine.
// v2.22.35 - Restore archives durably, report the destination, and open the restored timer.
// Rust-owned Android source templates emitted into Gradle's generated Kotlin source set.
// Edit behavior here, then let the source generator materialize the Android entry layer.

#[path = "android_timer_index.rs"]
mod android_timer_index;

pub struct KotlinSource {
    pub path: &'static str,
    pub contents: &'static str,
}

pub const SOURCES: &[KotlinSource] = &[
    KotlinSource {
        path: "com/ofairyo/gridtimer/core/NativeOptimizerBridge.kt",
        contents: r####"package com.ofairyo.gridtimer.core

import com.ofairyo.gridtimer.data.FinanceReportPeriod
import com.ofairyo.gridtimer.data.FinanceReportSnapshot
import com.ofairyo.gridtimer.data.FinanceSnapshot
import com.ofairyo.gridtimer.data.FinanceBucketTotals
import com.ofairyo.gridtimer.data.FinanceLedgerAggregate
import com.ofairyo.gridtimer.data.FinanceMonthSnapshotSummary
import com.ofairyo.gridtimer.data.HomeFocusKind
import com.ofairyo.gridtimer.data.MicroBreakPhase
import com.ofairyo.gridtimer.platform.NativeBridgeDeviceQuirks
import java.util.Locale

internal data class HistorySessionFilterResult(
    val matchedIndices: IntArray,
    val todayTotalMillis: Long,
    val weekTotalMillis: Long
)

internal data class SmartNoteDigest(
    val title: String,
    val preview: String
)

internal sealed interface NativeNoteUpsertResult {
    data class Applied(val appDataJson: String) : NativeNoteUpsertResult
    data class Rejected(val reason: String) : NativeNoteUpsertResult
    data object Unavailable : NativeNoteUpsertResult
    data class ContractFailure(val detail: String) : NativeNoteUpsertResult
}

internal data class TimerSessionWindowSummary(
    val totalDurationMillis: Long,
    val sessionCount: Int,
    val busiestSlotId: Int?,
    val busiestSlotDurationMillis: Long,
    val latestSessionIndex: Int?,
    val peakSessionIndex: Int?
)

internal data class NativeMicroBreakSession(
    val startedAtEpochMillis: Long,
    val endedAtEpochMillis: Long,
    val durationMillis: Long
)

internal data class NativeMicroBreakTransition(
    val typeCode: Int,
    val occurredAtEpochMillis: Long
)

internal data class NativeNoteCollectionSection(
    val kindCode: Int,
    val epochDay: Long,
    val noteIndices: IntArray
)

internal data class NativeNoteDocumentTextDigest(
    val suggestedTitle: String?,
    val suggestedPreview: String?,
    val plainText: String,
    val searchableText: String
)

internal data class NativeFinanceTrendSnapshot(
    val incomeDelta: Long,
    val outflowDelta: Long,
    val netCashflowDelta: Long,
    val netWorthDelta: Long,
    val currentRecordedDays: Int,
    val previousRecordedDays: Int,
    val mostOffTargetBucketCode: Int,
    val mostOffTargetRatioDelta: Float,
    val cashflowComparisonAvailable: Boolean,
    val netWorthComparisonAvailable: Boolean
)

internal data class NativeFinanceHealthScore(
    val score: Int,
    val riskLevelCode: Int,
    val cashflowScore: Float,
    val defensiveScore: Float,
    val liabilityScore: Float,
    val passiveScore: Float,
    val wageScore: Float,
    val recordScore: Float,
    val disciplineScore: Float,
    val momentumScore: Float,
    val warningCount: Int
)

internal data class NativeFinanceAlertPlanItem(
    val kindCode: Int,
    val bucketCode: Int,
    val drift: Float
)

internal data class NativeFinanceAlertRenderArgs(
    val kindCode: Int,
    val bucketCode: Int,
    val drift: Float,
    val direction: String,
    val actualPercent: String,
    val targetPercent: String,
    val bucketLabel: String,
    val scopeLabel: String,
    val coverageUnitLabel: String,
    val recordedDays: Int
)

internal data class NativeMicroBreakResolution(
    val accumulatedMillis: Long,
    val runningSinceEpochMillis: Long,
    val microBreakPhase: MicroBreakPhase,
    val microBreakCycleIndex: Int,
    val microBreakPhaseProgressMillis: Long,
    val updatedAt: Long,
    val sessions: List<NativeMicroBreakSession>,
    val transitions: List<NativeMicroBreakTransition>
)

internal object NativeOptimizerBridge {
    private const val FINANCE_SNAPSHOT_FIELD_COUNT = 10
    private const val FINANCE_LEDGER_AGGREGATE_FIELD_COUNT = 10
    private const val FINANCE_MONTH_SUMMARY_FIELD_COUNT = 4
    private const val FINANCE_TREND_FIELD_COUNT = 10
    private const val FINANCE_HEALTH_SCORE_FIELD_COUNT = 11
    private const val FINANCE_ALERT_PLAN_FIELD_COUNT = 3
    private const val FINANCE_ALERT_RENDER_ARG_FIELD_COUNT = 10
    private const val FINANCE_DETAIL_REPORT_FIELD_COUNT = 11
    private const val FINANCE_PROFILE_SUMMARY_FIELD_COUNT = 2
    private const val FINANCE_MONTHLY_LEDGER_STATE_FIELD_COUNT = 6
    private const val HISTORY_SESSION_SUMMARY_PREFIX_FIELD_COUNT = 2
    private const val SMART_NOTE_DIGEST_FIELD_COUNT = 2
    private const val MICRO_BREAK_RESOLUTION_HEADER_FIELD_COUNT = 8
    private const val MICRO_BREAK_SESSION_FIELD_COUNT = 3
    private const val MICRO_BREAK_TRANSITION_FIELD_COUNT = 2
    private const val MICRO_BREAK_PAUSE_RESOLUTION_FIELD_COUNT = 10
    private const val TIMER_SESSION_WINDOW_SUMMARY_FIELD_COUNT = 6
    private const val NOTE_DOCUMENT_TEXT_DIGEST_FIELD_COUNT = 4
    private const val HOME_FOCUS_SUGGESTION_FIELD_COUNT = 2
    private const val HOME_FOCUS_KIND_RUNNING = 0
    private const val HOME_FOCUS_KIND_RESUME = 1
    private const val HOME_FOCUS_KIND_START_FRESH = 2
    private const val MICRO_BREAK_PHASE_FOCUS = 0
    private const val MICRO_BREAK_PHASE_BREAK = 1
    private const val TIMER_DROP_TARGET_RECT_FIELD_COUNT = 4
    private const val TIMER_DROP_TARGET_TRANSLATION_FIELD_COUNT = 2
    private const val TIMER_DROP_TARGET_POINT_FIELD_COUNT = 2
    private const val TIMER_INSERT_INDEX_STABILIZATION_FIELD_COUNT = 3
    private const val NOTE_COLLECTION_SECTION_KIND_PINNED = 0
    private const val NOTE_COLLECTION_SECTION_KIND_DAY = 1
    private const val NOTE_COLLECTION_SECTION_HEADER_FIELD_COUNT = 3
    private const val THEME_TOKEN_FIELD_COUNT = 37
    const val REPOSITORY_PERSIST_PLAN_COPY_STATE_TO_BACKUP = 1
    const val REPOSITORY_PERSIST_PLAN_WRITE_BACKUP_FROM_ENCODED = 2
    const val REPOSITORY_PERSIST_PLAN_ENSURE_BACKUP_AFTER_STATE = 4
    private const val MICRO_BREAK_FOCUS_MIN_MILLIS = 3L * 60L * 1_000L
    private const val MICRO_BREAK_FOCUS_MAX_MILLIS = 5L * 60L * 1_000L
    private const val MICRO_BREAK_FOCUS_STEP_MILLIS = 15_000L
    private const val MICRO_BREAK_FOCUS_VARIANT_COUNT =
        ((MICRO_BREAK_FOCUS_MAX_MILLIS - MICRO_BREAK_FOCUS_MIN_MILLIS) / MICRO_BREAK_FOCUS_STEP_MILLIS).toInt() + 1

    private val nativeAvailable: Boolean by lazy(LazyThreadSafetyMode.PUBLICATION) {
        if (NativeBridgeDeviceQuirks.currentDecision().disableNativeBridge) {
            false
        } else {
            runCatching {
                System.loadLibrary("gridtimer_native")
                true
            }.getOrDefault(false)
        }
    }

    fun verifySyncRendezvousSignature(
        payload: String,
        publicKeyBase64: String,
        signatureBase64: String
    ): Boolean {
        if (
            !nativeAvailable ||
            payload.isEmpty() ||
            payload.toByteArray(Charsets.UTF_8).size > 8 * 1024 ||
            publicKeyBase64.length != 43 ||
            signatureBase64.length != 86
        ) {
            return false
        }
        return runCatching {
            nativeVerifySyncRendezvousSignature(payload, publicKeyBase64, signatureBase64)
        }.getOrDefault(false)
    }

    fun matchesHistoryQuery(query: String, haystack: String): Boolean {
        return batchMatchHistoryQuery(query, listOf(haystack)).firstOrNull() ?: true
    }

    fun batchMatchHistoryQuery(query: String, haystacks: List<String>): BooleanArray {
        if (haystacks.isEmpty()) {
            return BooleanArray(0)
        }
        if (!nativeAvailable) {
            return fallbackBatchMatchHistoryQuery(query, haystacks)
        }
        return runCatching {
            nativeBatchMatchHistoryQuery(query, haystacks.toTypedArray())
        }.getOrElse {
            fallbackBatchMatchHistoryQuery(query, haystacks)
        }
    }

    fun computeFinanceSnapshot(
        activeIncomeMonthly: Long,
        assetIncomeMonthly: Long,
        livingExpenseMonthly: Long,
        liabilityPaymentMonthly: Long,
        cashReserve: Long,
        productiveAssetValue: Long,
        liabilityBalance: Long
    ): FinanceSnapshot? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeComputeFinanceSnapshot(
                activeIncomeMonthly = activeIncomeMonthly,
                assetIncomeMonthly = assetIncomeMonthly,
                livingExpenseMonthly = livingExpenseMonthly,
                liabilityPaymentMonthly = liabilityPaymentMonthly,
                cashReserve = cashReserve,
                productiveAssetValue = productiveAssetValue,
                liabilityBalance = liabilityBalance
            )
        }.getOrNull()
            ?.takeIf { it.size == FINANCE_SNAPSHOT_FIELD_COUNT }
            ?.let { values ->
                FinanceSnapshot(
                    totalIncomeMonthly = values[0].toLong(),
                    totalOutflowMonthly = values[1].toLong(),
                    netCashflowMonthly = values[2].toLong(),
                    freedomGapMonthly = values[3].toLong(),
                    passiveCoverageRatio = values[4].toFloat(),
                    wageDependenceRatio = values[5].toFloat(),
                    liabilityPressureRatio = values[6].toFloat(),
                    netWorth = values[7].toLong(),
                    defensiveMonths = values[8].takeUnless(Double::isNaN)?.toFloat(),
                    assetYieldRatio = values[9].toFloat()
                )
            }
    }

    fun computeFinanceReportSnapshot(
        activeIncomeMonthly: Long,
        assetIncomeMonthly: Long,
        livingExpenseMonthly: Long,
        liabilityPaymentMonthly: Long,
        cashReserve: Long,
        productiveAssetValue: Long,
        liabilityBalance: Long,
        period: FinanceReportPeriod
    ): FinanceReportSnapshot? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeComputeFinanceReportSnapshot(
                activeIncomeMonthly = activeIncomeMonthly,
                assetIncomeMonthly = assetIncomeMonthly,
                livingExpenseMonthly = livingExpenseMonthly,
                liabilityPaymentMonthly = liabilityPaymentMonthly,
                cashReserve = cashReserve,
                productiveAssetValue = productiveAssetValue,
                liabilityBalance = liabilityBalance,
                periodCode = period.nativeCode
            )
        }.getOrNull()
            ?.takeIf { it.size == FINANCE_SNAPSHOT_FIELD_COUNT }
            ?.let { values ->
                FinanceReportSnapshot(
                    period = period,
                    totalIncome = values[0].toLong(),
                    totalOutflow = values[1].toLong(),
                    netCashflow = values[2].toLong(),
                    freedomGap = values[3].toLong(),
                    passiveCoverageRatio = values[4].toFloat(),
                    wageDependenceRatio = values[5].toFloat(),
                    liabilityPressureRatio = values[6].toFloat(),
                    netWorth = values[7].toLong(),
                    defensiveCoveragePeriods = values[8].takeUnless(Double::isNaN)?.toFloat(),
                    assetYieldRatio = values[9].toFloat(),
                    recordedDays = 0,
                    defensiveCoverageUsesElapsedPeriod = false
                )
            }
    }

    fun evaluateFinanceLedgerHint(
        period: FinanceReportPeriod,
        incomeTotal: Long,
        expenseTotal: Long,
        debtTotal: Long,
        foodTotal: Long,
        btcTotal: Long,
        livingTotal: Long,
        learningTotal: Long,
        daysWithEntries: Int,
        netCashflow: Long,
        openingNetWorth: Long,
        closingNetWorth: Long
    ): Int? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeEvaluateFinanceLedgerHint(
                periodCode = period.nativeCode,
                incomeTotal = incomeTotal,
                expenseTotal = expenseTotal,
                debtTotal = debtTotal,
                foodTotal = foodTotal,
                btcTotal = btcTotal,
                livingTotal = livingTotal,
                learningTotal = learningTotal,
                daysWithEntries = daysWithEntries,
                netCashflow = netCashflow,
                openingNetWorth = openingNetWorth,
                closingNetWorth = closingNetWorth
            )
        }.getOrNull()
    }

    fun evaluateFinanceLedgerHintWithTargets(
        period: FinanceReportPeriod,
        incomeTotal: Long,
        expenseTotal: Long,
        debtTotal: Long,
        foodTotal: Long,
        btcTotal: Long,
        livingTotal: Long,
        learningTotal: Long,
        daysWithEntries: Int,
        netCashflow: Long,
        openingNetWorth: Long,
        closingNetWorth: Long,
        targetShares: FloatArray
    ): Int? {
        if (targetShares.isEmpty()) {
            return evaluateFinanceLedgerHint(
                period = period,
                incomeTotal = incomeTotal,
                expenseTotal = expenseTotal,
                debtTotal = debtTotal,
                foodTotal = foodTotal,
                btcTotal = btcTotal,
                livingTotal = livingTotal,
                learningTotal = learningTotal,
                daysWithEntries = daysWithEntries,
                netCashflow = netCashflow,
                openingNetWorth = openingNetWorth,
                closingNetWorth = closingNetWorth
            )
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeEvaluateFinanceLedgerHintWithTargets(
                periodCode = period.nativeCode,
                incomeTotal = incomeTotal,
                expenseTotal = expenseTotal,
                debtTotal = debtTotal,
                foodTotal = foodTotal,
                btcTotal = btcTotal,
                livingTotal = livingTotal,
                learningTotal = learningTotal,
                daysWithEntries = daysWithEntries,
                netCashflow = netCashflow,
                openingNetWorth = openingNetWorth,
                closingNetWorth = closingNetWorth,
                targetShares = targetShares
            )
        }.getOrNull()
    }

    fun aggregateFinanceLedgers(
        period: FinanceReportPeriod,
        referenceYear: Int,
        referenceMonth: Int,
        referenceDay: Int,
        ledgerDayCodes: IntArray,
        ledgerNoteFlags: IntArray,
        incomeDayCodes: IntArray,
        incomeKindCodes: IntArray,
        incomeAmounts: LongArray,
        expenseDayCodes: IntArray,
        expenseBucketCodes: IntArray,
        expenseAmounts: LongArray
    ): FinanceLedgerAggregate? {
        if (
            ledgerDayCodes.size != ledgerNoteFlags.size ||
            incomeDayCodes.size != incomeKindCodes.size ||
            incomeDayCodes.size != incomeAmounts.size ||
            expenseDayCodes.size != expenseBucketCodes.size ||
            expenseDayCodes.size != expenseAmounts.size
        ) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeAggregateFinanceLedgers(
                periodCode = period.nativeCode,
                referenceYear = referenceYear,
                referenceMonth = referenceMonth,
                referenceDay = referenceDay,
                ledgerDayCodes = ledgerDayCodes,
                ledgerNoteFlags = ledgerNoteFlags,
                incomeDayCodes = incomeDayCodes,
                incomeKindCodes = incomeKindCodes,
                incomeAmounts = incomeAmounts,
                expenseDayCodes = expenseDayCodes,
                expenseBucketCodes = expenseBucketCodes,
                expenseAmounts = expenseAmounts
            )
        }.getOrNull()
            ?.takeIf { it.size == FINANCE_LEDGER_AGGREGATE_FIELD_COUNT }
            ?.let(::financeLedgerAggregateFromNative)
    }

    fun aggregateFinanceDayLedger(
        incomeKindCodes: IntArray,
        incomeAmounts: LongArray,
        expenseBucketCodes: IntArray,
        expenseAmounts: LongArray,
        isConfirmed: Boolean
    ): FinanceLedgerAggregate? {
        if (incomeKindCodes.size != incomeAmounts.size || expenseBucketCodes.size != expenseAmounts.size) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeAggregateFinanceDayLedger(
                incomeKindCodes = incomeKindCodes,
                incomeAmounts = incomeAmounts,
                expenseBucketCodes = expenseBucketCodes,
                expenseAmounts = expenseAmounts,
                isConfirmed = isConfirmed
            )
        }.getOrNull()
            ?.takeIf { it.size == FINANCE_LEDGER_AGGREGATE_FIELD_COUNT }
            ?.let(::financeLedgerAggregateFromNative)
    }

    fun summarizeFinanceMonthSnapshot(
        assetKindCodes: IntArray,
        assetAmounts: LongArray,
        liabilityAmounts: LongArray
    ): FinanceMonthSnapshotSummary? {
        if (assetKindCodes.size != assetAmounts.size) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSummarizeFinanceMonthSnapshot(
                assetKindCodes = assetKindCodes,
                assetAmounts = assetAmounts,
                liabilityAmounts = liabilityAmounts
            )
        }.getOrNull()
            ?.takeIf { it.size == FINANCE_MONTH_SUMMARY_FIELD_COUNT }
            ?.let { values ->
                FinanceMonthSnapshotSummary(
                    assetTotal = values[0],
                    liabilityTotal = values[1],
                    cashReserveTotal = values[2],
                    productiveAssetTotal = values[3]
                )
            }
    }

    fun recentFinanceTemplateIndices(
        dayCodes: IntArray,
        kindCodes: IntArray,
        names: Array<String>,
        limit: Int
    ): IntArray? {
        if (dayCodes.size != kindCodes.size || dayCodes.size != names.size || limit <= 0) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeRecentFinanceTemplateIndices(
                dayCodes = dayCodes,
                kindCodes = kindCodes,
                names = names,
                limit = limit
            )
        }.getOrNull()
            ?.takeIf { values -> values.all { it in names.indices } }
    }

    fun financeMissingTemplateIndices(
        rowKindCodes: IntArray,
        rowNames: Array<String>,
        templateKindCodes: IntArray,
        templateNames: Array<String>
    ): IntArray? {
        if (
            rowKindCodes.size != rowNames.size ||
            templateKindCodes.size != templateNames.size
        ) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceMissingTemplateIndices(
                rowKindCodes = rowKindCodes,
                rowNames = rowNames,
                templateKindCodes = templateKindCodes,
                templateNames = templateNames
            )
        }.getOrNull()
            ?.takeIf { values -> values.all { it in templateNames.indices } }
    }

    fun appendMissingFinanceIncomeTemplatesJson(rowsJson: String, templatesJson: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeAppendMissingFinanceIncomeTemplatesJson(rowsJson, templatesJson)
        }.getOrNull()
    }

    fun appendMissingFinanceExpenseTemplatesJson(rowsJson: String, templatesJson: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeAppendMissingFinanceExpenseTemplatesJson(rowsJson, templatesJson)
        }.getOrNull()
    }

    fun appendMissingFinanceNamedAmountTemplatesJson(rowsJson: String, templatesJson: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeAppendMissingFinanceNamedAmountTemplatesJson(rowsJson, templatesJson)
        }.getOrNull()
    }

    fun financeRowEditJson(
        rowKindCode: Int,
        operationCode: Int,
        rowsJson: String,
        index: Int,
        entryJson: String
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceRowEditJson(
                rowKindCode = rowKindCode,
                operationCode = operationCode,
                rowsJson = rowsJson,
                index = index,
                entryJson = entryJson
            )
        }.getOrNull()
    }

    fun filterHistoryArchived(
        query: String,
        filterCategoryId: String?,
        filterSlotId: Int?,
        categoryIds: Array<String>,
        slotIds: IntArray,
        haystacks: Array<String>
    ): IntArray {
        if (!historyFilterInputsAreValid(categoryIds, slotIds.size, haystacks.size)) {
            return IntArray(0)
        }
        if (!nativeAvailable) {
            return filterHistoryArchivedFallback(
                query = query,
                filterCategoryId = filterCategoryId,
                filterSlotId = filterSlotId,
                categoryIds = categoryIds,
                slotIds = slotIds,
                haystacks = haystacks
            )
        }
        return runCatching {
            nativeFilterHistoryArchived(
                query = query,
                filterCategoryId = filterCategoryId.orEmpty(),
                filterSlotId = filterSlotId ?: -1,
                categoryIds = categoryIds,
                slotIds = slotIds,
                haystacks = haystacks
            )
        }.getOrElse {
            filterHistoryArchivedFallback(
                query = query,
                filterCategoryId = filterCategoryId,
                filterSlotId = filterSlotId,
                categoryIds = categoryIds,
                slotIds = slotIds,
                haystacks = haystacks
            )
        }
    }

    fun filterHistorySessions(
        query: String,
        filterCategoryId: String?,
        filterSlotId: Int?,
        categoryIds: Array<String>,
        slotIds: IntArray,
        endedAtEpochMillis: LongArray,
        durationMillis: LongArray,
        haystacks: Array<String>,
        dayStartEpochMillis: Long,
        nextDayStartEpochMillis: Long,
        weekWindowStartEpochMillis: Long
    ): HistorySessionFilterResult {
        if (
            !historyFilterInputsAreValid(
                categoryIds,
                slotIds.size,
                endedAtEpochMillis.size,
                durationMillis.size,
                haystacks.size
            )
        ) {
            return HistorySessionFilterResult(
                matchedIndices = IntArray(0),
                todayTotalMillis = 0L,
                weekTotalMillis = 0L
            )
        }
        if (!nativeAvailable) {
            return filterHistorySessionsFallback(
                query = query,
                filterCategoryId = filterCategoryId,
                filterSlotId = filterSlotId,
                categoryIds = categoryIds,
                slotIds = slotIds,
                endedAtEpochMillis = endedAtEpochMillis,
                durationMillis = durationMillis,
                haystacks = haystacks,
                dayStartEpochMillis = dayStartEpochMillis,
                nextDayStartEpochMillis = nextDayStartEpochMillis,
                weekWindowStartEpochMillis = weekWindowStartEpochMillis
            )
        }
        return runCatching {
            nativeFilterHistorySessions(
                query = query,
                filterCategoryId = filterCategoryId.orEmpty(),
                filterSlotId = filterSlotId ?: -1,
                categoryIds = categoryIds,
                slotIds = slotIds,
                endedAtEpochMillis = endedAtEpochMillis,
                durationMillis = durationMillis,
                haystacks = haystacks,
                dayStartEpochMillis = dayStartEpochMillis,
                nextDayStartEpochMillis = nextDayStartEpochMillis,
                weekWindowStartEpochMillis = weekWindowStartEpochMillis
            )
        }.getOrNull()
            ?.takeIf { it.size >= HISTORY_SESSION_SUMMARY_PREFIX_FIELD_COUNT }
            ?.let { values ->
                HistorySessionFilterResult(
                    matchedIndices = IntArray(values.size - HISTORY_SESSION_SUMMARY_PREFIX_FIELD_COUNT) { index ->
                        values[index + HISTORY_SESSION_SUMMARY_PREFIX_FIELD_COUNT].toInt()
                    },
                    todayTotalMillis = values[0],
                    weekTotalMillis = values[1]
                )
            }
            ?: filterHistorySessionsFallback(
                query = query,
                filterCategoryId = filterCategoryId,
                filterSlotId = filterSlotId,
                categoryIds = categoryIds,
                slotIds = slotIds,
                endedAtEpochMillis = endedAtEpochMillis,
                durationMillis = durationMillis,
                haystacks = haystacks,
                dayStartEpochMillis = dayStartEpochMillis,
                nextDayStartEpochMillis = nextDayStartEpochMillis,
                weekWindowStartEpochMillis = weekWindowStartEpochMillis
            )
    }

    @JvmStatic
    private external fun nativeStickyEnterCursor(action: Int, key: Int, flags: Int,
        unmodified: Boolean, composing: Boolean, start: Int, end: Int, length: Int): Int

    fun stickyEnterCursor(event: android.view.KeyEvent, composing: Boolean, start: Int, end: Int, length: Int): Int =
        if (!nativeAvailable) -1 else nativeStickyEnterCursor(event.action, event.keyCode, event.flags,
            event.hasNoModifiers(), composing, start, end, length)

    fun transformNoteContent(
        action: NoteTextAction,
        content: String,
        selectionStart: Int,
        selectionEnd: Int
    ): NoteTextEdit {
        val safeStart = selectionStart.coerceIn(0, content.length)
        val safeEnd = selectionEnd.coerceIn(0, content.length)
        val fallback = {
            NoteTextFormatter.apply(
                action = action,
                content = content,
                selectionStart = safeStart,
                selectionEnd = safeEnd
            )
        }

        // The JNI note formatter can abort the whole process on some Xiaomi/Android 16
        // builds when the selection sits inside multibyte CJK text. Use the Kotlin
        // implementation here so toolbar formatting stays functionally identical
        // without risking an uncatchable native crash.
        return fallback()
    }

    fun encryptNote(noteJson: String, password: String): Array<String>? {
        if (!nativeAvailable) return null
        return runCatching { nativeEncryptNote(noteJson, password) }
            .getOrNull()
            ?.takeIf { values ->
                values.size == 2 && values[0].isNotBlank() && values[1].isNotBlank()
            }
    }

    fun unlockNote(noteJson: String, password: String): Array<String>? {
        if (!nativeAvailable) return null
        return runCatching { nativeUnlockNote(noteJson, password) }
            .getOrNull()
            ?.takeIf { values ->
                values.size == 2 && values[0].isNotBlank() && values[1].isNotBlank()
            }
    }

    fun sealEncryptedNote(noteJson: String, sessionToken: String): String? {
        if (!nativeAvailable || sessionToken.isBlank()) return null
        return runCatching { nativeSealEncryptedNote(noteJson, sessionToken) }.getOrNull()
    }

    fun changeEncryptedNotePassword(
        noteJson: String,
        sessionToken: String,
        newPassword: String
    ): String? {
        if (!nativeAvailable || sessionToken.isBlank()) return null
        return runCatching {
            nativeChangeEncryptedNotePassword(noteJson, sessionToken, newPassword)
        }.getOrNull()
    }

    fun commitEncryptedNotePasswordChange(
        noteJson: String,
        sessionToken: String
    ): Boolean {
        if (!nativeAvailable || sessionToken.isBlank()) return false
        return runCatching {
            nativeCommitEncryptedNotePasswordChange(noteJson, sessionToken)
        }.getOrDefault(false)
    }

    fun abortEncryptedNotePasswordChange(
        noteJson: String,
        sessionToken: String
    ): Boolean {
        if (!nativeAvailable || sessionToken.isBlank()) return false
        return runCatching {
            nativeAbortEncryptedNotePasswordChange(noteJson, sessionToken)
        }.getOrDefault(false)
    }

    fun closeEncryptedNoteSession(sessionToken: String): Boolean {
        if (!nativeAvailable || sessionToken.isBlank()) return false
        return runCatching { nativeCloseEncryptedNoteSession(sessionToken) }.getOrDefault(false)
    }

    fun renderNoteDocumentHtml(payloadJson: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeRenderNoteDocumentHtml(payloadJson)
        }.getOrNull()
    }

    fun renderAndroidAiAnswerHtml(content: String, darkTheme: Boolean): String? {
        if (!nativeAvailable) return null
        return runCatching { nativeRenderAndroidAiAnswerHtml(content, darkTheme) }.getOrNull()
    }

    fun renderAndroidStickyNoteHtml(content: String, darkTheme: Boolean): String? {
        if (!nativeAvailable) return null
        return runCatching { nativeRenderAndroidStickyNoteHtml(content, darkTheme) }.getOrNull()
    }

    fun renderRichTextBody(
        content: String,
        markdownEnabled: Boolean
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeRenderRichTextBody(content, markdownEnabled)
        }.getOrNull()
    }

    fun sanitizeRichTextHtml(content: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSanitizeRichTextHtml(content)
        }.getOrNull()
    }

    fun sanitizeFinanceProfileJson(profileJson: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSanitizeFinanceProfileJson(profileJson)
        }.getOrNull()
    }

    fun decodeFinanceBackupProfileJson(backupJson: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDecodeFinanceBackupProfileJson(backupJson)
        }.getOrNull()
    }

    fun encodeFinanceBackupJson(
        profileJson: String,
        appVersionName: String,
        exportedAtEpochMillis: Long
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeEncodeFinanceBackupJson(profileJson, appVersionName, exportedAtEpochMillis)
        }.getOrNull()
    }

    fun buildFinanceTrendSnapshot(
        profileJson: String,
        period: FinanceReportPeriod,
        referenceYear: Int,
        referenceMonth: Int,
        referenceDay: Int
    ): NativeFinanceTrendSnapshot? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeBuildFinanceTrendSnapshot(
                profileJson = profileJson,
                periodCode = period.nativeCode,
                referenceYear = referenceYear,
                referenceMonth = referenceMonth,
                referenceDay = referenceDay
            )
        }.getOrNull()
            ?.takeIf { it.size == FINANCE_TREND_FIELD_COUNT }
            ?.let { values ->
                NativeFinanceTrendSnapshot(
                    incomeDelta = values[0].toLong(),
                    outflowDelta = values[1].toLong(),
                    netCashflowDelta = values[2].toLong(),
                    netWorthDelta = values[3].toLong(),
                    currentRecordedDays = values[4].toInt(),
                    previousRecordedDays = values[5].toInt(),
                    mostOffTargetBucketCode = values[6].toInt(),
                    mostOffTargetRatioDelta = values[7].toFloat(),
                    cashflowComparisonAvailable = values[8] != 0.0,
                    netWorthComparisonAvailable = values[9] != 0.0
                )
            }
    }

    fun buildFinanceHealthScore(
        profileJson: String,
        period: FinanceReportPeriod,
        referenceYear: Int,
        referenceMonth: Int,
        referenceDay: Int
    ): NativeFinanceHealthScore? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeBuildFinanceHealthScore(
                profileJson = profileJson,
                periodCode = period.nativeCode,
                referenceYear = referenceYear,
                referenceMonth = referenceMonth,
                referenceDay = referenceDay
            )
        }.getOrNull()
            ?.takeIf { it.size == FINANCE_HEALTH_SCORE_FIELD_COUNT }
            ?.let { values ->
                NativeFinanceHealthScore(
                    score = values[0].toInt().coerceIn(0, 99),
                    riskLevelCode = values[1].toInt(),
                    cashflowScore = values[2].toFloat().coerceIn(0f, 1f),
                    defensiveScore = values[3].toFloat().coerceIn(0f, 1f),
                    liabilityScore = values[4].toFloat().coerceIn(0f, 1f),
                    passiveScore = values[5].toFloat().coerceIn(0f, 1f),
                    wageScore = values[6].toFloat().coerceIn(0f, 1f),
                    recordScore = values[7].toFloat().coerceIn(0f, 1f),
                    disciplineScore = values[8].toFloat().coerceIn(0f, 1f),
                    momentumScore = values[9].toFloat().coerceIn(0f, 1f),
                    warningCount = values[10].toInt().coerceAtLeast(0)
                )
            }
    }

    fun buildFinanceRiskCockpitJson(
        profileJson: String,
        period: FinanceReportPeriod,
        referenceYear: Int,
        referenceMonth: Int,
        referenceDay: Int
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeBuildFinanceRiskCockpitJson(
                profileJson = profileJson,
                periodCode = period.nativeCode,
                referenceYear = referenceYear,
                referenceMonth = referenceMonth,
                referenceDay = referenceDay
            )
        }.getOrNull()
    }

    fun prepareLegalScan(
        appDataJson: String,
        workspaceId: String,
        capturedAt: Long,
        unlockedNotesJson: String,
        attachmentsJson: String
    ): String? = if (nativeAvailable) runCatching {
        nativePrepareLegalScan(appDataJson, workspaceId, capturedAt, unlockedNotesJson, attachmentsJson)
    }.getOrNull() else null

    fun legalScanEvidenceIndexJson(scanId: String): String? =
        if (nativeAvailable) runCatching { nativeLegalScanEvidenceIndexJson(scanId) }.getOrNull() else null

    fun legalScanEvidenceJson(scanId: String, evidenceId: String): String? =
        if (nativeAvailable) runCatching { nativeLegalScanEvidenceJson(scanId, evidenceId) }.getOrNull() else null

    fun runLegalScan(scanId: String, apiKey: String, baseUrl: String, model: String): String? =
        if (nativeAvailable) runCatching {
            nativeRunLegalScan(scanId, apiKey, baseUrl, model)
        }.getOrNull() else null

    fun testAiConnection(apiKey: String, baseUrl: String, model: String): String? =
        if (nativeAvailable) runCatching {
            nativeTestAiConnection(apiKey, baseUrl, model)
        }.getOrNull() else null

    fun cancelLegalScan(scanId: String) {
        if (nativeAvailable) runCatching { nativeCancelLegalScan(scanId) }
    }

    fun closeLegalScan(scanId: String) {
        if (nativeAvailable) runCatching { nativeCloseLegalScan(scanId) }
    }
    fun buildAndroidFinanceRiskV2Json(
        profileJson: String,
        receiptsJson: String,
        year: Int,
        month: Int,
        day: Int
    ): String? = if (nativeAvailable) runCatching {
        nativeBuildAndroidFinanceRiskV2Json(profileJson, receiptsJson, year, month, day)
    }.getOrNull() else null

    fun buildAndroidFinanceReviewFingerprintsJson(
        profileJson: String,
        monthKey: String
    ): String? = if (nativeAvailable) runCatching {
        nativeBuildAndroidFinanceReviewFingerprintsJson(profileJson, monthKey)
    }.getOrNull() else null
    fun buildFinanceAlertPlan(
        profileJson: String,
        period: FinanceReportPeriod,
        referenceYear: Int,
        referenceMonth: Int,
        referenceDay: Int
    ): List<NativeFinanceAlertPlanItem>? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeBuildFinanceAlertPlan(
                profileJson = profileJson,
                periodCode = period.nativeCode,
                referenceYear = referenceYear,
                referenceMonth = referenceMonth,
                referenceDay = referenceDay
            )
        }.getOrNull()
            ?.takeIf { it.size % FINANCE_ALERT_PLAN_FIELD_COUNT == 0 }
            ?.let { values ->
                values.asList()
                    .chunked(FINANCE_ALERT_PLAN_FIELD_COUNT)
                    .map { fields ->
                        NativeFinanceAlertPlanItem(
                            kindCode = fields[0],
                            bucketCode = fields[1],
                            drift = fields[2].toFloat() / 1_000_000f
                        )
                    }
            }
    }

    fun buildFinanceAlertRenderArgs(
        profileJson: String,
        period: FinanceReportPeriod,
        referenceYear: Int,
        referenceMonth: Int,
        referenceDay: Int
    ): List<NativeFinanceAlertRenderArgs>? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeBuildFinanceAlertRenderArgs(
                profileJson = profileJson,
                periodCode = period.nativeCode,
                referenceYear = referenceYear,
                referenceMonth = referenceMonth,
                referenceDay = referenceDay
            )
        }.getOrNull()
            ?.takeIf { values -> values.size % FINANCE_ALERT_RENDER_ARG_FIELD_COUNT == 0 }
            ?.asList()
            ?.chunked(FINANCE_ALERT_RENDER_ARG_FIELD_COUNT)
            ?.mapNotNull { chunk ->
                val kindCode = chunk[0].toIntOrNull() ?: return@mapNotNull null
                val bucketCode = chunk[1].toIntOrNull() ?: return@mapNotNull null
                val drift = (chunk[2].toIntOrNull() ?: return@mapNotNull null) / 1_000_000f
                val recordedDays = chunk[9].toIntOrNull() ?: return@mapNotNull null
                NativeFinanceAlertRenderArgs(
                    kindCode = kindCode,
                    bucketCode = bucketCode,
                    drift = drift,
                    direction = chunk[3],
                    actualPercent = chunk[4],
                    targetPercent = chunk[5],
                    bucketLabel = chunk[6],
                    scopeLabel = chunk[7],
                    coverageUnitLabel = chunk[8],
                    recordedDays = recordedDays
                )
            }
            ?.takeIf { it.isNotEmpty() }
    }

    fun financeNarrativeCode(
        hasEntries: Boolean,
        passiveCoverageRatio: Float,
        totalOutflow: Long,
        assetYieldRatio: Float,
        liabilityPressureRatio: Float,
        freedomGap: Long
    ): Int? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceNarrativeCode(
                hasEntries = hasEntries,
                passiveCoverageRatio = passiveCoverageRatio,
                totalOutflow = totalOutflow,
                assetYieldRatio = assetYieldRatio,
                liabilityPressureRatio = liabilityPressureRatio,
                freedomGap = freedomGap
            )
        }.getOrNull()
            ?.takeIf { it in 0..5 }
    }

    fun buildDetailedFinanceSnapshot(
        profileJson: String,
        referenceYear: Int,
        referenceMonth: Int
    ): FinanceSnapshot? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeBuildDetailedFinanceSnapshot(
                profileJson = profileJson,
                referenceYear = referenceYear,
                referenceMonth = referenceMonth
            )
        }.getOrNull()
            ?.takeIf { it.size == FINANCE_SNAPSHOT_FIELD_COUNT }
            ?.let { values ->
                FinanceSnapshot(
                    totalIncomeMonthly = values[0].toLong(),
                    totalOutflowMonthly = values[1].toLong(),
                    netCashflowMonthly = values[2].toLong(),
                    freedomGapMonthly = values[3].toLong(),
                    passiveCoverageRatio = values[4].toFloat(),
                    wageDependenceRatio = values[5].toFloat(),
                    liabilityPressureRatio = values[6].toFloat(),
                    netWorth = values[7].toLong(),
                    defensiveMonths = values[8].takeUnless(Double::isNaN)?.toFloat(),
                    assetYieldRatio = values[9].toFloat()
                )
            }
    }

    fun buildDetailedFinanceReportSnapshot(
        profileJson: String,
        period: FinanceReportPeriod,
        referenceYear: Int,
        referenceMonth: Int,
        referenceDay: Int
    ): FinanceReportSnapshot? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeBuildDetailedFinanceReportSnapshot(
                profileJson = profileJson,
                periodCode = period.nativeCode,
                referenceYear = referenceYear,
                referenceMonth = referenceMonth,
                referenceDay = referenceDay
            )
        }.getOrNull()
            ?.takeIf { it.size == FINANCE_DETAIL_REPORT_FIELD_COUNT }
            ?.let { values ->
                FinanceReportSnapshot(
                    period = period,
                    totalIncome = values[0].toLong(),
                    totalOutflow = values[1].toLong(),
                    netCashflow = values[2].toLong(),
                    freedomGap = values[3].toLong(),
                    passiveCoverageRatio = values[4].toFloat(),
                    wageDependenceRatio = values[5].toFloat(),
                    liabilityPressureRatio = values[6].toFloat(),
                    netWorth = values[7].toLong(),
                    defensiveCoveragePeriods = values[8].takeUnless(Double::isNaN)?.toFloat(),
                    assetYieldRatio = values[9].toFloat(),
                    recordedDays = values[10].toInt(),
                    defensiveCoverageUsesElapsedPeriod = true
                )
            }
    }

    fun yearNetWorthSummary(profileJson: String, year: Int, throughMonth: Int): LongArray? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeYearNetWorthSummary(profileJson, year, throughMonth)
        }.getOrNull()
            ?.takeIf { it.size == 5 }
    }

    fun latestSnapshotMonthKeyUpTo(profileJson: String, referenceMonthKey: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeLatestSnapshotMonthKeyUpTo(profileJson, referenceMonthKey)
        }.getOrNull()
            ?.takeIf(String::isNotEmpty)
    }

    fun previousRecordedDayKey(profileJson: String, beforeDayKey: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativePreviousRecordedDayKey(profileJson, beforeDayKey)
        }.getOrNull()
            ?.takeIf(String::isNotEmpty)
    }

    fun previousRecordedMonthKey(profileJson: String, beforeMonthKey: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativePreviousRecordedMonthKey(profileJson, beforeMonthKey)
        }.getOrNull()
            ?.takeIf(String::isNotEmpty)
    }

    fun financeProfileSummaryFlags(profileJson: String): IntArray? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceProfileSummaryFlags(profileJson)
        }.getOrNull()
            ?.takeIf { it.size == FINANCE_PROFILE_SUMMARY_FIELD_COUNT }
    }

    fun aggregateFinanceProfileLedgers(
        profileJson: String,
        period: FinanceReportPeriod,
        referenceYear: Int,
        referenceMonth: Int,
        referenceDay: Int
    ): FinanceLedgerAggregate? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeAggregateFinanceProfileLedgers(
                profileJson = profileJson,
                periodCode = period.nativeCode,
                referenceYear = referenceYear,
                referenceMonth = referenceMonth,
                referenceDay = referenceDay
            )
        }.getOrNull()
            ?.takeIf { it.size == FINANCE_LEDGER_AGGREGATE_FIELD_COUNT }
            ?.let(::financeLedgerAggregateFromNative)
    }

    fun upsertFinanceDayLedgerJson(profileJson: String, dayKey: String, ledgerJson: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeUpsertFinanceDayLedgerJson(
                profileJson = profileJson,
                dayKey = dayKey,
                ledgerJson = ledgerJson
            )
        }.getOrNull()
    }

    fun upsertFinanceMonthSnapshotJson(profileJson: String, monthKey: String, snapshotJson: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeUpsertFinanceMonthSnapshotJson(
                profileJson = profileJson,
                monthKey = monthKey,
                snapshotJson = snapshotJson
            )
        }.getOrNull()
    }

    fun financeDayLedgerOrDefaultJson(profileJson: String, dayKey: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceDayLedgerOrDefaultJson(
                profileJson = profileJson,
                dayKey = dayKey
            )
        }.getOrNull()
    }

    fun financeMonthSnapshotOrDefaultJson(profileJson: String, monthKey: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceMonthSnapshotOrDefaultJson(
                profileJson = profileJson,
                monthKey = monthKey
            )
        }.getOrNull()
    }

    fun sanitizeFinanceSettingsJson(settingsJson: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSanitizeFinanceSettingsJson(settingsJson)
        }.getOrNull()
    }

    fun financeSettingsConfigForJson(settingsJson: String, bucketCode: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceSettingsConfigForJson(settingsJson, bucketCode)
        }.getOrNull()
    }

    fun replaceFinanceExpenseCategoryConfigJson(
        settingsJson: String,
        bucketCode: Int,
        configJson: String
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeReplaceFinanceExpenseCategoryConfigJson(
                settingsJson = settingsJson,
                bucketCode = bucketCode,
                configJson = configJson
            )
        }.getOrNull()
    }

    fun sanitizeFinanceExpenseCategoryConfigJson(configJson: String, fallbackBucketCode: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSanitizeFinanceExpenseCategoryConfigJson(configJson, fallbackBucketCode)
        }.getOrNull()
    }

    fun defaultFinanceExpenseCategoryConfigsJson(): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDefaultFinanceExpenseCategoryConfigsJson()
        }.getOrNull()
    }

    fun defaultFinanceExpenseCategoryConfigJson(bucketCode: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDefaultFinanceExpenseCategoryConfigJson(bucketCode)
        }.getOrNull()
    }

    fun defaultFinanceExpenseEntriesJson(): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDefaultFinanceExpenseEntriesJson()
        }.getOrNull()
    }

    fun defaultFinanceIncomeEntriesJson(): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDefaultFinanceIncomeEntriesJson()
        }.getOrNull()
    }

    fun defaultFinanceAssetEntriesJson(): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDefaultFinanceAssetEntriesJson()
        }.getOrNull()
    }

    fun defaultFinanceLiabilityEntriesJson(): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDefaultFinanceLiabilityEntriesJson()
        }.getOrNull()
    }

    fun sanitizeAppDataJson(appDataJson: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSanitizeAppDataJson(appDataJson, now)
        }.getOrNull()
    }

    fun mergeSyncAppDataJson(
        accountAppDataJson: String,
        localAppDataJson: String,
        now: Long
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeMergeSyncAppDataJson(
                accountAppDataJson = accountAppDataJson,
                localAppDataJson = localAppDataJson,
                now = now
            )
        }.getOrNull()
    }

    fun registerSyncAccount(
        serverUrl: String,
        email: String,
        password: String,
        deviceName: String
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeRegisterSyncAccount(
                serverUrl = serverUrl,
                email = email,
                password = password,
                deviceName = deviceName
            )
        }.getOrNull()
    }

    fun loginSyncAccount(
        serverUrl: String,
        email: String,
        password: String,
        deviceName: String
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeLoginSyncAccount(
                serverUrl = serverUrl,
                email = email,
                password = password,
                deviceName = deviceName
            )
        }.getOrNull()
    }

    fun syncAppData(
        serverUrl: String,
        token: String,
        serverInstanceId: String,
        accountNamespace: String,
        workspaceId: String,
        workspaceProof: String,
        appDataJson: String,
        clientUpdatedAtEpochMillis: Long,
        acknowledgedGeneration: Long,
        restoreReceipt: String,
        deviceName: String
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSyncAppData(
                serverUrl = serverUrl,
                token = token,
                serverInstanceId = serverInstanceId,
                accountNamespace = accountNamespace,
                workspaceId = workspaceId,
                workspaceProof = workspaceProof,
                appDataJson = appDataJson,
                clientUpdatedAtEpochMillis = clientUpdatedAtEpochMillis,
                acknowledgedGeneration = acknowledgedGeneration,
                restoreReceipt = restoreReceipt,
                deviceName = deviceName
            )
        }.getOrNull()
    }

    fun uploadLocalAppData(
        serverUrl: String,
        token: String,
        serverInstanceId: String,
        accountNamespace: String,
        workspaceId: String,
        workspaceProof: String,
        appDataJson: String,
        clientUpdatedAtEpochMillis: Long,
        acknowledgedGeneration: Long,
        restoreReceipt: String,
        deviceName: String
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeUploadLocalAppData(
                serverUrl = serverUrl,
                token = token,
                serverInstanceId = serverInstanceId,
                accountNamespace = accountNamespace,
                workspaceId = workspaceId,
                workspaceProof = workspaceProof,
                appDataJson = appDataJson,
                clientUpdatedAtEpochMillis = clientUpdatedAtEpochMillis,
                acknowledgedGeneration = acknowledgedGeneration,
                restoreReceipt = restoreReceipt,
                deviceName = deviceName
            )
        }.getOrNull()
    }

    fun downloadAccountAppData(
        serverUrl: String,
        token: String,
        serverInstanceId: String,
        accountNamespace: String,
        workspaceId: String,
        workspaceProof: String,
        appDataJson: String,
        clientUpdatedAtEpochMillis: Long,
        acknowledgedGeneration: Long,
        restoreReceipt: String,
        deviceName: String
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDownloadAccountAppData(
                serverUrl = serverUrl,
                token = token,
                serverInstanceId = serverInstanceId,
                accountNamespace = accountNamespace,
                workspaceId = workspaceId,
                workspaceProof = workspaceProof,
                appDataJson = appDataJson,
                clientUpdatedAtEpochMillis = clientUpdatedAtEpochMillis,
                acknowledgedGeneration = acknowledgedGeneration,
                restoreReceipt = restoreReceipt,
                deviceName = deviceName
            )
        }.getOrNull()
    }

    fun completeNoteWithAi(
        apiKey: String,
        baseUrl: String,
        model: String,
        title: String,
        content: String,
        userInstruction: String
    ): Array<String>? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeCompleteNoteWithAi(
                apiKey = apiKey,
                baseUrl = baseUrl,
                model = model,
                title = title,
                content = content,
                userInstruction = userInstruction
            )
        }.getOrNull()
            ?.takeIf { it.size >= 3 }
    }

    fun rankKnowledgeSources(
        query: String,
        titles: Array<String>,
        bodies: Array<String>,
        folders: Array<String>
    ): IntArray {
        val sourceCount = minOf(titles.size, bodies.size)
        if (sourceCount == 0) {
            return IntArray(0)
        }
        if (!nativeAvailable) {
            return fallbackRankKnowledgeSources(query, titles, bodies, folders)
        }
        return runCatching {
            nativeRankKnowledgeSources(query, titles, bodies, folders)
        }.getOrElse {
            fallbackRankKnowledgeSources(query, titles, bodies, folders)
        }
    }

    fun completeKnowledgeWithAi(
        apiKey: String,
        baseUrl: String,
        model: String,
        question: String,
        sourceTitles: Array<String>,
        sourceFolders: Array<String>,
        sourceExcerpts: Array<String>
    ): Array<String>? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeCompleteKnowledgeWithAi(
                apiKey = apiKey,
                baseUrl = baseUrl,
                model = model,
                question = question,
                sourceTitles = sourceTitles,
                sourceFolders = sourceFolders,
                sourceExcerpts = sourceExcerpts
            )
        }.getOrNull()
            ?.takeIf { it.size >= 3 }
    }

    fun completeAndroidAiQuery(
        apiKey: String,
        baseUrl: String,
        model: String,
        mode: String,
        question: String,
        sourceTitles: Array<String>,
        sourceFolders: Array<String>,
        sourceExcerpts: Array<String>
    ): Array<String>? {
        if (!nativeAvailable) return null
        return runCatching {
            nativeCompleteAndroidAiQuery(apiKey, baseUrl, model, mode, question,
                sourceTitles, sourceFolders, sourceExcerpts)
        }.getOrNull()?.takeIf { it.size >= 3 }
    }

    fun runAndroidKnowledgeAgent(
        apiKey: String,
        baseUrl: String,
        model: String,
        scopeJson: String,
        taskId: String
    ): String? {
        if (!nativeAvailable) return null
        return runCatching { nativeRunAndroidKnowledgeAgent(apiKey, baseUrl, model, scopeJson, taskId) }.getOrNull()
    }

    fun androidKnowledgeAgentProgress(taskId: String): String? {
        if (!nativeAvailable || taskId.isBlank()) return null
        return runCatching { nativeAndroidKnowledgeAgentProgress(taskId) }.getOrNull()
    }

    fun finishAndroidKnowledgeAgent(taskId: String) {
        if (!nativeAvailable || taskId.isBlank()) return
        runCatching { nativeFinishAndroidKnowledgeAgent(taskId) }
    }

    fun cancelAndroidKnowledgeAgent(taskId: String): Boolean {
        if (!nativeAvailable) return false
        return runCatching { nativeCancelAndroidKnowledgeAgent(taskId) }.getOrNull() == true
    }

    fun selectPersistedAppDataJson(primaryJson: String?, backupJson: String?, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSelectPersistedAppDataJson(
                primaryJson = primaryJson.orEmpty(),
                backupJson = backupJson.orEmpty(),
                now = now
            )
        }.getOrNull()
    }

    fun deleteSessionAppDataJson(appDataJson: String, sessionId: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDeleteSessionAppDataJson(
                appDataJson = appDataJson,
                sessionId = sessionId,
                now = now
            )
        }.getOrNull()
    }

    fun deleteArchivedTaskAppDataJson(appDataJson: String, archivedTaskId: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDeleteArchivedTaskAppDataJson(
                appDataJson = appDataJson,
                archivedTaskId = archivedTaskId,
                now = now
            )
        }.getOrNull()
    }

    fun upsertNoteAppDataJson(
        appDataJson: String,
        noteJson: String,
        now: Long
    ): NativeNoteUpsertResult {
        if (!nativeAvailable) {
            return NativeNoteUpsertResult.Unavailable
        }
        val payload = runCatching {
            nativeUpsertNoteAppDataJson(appDataJson, noteJson, now)
        }.getOrElse { throwable ->
            return NativeNoteUpsertResult.ContractFailure(
                "${throwable::class.java.simpleName}: ${throwable.message.orEmpty()}"
            )
        } ?: return NativeNoteUpsertResult.ContractFailure("Native upsert returned null.")
        return when {
            payload.size == 2 && payload[0] == "applied" && payload[1].isNotBlank() ->
                NativeNoteUpsertResult.Applied(payload[1])
            payload.size == 2 && payload[0] == "rejected" && payload[1].isNotBlank() ->
                NativeNoteUpsertResult.Rejected(payload[1])
            else -> NativeNoteUpsertResult.ContractFailure(
                "Native upsert returned an invalid typed result."
            )
        }
    }

    fun createNoteVersionAppDataJson(
        appDataJson: String,
        noteJson: String,
        sourceVersionId: String,
        expectedLatestVersionId: String,
        newVersionId: String,
        now: Long
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeCreateNoteVersionAppDataJson(
                appDataJson,
                noteJson,
                sourceVersionId,
                expectedLatestVersionId,
                newVersionId,
                now
            )
        }.getOrNull()
    }

    fun historyDeletionSummary(appDataJson: String, sessionId: String, archivedTaskId: String, now: Long): LongArray? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeHistoryDeletionSummary(
                appDataJson = appDataJson,
                sessionId = sessionId,
                archivedTaskId = archivedTaskId,
                now = now
            )
        }.getOrNull()
            ?.takeIf { it.size == 6 }
    }

    fun updateSlotTitleAppDataJson(appDataJson: String, slotId: Int, title: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeUpdateSlotTitleAppDataJson(appDataJson, slotId, title, now)
        }.getOrNull()
    }

    fun updateSlotNoteAppDataJson(appDataJson: String, slotId: Int, note: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeUpdateSlotNoteAppDataJson(appDataJson, slotId, note, now)
        }.getOrNull()
    }

    fun setSlotCategoryAppDataJson(appDataJson: String, slotId: Int, categoryId: String?, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSetSlotCategoryAppDataJson(appDataJson, slotId, categoryId.orEmpty(), now)
        }.getOrNull()
    }

    fun setSlotOrderAppDataJson(appDataJson: String, slotOrder: IntArray, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSetSlotOrderAppDataJson(appDataJson, slotOrder, now)
        }.getOrNull()
    }

    fun addCategoryAndAssignAppDataJson(
        appDataJson: String,
        slotId: Int?,
        categoryId: String,
        name: String,
        now: Long
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeAddCategoryAndAssignAppDataJson(
                appDataJson = appDataJson,
                slotId = slotId ?: -1,
                categoryId = categoryId,
                name = name,
                now = now
            )
        }.getOrNull()
    }

    fun startSlotAppDataJson(appDataJson: String, slotId: Int, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeStartSlotAppDataJson(appDataJson, slotId, now)
        }.getOrNull()
    }

    fun pauseSlotsAppDataJson(appDataJson: String, slotIds: IntArray, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativePauseSlotsAppDataJson(appDataJson, slotIds, now)
        }.getOrNull()
    }

    fun resetSlotAppDataJson(appDataJson: String, slotId: Int, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeResetSlotAppDataJson(appDataJson, slotId, now)
        }.getOrNull()
    }

    fun createNoteFolderAppDataJson(appDataJson: String, folderId: String, name: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeCreateNoteFolderAppDataJson(
                appDataJson = appDataJson,
                folderId = folderId,
                name = name,
                now = now
            )
        }.getOrNull()
    }

    fun renameNoteFolderAppDataJson(appDataJson: String, folderId: String, name: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeRenameNoteFolderAppDataJson(appDataJson, folderId, name, now)
        }.getOrNull()
    }

    fun deleteNoteFolderAppDataJson(appDataJson: String, folderId: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDeleteNoteFolderAppDataJson(appDataJson, folderId, now)
        }.getOrNull()
    }

    fun setSelectedNoteFolderAppDataJson(appDataJson: String, folderId: String?, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSetSelectedNoteFolderAppDataJson(appDataJson, folderId.orEmpty(), now)
        }.getOrNull()
    }

    fun setNoteSortModeAppDataJson(appDataJson: String, sortModeCode: Int, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSetNoteSortModeAppDataJson(appDataJson, sortModeCode, now)
        }.getOrNull()
    }

    fun moveNoteToFolderAppDataJson(appDataJson: String, noteId: String, folderId: String?, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeMoveNoteToFolderAppDataJson(appDataJson, noteId, folderId.orEmpty(), now)
        }.getOrNull()
    }

    fun restoreNoteAppDataJson(appDataJson: String, noteId: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeRestoreNoteAppDataJson(appDataJson, noteId, now)
        }.getOrNull()
    }

    fun deleteNoteAppDataJson(appDataJson: String, noteId: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDeleteNoteAppDataJson(appDataJson, noteId, now)
        }.getOrNull()
    }

    fun setNotePinnedAppDataJson(appDataJson: String, noteId: String, pinned: Boolean, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSetNotePinnedAppDataJson(appDataJson, noteId, pinned, now)
        }.getOrNull()
    }

    fun captureNoteRevisionAppDataJson(appDataJson: String, noteId: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeCaptureNoteRevisionAppDataJson(appDataJson, noteId, now)
        }.getOrNull()
    }

    fun restoreNoteRevisionAppDataJson(
        appDataJson: String,
        noteId: String,
        revisionId: String,
        now: Long
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeRestoreNoteRevisionAppDataJson(appDataJson, noteId, revisionId, now)
        }.getOrNull()
    }

    fun deleteNotePermanentlyAppDataJson(appDataJson: String, noteId: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDeleteNotePermanentlyAppDataJson(appDataJson, noteId, now)
        }.getOrNull()
    }

    fun emptyNoteTrashAppDataJson(appDataJson: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeEmptyNoteTrashAppDataJson(appDataJson, now)
        }.getOrNull()
    }

    fun setThemeModeAppDataJson(appDataJson: String, themeModeCode: Int, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSetThemeModeAppDataJson(appDataJson, themeModeCode, now)
        }.getOrNull()
    }

    fun resolveThemeTokens(preferenceCode: Int, systemIsDark: Boolean): LongArray? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeResolveThemeTokens(preferenceCode, systemIsDark)
        }.getOrNull()?.takeIf { it.size == THEME_TOKEN_FIELD_COUNT }
    }

    fun noteFolderCounts(appDataJson: String): Map<String, Int>? {
        if (!nativeAvailable) {
            return null
        }
        val values = runCatching {
            nativeNoteFolderCountPairs(appDataJson)
        }.getOrNull() ?: return null
        if (values.size % 2 != 0) {
            return null
        }
        return buildMap {
            values.asList()
                .chunked(2)
                .forEach { pair ->
                    val folderId = pair[0]
                    val count = pair[1].toIntOrNull() ?: return null
                    if (folderId.isNotBlank() && count > 0) {
                        put(folderId, count)
                    }
            }
        }
    }

    fun noteVisibilityIndices(appDataJson: String, deleted: Boolean): IntArray? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeNoteVisibilityIndices(appDataJson, deleted)
        }.getOrNull()
            ?.takeIf { indices -> indices.all { it >= 0 } }
    }

    fun isNoteBlankDraftJson(noteJson: String, now: Long): Boolean? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeIsNoteBlankDraftJson(noteJson, now)
        }.getOrNull()
    }

    fun updateFinanceProfileAppDataJson(appDataJson: String, profileJson: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeUpdateFinanceProfileAppDataJson(appDataJson, profileJson, now)
        }.getOrNull()
    }

    fun mergeFinanceProfileAppDataJson(appDataJson: String, profileJson: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeMergeFinanceProfileAppDataJson(appDataJson, profileJson, now)
        }.getOrNull()
    }

    fun archiveSlotAppDataJson(appDataJson: String, slotId: Int, archivedTaskId: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeArchiveSlotAppDataJson(
                appDataJson = appDataJson,
                slotId = slotId,
                archivedTaskId = archivedTaskId,
                now = now
            )
        }.getOrNull()
    }

    fun restoreArchivedTaskAppDataJson(appDataJson: String, archivedTaskId: String, now: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeRestoreArchivedTaskAppDataJson(
                appDataJson = appDataJson,
                archivedTaskId = archivedTaskId,
                now = now
            )
        }.getOrNull()
    }

    fun importNoteImageAttachmentAppDataJson(
        appDataJson: String,
        noteId: String,
        attachmentJson: String,
        now: Long
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeImportNoteImageAttachmentAppDataJson(
                appDataJson = appDataJson,
                noteId = noteId,
                attachmentJson = attachmentJson,
                now = now
            )
        }.getOrNull()
    }

    fun deleteNoteAttachmentAppDataJson(
        appDataJson: String,
        noteId: String,
        attachmentId: String,
        now: Long
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDeleteNoteAttachmentAppDataJson(
                appDataJson = appDataJson,
                noteId = noteId,
                attachmentId = attachmentId,
                now = now
            )
        }.getOrNull()
    }

    fun noteImageImportPolicy(noteExists: Boolean, noteDeleted: Boolean, attachmentCount: Int, maxAttachmentCount: Int): Int? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeNoteImageImportPolicy(
                noteExists = noteExists,
                noteDeleted = noteDeleted,
                attachmentCount = attachmentCount,
                maxAttachmentCount = maxAttachmentCount
            )
        }.getOrNull()
            ?.takeIf { it in 0..2 }
    }

    fun shouldDeleteUnattachedImportedNoteImage(imported: Boolean, attached: Boolean): Boolean? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeShouldDeleteUnattachedImportedNoteImage(imported = imported, attached = attached)
        }.getOrNull()
    }

    fun repositoryPersistPlanFlags(stateFileExists: Boolean, backupFileExists: Boolean): Int? {
        if (!nativeAvailable) {
            return null
        }
        val validMask = REPOSITORY_PERSIST_PLAN_COPY_STATE_TO_BACKUP or
            REPOSITORY_PERSIST_PLAN_WRITE_BACKUP_FROM_ENCODED or
            REPOSITORY_PERSIST_PLAN_ENSURE_BACKUP_AFTER_STATE
        return runCatching {
            nativeRepositoryPersistPlanFlags(
                stateFileExists = stateFileExists,
                backupFileExists = backupFileExists
            )
        }.getOrNull()
            ?.takeIf { flags -> flags and validMask == flags }
    }

    fun deriveSmartNoteDigest(
        title: String,
        content: String,
        attachmentCount: Int
    ): SmartNoteDigest {
        val safeAttachmentCount = attachmentCount.coerceAtLeast(0)
        if (!nativeAvailable) {
            return deriveSmartNoteDigestFallback(
                title = title,
                content = content,
                attachmentCount = safeAttachmentCount
            )
        }
        return runCatching {
            nativeDeriveSmartNoteDigest(
                title = title,
                content = content,
                attachmentCount = safeAttachmentCount
            )
        }.getOrNull()
            ?.takeIf { it.size == SMART_NOTE_DIGEST_FIELD_COUNT }
            ?.let { values ->
                SmartNoteDigest(
                    title = values[0],
                    preview = values[1]
                )
            }
            ?: deriveSmartNoteDigestFallback(
                title = title,
                content = content,
                attachmentCount = safeAttachmentCount
            )
    }

    fun buildNoteDocumentTextDigest(
        richTextEnabled: Boolean,
        richTextPlainText: String,
        blockTypeCodes: IntArray,
        blockTexts: Array<String>,
        blockCaptions: Array<String>,
        blockContactNames: Array<String>,
        blockContactOrganizations: Array<String>,
        blockFirstContactPhoneNumbers: Array<String>,
        blockContactPhoneSearchTexts: Array<String>,
        blockCallContactNames: Array<String>,
        blockCallPhoneNumbers: Array<String>,
        blockCallDirectionNames: Array<String>,
        preserveStructure: Boolean,
        skipLeadingTitleLine: Boolean,
        excludedText: String
    ): NativeNoteDocumentTextDigest? {
        val blockCount = blockTypeCodes.size
        if (
            listOf(
                blockTexts.size,
                blockCaptions.size,
                blockContactNames.size,
                blockContactOrganizations.size,
                blockFirstContactPhoneNumbers.size,
                blockContactPhoneSearchTexts.size,
                blockCallContactNames.size,
                blockCallPhoneNumbers.size,
                blockCallDirectionNames.size
            ).any { it != blockCount }
        ) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeBuildNoteDocumentTextDigest(
                richTextEnabled = richTextEnabled,
                richTextPlainText = richTextPlainText,
                blockTypeCodes = blockTypeCodes,
                blockTexts = blockTexts,
                blockCaptions = blockCaptions,
                blockContactNames = blockContactNames,
                blockContactOrganizations = blockContactOrganizations,
                blockFirstContactPhoneNumbers = blockFirstContactPhoneNumbers,
                blockContactPhoneSearchTexts = blockContactPhoneSearchTexts,
                blockCallContactNames = blockCallContactNames,
                blockCallPhoneNumbers = blockCallPhoneNumbers,
                blockCallDirectionNames = blockCallDirectionNames,
                preserveStructure = preserveStructure,
                skipLeadingTitleLine = skipLeadingTitleLine,
                excludedText = excludedText
            )
        }.getOrNull()
            ?.takeIf { it.size == NOTE_DOCUMENT_TEXT_DIGEST_FIELD_COUNT }
            ?.let { values ->
                NativeNoteDocumentTextDigest(
                    suggestedTitle = values[0].takeIf(String::isNotEmpty),
                    suggestedPreview = values[1].takeIf(String::isNotEmpty),
                    plainText = values[2],
                    searchableText = values[3]
                )
            }
    }

    fun richTextAttachmentIds(html: String): List<String>? {
        if (html.isBlank() || !nativeAvailable) {
            return null
        }
        return runCatching {
            nativeRichTextAttachmentIds(html).toList()
        }.getOrNull()
    }

    fun removeRichTextAttachmentReference(html: String, attachmentId: String): String? {
        if (html.isBlank() || attachmentId.isBlank() || !nativeAvailable) {
            return null
        }
        return runCatching {
            nativeRemoveRichTextAttachmentReference(html, attachmentId)
        }.getOrNull()
    }

    fun buildNoteCollectionSections(
        updatedEpochDays: LongArray,
        pinnedFlags: BooleanArray
    ): List<NativeNoteCollectionSection>? {
        if (updatedEpochDays.size != pinnedFlags.size || updatedEpochDays.isEmpty() || !nativeAvailable) {
            return null
        }
        return runCatching {
            nativeBuildNoteCollectionSections(updatedEpochDays, pinnedFlags)
        }.getOrNull()
            ?.let(::parseNativeNoteCollectionSections)
    }

    fun normalizeSlotOrder(slotIds: IntArray, minSlotId: Int, maxSlotId: Int): IntArray? {
        if (minSlotId > maxSlotId || !nativeAvailable) {
            return null
        }
        return runCatching {
            nativeNormalizeSlotOrder(slotIds, minSlotId, maxSlotId)
        }.getOrNull()
            ?.takeIf { it.size == maxSlotId - minSlotId + 1 }
    }

    fun isValidFinanceDateKey(value: String): Boolean? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeIsValidFinanceDateKey(value)
        }.getOrNull()
    }

    fun isValidFinanceMonthKey(value: String): Boolean? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeIsValidFinanceMonthKey(value)
        }.getOrNull()
    }

    fun countNoteChecklistStats(content: String): IntArray? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeCountNoteChecklistStats(content)
        }.getOrNull()
            ?.takeIf { it.size == 2 }
    }

    fun countNoteAttachments(attachmentKindCodes: IntArray, targetKindCode: Int): Int? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeCountNoteAttachments(attachmentKindCodes, targetKindCode)
        }.getOrNull()
            ?.takeIf { it >= 0 }
    }

    fun displayNoteLine(line: String, preserveStructure: Boolean): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDisplayNoteLine(line, preserveStructure)
        }.getOrNull()
    }

    fun homeFocusSuggestion(
        slotIds: IntArray,
        blankFlags: IntArray,
        runningSinceEpochMillis: LongArray,
        updatedAtEpochMillis: LongArray
    ): com.ofairyo.gridtimer.data.HomeFocusSuggestion? {
        if (
            slotIds.isEmpty() ||
            slotIds.size != blankFlags.size ||
            slotIds.size != runningSinceEpochMillis.size ||
            slotIds.size != updatedAtEpochMillis.size
        ) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeHomeFocusSuggestion(
                slotIds = slotIds,
                blankFlags = blankFlags,
                runningSinceEpochMillis = runningSinceEpochMillis,
                updatedAtEpochMillis = updatedAtEpochMillis
            )
        }.getOrNull()
            ?.takeIf { it.size == HOME_FOCUS_SUGGESTION_FIELD_COUNT }
            ?.let { values ->
                val kind = when (values[1].toInt()) {
                    HOME_FOCUS_KIND_RUNNING -> com.ofairyo.gridtimer.data.HomeFocusKind.RUNNING
                    HOME_FOCUS_KIND_RESUME -> com.ofairyo.gridtimer.data.HomeFocusKind.RESUME
                    HOME_FOCUS_KIND_START_FRESH -> com.ofairyo.gridtimer.data.HomeFocusKind.START_FRESH
                    else -> return null
                }
                com.ofairyo.gridtimer.data.HomeFocusSuggestion(
                    slotId = values[0].toInt(),
                    kind = kind
                )
            }
    }

    fun safeElapsedMillis(
        accumulatedMillis: Long,
        runningSinceEpochMillis: Long?,
        phase: MicroBreakPhase,
        now: Long
    ): Long? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSafeElapsedMillis(
                accumulatedMillis = accumulatedMillis,
                runningSinceEpochMillis = runningSinceEpochMillis ?: -1L,
                phaseCode = phase.nativeCode,
                now = now
            )
        }.getOrNull()
    }

    fun sumTimerSessionDurationsInWindow(
        endedAtEpochMillis: LongArray,
        durationMillis: LongArray,
        windowStartEpochMillis: Long,
        windowEndEpochMillis: Long
    ): Long? {
        if (endedAtEpochMillis.size != durationMillis.size) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSumTimerSessionDurationsInWindow(
                endedAtEpochMillis = endedAtEpochMillis,
                durationMillis = durationMillis,
                windowStartEpochMillis = windowStartEpochMillis,
                windowEndEpochMillis = windowEndEpochMillis
            )
        }.getOrNull()
            ?.takeIf { it >= 0L }
    }

    fun summarizeTimerSessionsInWindow(
        slotIds: IntArray,
        endedAtEpochMillis: LongArray,
        durationMillis: LongArray,
        windowStartEpochMillis: Long,
        windowEndEpochMillis: Long
    ): TimerSessionWindowSummary? {
        if (slotIds.size != endedAtEpochMillis.size || slotIds.size != durationMillis.size) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSummarizeTimerSessionsInWindow(
                slotIds = slotIds,
                endedAtEpochMillis = endedAtEpochMillis,
                durationMillis = durationMillis,
                windowStartEpochMillis = windowStartEpochMillis,
                windowEndEpochMillis = windowEndEpochMillis
            )
        }.getOrNull()
            ?.takeIf { it.size == TIMER_SESSION_WINDOW_SUMMARY_FIELD_COUNT }
            ?.let { values ->
                TimerSessionWindowSummary(
                    totalDurationMillis = values[0],
                    sessionCount = values[1].toInt(),
                    busiestSlotId = values[2].toInt().takeIf { it >= 0 },
                    busiestSlotDurationMillis = values[3],
                    latestSessionIndex = values[4].toInt().takeIf { it >= 0 },
                    peakSessionIndex = values[5].toInt().takeIf { it >= 0 }
                )
            }
    }

    fun nextMicroBreakDelayMillis(
        slotIds: IntArray,
        runningSinceEpochMillis: LongArray,
        phaseCodes: IntArray,
        cycleIndices: IntArray,
        phaseProgressMillis: LongArray,
        now: Long
    ): Long? {
        if (
            slotIds.size != runningSinceEpochMillis.size ||
            slotIds.size != phaseCodes.size ||
            slotIds.size != cycleIndices.size ||
            slotIds.size != phaseProgressMillis.size
        ) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeNextMicroBreakDelayMillis(
                slotIds = slotIds,
                runningSinceEpochMillis = runningSinceEpochMillis,
                phaseCodes = phaseCodes,
                cycleIndices = cycleIndices,
                phaseProgressMillis = phaseProgressMillis,
                now = now
            )
        }.getOrNull()
            ?.takeIf { it >= 0L }
    }

    fun computeMicroBreakTargetMillis(slotId: Int, cycleIndex: Int): Long {
        if (!nativeAvailable) {
            return fallbackComputeMicroBreakTargetMillis(slotId, cycleIndex)
        }
        return runCatching {
            nativeComputeMicroBreakTargetMillis(slotId, cycleIndex)
        }.getOrElse {
            fallbackComputeMicroBreakTargetMillis(slotId, cycleIndex)
        }.coerceIn(MICRO_BREAK_FOCUS_MIN_MILLIS, MICRO_BREAK_FOCUS_MAX_MILLIS)
    }

    fun resolveMicroBreak(
        now: Long,
        slotId: Int,
        accumulatedMillis: Long,
        runningSinceEpochMillis: Long,
        phase: MicroBreakPhase,
        cycleIndex: Int,
        phaseProgressMillis: Long,
        updatedAt: Long
    ): NativeMicroBreakResolution? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeResolveMicroBreak(
                now = now,
                slotId = slotId,
                accumulatedMillis = accumulatedMillis,
                runningSinceEpochMillis = runningSinceEpochMillis,
                phaseCode = phase.nativeCode,
                cycleIndex = cycleIndex,
                phaseProgressMillis = phaseProgressMillis,
                updatedAt = updatedAt
            )
        }.getOrNull()
            ?.let(::parseNativeMicroBreakResolution)
    }

    fun pauseMicroBreak(
        now: Long,
        slotId: Int,
        accumulatedMillis: Long,
        runningSinceEpochMillis: Long,
        phase: MicroBreakPhase,
        cycleIndex: Int,
        phaseProgressMillis: Long,
        updatedAt: Long
    ): LongArray? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativePauseMicroBreak(
                now = now,
                slotId = slotId,
                accumulatedMillis = accumulatedMillis,
                runningSinceEpochMillis = runningSinceEpochMillis,
                phaseCode = phase.nativeCode,
                cycleIndex = cycleIndex,
                phaseProgressMillis = phaseProgressMillis,
                updatedAt = updatedAt
            )
        }.getOrNull()
            ?.takeIf { it.size == MICRO_BREAK_PAUSE_RESOLUTION_FIELD_COUNT }
    }

    fun financeStructureHeadline(incomeTotal: Long, expenseTotal: Long, netCashflow: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceStructureHeadline(incomeTotal, expenseTotal, netCashflow)
        }.getOrNull()
    }

    fun financeIncomeKindLabel(kindCode: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceIncomeKindLabel(kindCode)
        }.getOrNull()
    }

    fun financeNamedAmountKindLabel(kindCode: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceNamedAmountKindLabel(kindCode)
        }.getOrNull()
    }

    fun financeDefaultTemplateKindCodes(templateKindCode: Int): IntArray? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceDefaultTemplateKindCodes(templateKindCode)
        }.getOrNull()
    }

    fun financeAssetKindCodes(): IntArray? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceAssetKindCodes()
        }.getOrNull()
    }

    fun financeLiabilityKindCodes(): IntArray? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceLiabilityKindCodes()
        }.getOrNull()
    }

    fun sanitizeFinanceDraft(value: String, maxLength: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSanitizeFinanceDraft(value, maxLength.coerceAtLeast(0))
        }.getOrNull()
    }

    fun parseFinanceAmountDraft(value: String, maxDigits: Int, maxAmount: Long): Long? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeParseFinanceAmountDraft(value, maxDigits.coerceAtLeast(0), maxAmount.coerceAtLeast(0L))
        }.getOrNull()?.takeIf { amount -> amount >= 0L }
    }

    fun financeMinorInputHint(): String? {
        if (!nativeAvailable) return null
        return runCatching { nativeFinanceMinorInputHint() }.getOrNull()
    }

    fun parseFinanceMinorDraft(value: String, maxDigits: Int, maxWhole: Long): Long? {
        if (!nativeAvailable) return null
        return runCatching { nativeParseFinanceMinorDraft(value, maxDigits, maxWhole) }
            .getOrNull()?.takeIf { it >= 0L }
    }

    fun formatFinanceMinor(amount: Long, prefix: String, signed: Boolean, grouped: Boolean): String? {
        if (!nativeAvailable) return null
        return runCatching { nativeFormatFinanceMinor(amount, prefix, signed, grouped) }.getOrNull()
    }

    fun projectFinanceMinorProfileJson(profileJson: String): String? {
        if (!nativeAvailable) return null
        return runCatching { nativeProjectFinanceMinorProfileJson(profileJson) }.getOrNull()
    }

    fun parseFinanceTargetShare(value: String): Float? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeParseFinanceTargetShare(value)
        }.getOrNull()
            ?.takeUnless { it.isNaN() }
    }

    fun financeTargetPercentText(value: Float): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceTargetPercentText(value)
        }.getOrNull()
    }

    fun financeScaleLong(periodCode: Int, amount: Long, modeCode: Int): Long? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceScaleLong(periodCode, amount, modeCode)
        }.getOrNull()
    }

    fun financeScaleFloat(periodCode: Int, value: Float?, modeCode: Int): Float? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceScaleFloat(periodCode, value ?: Float.NaN, modeCode)
        }.getOrNull()
            ?.takeUnless { it.isNaN() }
    }

    fun financeBucketShare(
        bucketCode: Int,
        shareKindCode: Int,
        incomeTotal: Long,
        expenseTotal: Long,
        debtTotal: Long,
        foodTotal: Long,
        btcTotal: Long,
        livingTotal: Long,
        learningTotal: Long,
        otherTotal: Long
    ): Float? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceBucketShare(
                bucketCode = bucketCode,
                shareKindCode = shareKindCode,
                incomeTotal = incomeTotal,
                expenseTotal = expenseTotal,
                debtTotal = debtTotal,
                foodTotal = foodTotal,
                btcTotal = btcTotal,
                livingTotal = livingTotal,
                learningTotal = learningTotal,
                otherTotal = otherTotal
            )
        }.getOrNull()
    }

    fun financeSettingsTargetSummary(
        bucketCodes: IntArray,
        labels: Array<String>,
        targetShares: FloatArray
    ): String? {
        if (bucketCodes.size != labels.size || bucketCodes.size != targetShares.size) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceSettingsTargetSummary(bucketCodes, labels, targetShares)
        }.getOrNull()
    }

    fun formatFinanceCurrency(amount: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFormatFinanceCurrency(amount)
        }.getOrNull()
    }

    fun formatFinanceSignedCurrency(amount: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFormatFinanceSignedCurrency(amount)
        }.getOrNull()
    }

    fun formatFinancePercent(value: Float): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFormatFinancePercent(value)
        }.getOrNull()
    }

    fun financeBucketRatioLine(incomeShare: Float, expenseShare: Float, targetShare: Float?): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceBucketRatioLine(incomeShare, expenseShare, targetShare ?: Float.NaN)
        }.getOrNull()
    }

    fun financeBucketDriftLine(incomeShare: Float, targetShare: Float): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceBucketDriftLine(incomeShare, targetShare)
        }.getOrNull()
    }

    fun isFinanceBucketDriftHealthy(bucketCode: Int, incomeShare: Float, targetShare: Float): Boolean? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeIsFinanceBucketDriftHealthy(bucketCode, incomeShare, targetShare)
        }.getOrNull()
    }

    fun matchesNoteQuickFilter(
        filterCode: Int,
        pinned: Boolean,
        todoRemaining: Int,
        imageAttachmentCount: Int,
        hasFolder: Boolean
    ): Boolean? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeMatchesNoteQuickFilter(
                filterCode = filterCode,
                pinned = pinned,
                todoRemaining = todoRemaining,
                imageAttachmentCount = imageAttachmentCount,
                hasFolder = hasFolder
            )
        }.getOrNull()
    }

    fun formatCurrencyAmount(amount: Long, prefix: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFormatCurrencyAmount(amount, prefix)
        }.getOrNull()
    }

    fun formatSignedCurrencyAmount(amount: Long, prefix: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFormatSignedCurrencyAmount(amount, prefix)
        }.getOrNull()
    }

    fun formatRoundedPercent(value: Float): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFormatRoundedPercent(value)
        }.getOrNull()
    }

    fun formatSignedPercent(value: Float): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFormatSignedPercent(value)
        }.getOrNull()
    }

    fun formatDefensiveCoverage(coverage: Float?, unitLabel: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFormatDefensiveCoverage(coverage ?: Float.NaN, unitLabel)
        }.getOrNull()
    }

    fun formatAssetLiabilityRatio(assetTotal: Long, liabilityTotal: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFormatAssetLiabilityRatio(assetTotal, liabilityTotal)
        }.getOrNull()
    }

    fun financeCoverageCaption(periodCode: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceCoverageCaption(periodCode)
        }.getOrNull()
    }

    fun formatLongDuration(durationMillis: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFormatLongDuration(durationMillis)
        }.getOrNull()
    }

    fun formatCompactTimerDuration(durationMillis: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFormatCompactTimerDuration(durationMillis)
        }.getOrNull()
    }

    fun formatCompactDurationLabel(durationMillis: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFormatCompactDurationLabel(durationMillis)
        }.getOrNull()
    }

    fun timerTileTodayStatsLabel(todayDuration: Long, todayTotalDuration: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeTimerTileTodayStatsLabel(todayDuration, todayTotalDuration)
        }.getOrNull()
    }

    fun formatCountdownDuration(durationMillis: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFormatCountdownDuration(durationMillis)
        }.getOrNull()
    }

    fun slotLabel(slotId: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSlotLabel(slotId)
        }.getOrNull()
    }

    fun timerSlotDisplayTitle(title: String, slotId: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeTimerSlotDisplayTitle(title, slotId)
        }.getOrNull()
    }

    fun archivedTaskDisplayTitle(title: String, originalSlotId: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeArchivedTaskDisplayTitle(title, originalSlotId)
        }.getOrNull()
    }

    fun latestFinishBadgeLabel(momentLabel: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeLatestFinishBadgeLabel(momentLabel)
        }.getOrNull()
    }

    fun longestSessionBadgeLabel(durationMillis: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeLongestSessionBadgeLabel(durationMillis)
        }.getOrNull()
    }

    fun busiestSlotBadgeLabel(slotId: Int, durationMillis: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeBusiestSlotBadgeLabel(slotId, durationMillis)
        }.getOrNull()
    }

    fun archivedTaskCountBadgeLabel(count: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeArchivedTaskCountBadgeLabel(count)
        }.getOrNull()
    }

    fun historyWeekSummaryNote(archivedTaskCount: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeHistoryWeekSummaryNote(archivedTaskCount)
        }.getOrNull()
    }

    fun buildHistorySearchHaystack(fields: Array<String>): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeBuildHistorySearchHaystack(fields)
        }.getOrNull()
    }

    fun elapsedBadgeLabel(durationMillis: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeElapsedBadgeLabel(durationMillis)
        }.getOrNull()
    }

    fun todayLogSummaryBadgeLabel(durationMillis: Long, logCount: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeTodayLogSummaryBadgeLabel(durationMillis, logCount)
        }.getOrNull()
    }

    fun homeRhythmNarrative(
        activeCount: Int,
        todaySessionCount: Int,
        todayTotal: Long,
        latestMomentLabel: String,
        latestSlotTitle: String,
        latestDuration: Long?,
        peakDuration: Long?,
        focusKind: HomeFocusKind,
        focusSlotTitle: String,
        busiestSlotTitle: String,
        busiestDuration: Long
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeHomeRhythmNarrative(
                activeCount = activeCount,
                todaySessionCount = todaySessionCount,
                todayTotal = todayTotal,
                latestMomentLabel = latestMomentLabel,
                latestSlotTitle = latestSlotTitle,
                latestDuration = latestDuration ?: -1L,
                peakDuration = peakDuration ?: -1L,
                focusKindCode = focusKind.nativeCode,
                focusSlotTitle = focusSlotTitle,
                busiestSlotTitle = busiestSlotTitle,
                busiestDuration = busiestDuration
            )
        }.getOrNull()
    }

    fun homeFocusGuidance(
        focusKind: HomeFocusKind,
        slotId: Int,
        elapsedMillis: Long,
        hasTitle: Boolean,
        hasNote: Boolean
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeHomeFocusGuidance(
                focusKindCode = focusKind.nativeCode,
                slotId = slotId,
                elapsedMillis = elapsedMillis,
                hasTitle = hasTitle,
                hasNote = hasNote
            )
        }.getOrNull()
    }

    fun headerMetricValue(metricCode: Int, activeCount: Int, todayTotal: Long, archivedCount: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeHeaderMetricValue(metricCode, activeCount, todayTotal, archivedCount)
        }.getOrNull()
    }

    fun headerMetricNote(metricCode: Int, activeCount: Int, todaySessionCount: Int, archivedCount: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeHeaderMetricNote(metricCode, activeCount, todaySessionCount, archivedCount)
        }.getOrNull()
    }

    fun timerSlotStatusLabel(
        isRunning: Boolean,
        isOnBreak: Boolean,
        phaseRemainingMillis: Long,
        runningSinceLabel: String,
        isBlankSlate: Boolean,
        todayDuration: Long,
        latestFinishLabel: String
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeTimerSlotStatusLabel(
                isRunning = isRunning,
                isOnBreak = isOnBreak,
                phaseRemainingMillis = phaseRemainingMillis,
                runningSinceLabel = runningSinceLabel,
                isBlankSlate = isBlankSlate,
                todayDuration = todayDuration,
                latestFinishLabel = latestFinishLabel
            )
        }.getOrNull()
    }

    fun timerSlotFooterLabel(
        note: String,
        isRunning: Boolean,
        isOnBreak: Boolean,
        canArchive: Boolean,
        sessionCount: Int,
        todayDuration: Long,
        isBlankSlate: Boolean
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeTimerSlotFooterLabel(
                note = note,
                isRunning = isRunning,
                isOnBreak = isOnBreak,
                canArchive = canArchive,
                sessionCount = sessionCount,
                todayDuration = todayDuration,
                isBlankSlate = isBlankSlate
            )
        }.getOrNull()
    }

    fun timerDetailStatusLine(
        isRunning: Boolean,
        isOnBreak: Boolean,
        phaseRemainingMillis: Long,
        canArchive: Boolean
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeTimerDetailStatusLine(isRunning, isOnBreak, phaseRemainingMillis, canArchive)
        }.getOrNull()
    }

    fun timerDetailSummaryNote(
        summaryKindCode: Int,
        isRunning: Boolean = false,
        isOnBreak: Boolean = false,
        canArchive: Boolean = false,
        todaySessionCount: Int = 0,
        momentLabel: String = ""
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeTimerDetailSummaryNote(
                summaryKindCode = summaryKindCode,
                isRunning = isRunning,
                isOnBreak = isOnBreak,
                canArchive = canArchive,
                todaySessionCount = todaySessionCount,
                momentLabel = momentLabel
            )
        }.getOrNull()
            ?.takeIf { it.isNotEmpty() }
    }

    fun historyEmptyMessage(hasSearchQuery: Boolean, hasArchivedTasks: Boolean): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeHistoryEmptyMessage(hasSearchQuery, hasArchivedTasks)
        }.getOrNull()
    }

    fun archivedTaskDetailText(archivedAtLabel: String, originalSlotId: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeArchivedTaskDetailText(archivedAtLabel, originalSlotId)
        }.getOrNull()
    }

    fun archivedTaskRestoreTargetText(restoreTargetSlotId: Int?): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeArchivedTaskRestoreTargetText(restoreTargetSlotId ?: -1)
        }.getOrNull()
    }

    fun archivedTaskRestoreActionLabel(restoreTargetSlotId: Int?, originalSlotId: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeArchivedTaskRestoreActionLabel(restoreTargetSlotId ?: -1, originalSlotId)
        }.getOrNull()
    }

    fun diagnosticLogButtonLabel(isPreparingLog: Boolean, recordingActive: Boolean): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDiagnosticLogButtonLabel(isPreparingLog, recordingActive)
        }.getOrNull()
    }

    fun diagnosticDataExportButtonLabel(isExportingData: Boolean): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDiagnosticDataExportButtonLabel(isExportingData)
        }.getOrNull()
    }

    fun diagnosticDataExportStatusMessage(statusKindCode: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDiagnosticDataExportStatusMessage(statusKindCode)
        }.getOrNull()
            ?.takeIf { it.isNotEmpty() }
    }

    fun financeDataStatusMessage(statusKindCode: Int, fileName: String = ""): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceDataStatusMessage(statusKindCode, fileName)
        }.getOrNull()
            ?.takeIf { it.isNotEmpty() }
    }

    fun financeDataActionLabel(isExporting: Boolean): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceDataActionLabel(isExporting)
        }.getOrNull()
    }

    fun financeBackupFileName(versionName: String, timestampLabel: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceBackupFileName(versionName, timestampLabel)
        }.getOrNull()
            ?.takeIf { it.isNotBlank() }
    }

    fun financeDataIdleStatusMessage(versionName: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceDataIdleStatusMessage(versionName)
        }.getOrNull()
            ?.takeIf { it.isNotBlank() }
    }

    fun financeMonthlyLedgerStateValues(
        assetCount: Int,
        liabilityCount: Int,
        assetDraftCount: Int,
        liabilityDraftCount: Int,
        daysWithEntries: Long,
        netCashflow: Long,
        previousSnapshotExists: Boolean,
        canFillAssetTemplates: Boolean,
        canFillLiabilityTemplates: Boolean
    ): LongArray? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeFinanceMonthlyLedgerStateValues(
                assetCount = assetCount,
                liabilityCount = liabilityCount,
                assetDraftCount = assetDraftCount,
                liabilityDraftCount = liabilityDraftCount,
                daysWithEntries = daysWithEntries,
                netCashflow = netCashflow,
                previousSnapshotExists = previousSnapshotExists,
                canFillAssetTemplates = canFillAssetTemplates,
                canFillLiabilityTemplates = canFillLiabilityTemplates
            )
        }.getOrNull()
            ?.takeIf { it.size == FINANCE_MONTHLY_LEDGER_STATE_FIELD_COUNT }
    }

    fun diagnosticStatusMessage(
        explicitStatus: String?,
        recordingActive: Boolean,
        hasCrashReport: Boolean,
        recordingStartedAtLabel: String?
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDiagnosticStatusMessage(
                explicitStatus = explicitStatus.orEmpty(),
                recordingActive = recordingActive,
                hasCrashReport = hasCrashReport,
                recordingStartedAtLabel = recordingStartedAtLabel.orEmpty()
            )
        }.getOrNull()
    }

    fun diagnosticShareStatusMessage(fileName: String, shareOpened: Boolean): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDiagnosticShareStatusMessage(fileName, shareOpened)
        }.getOrNull()
    }

    fun diagnosticRecordingStartedStatusMessage(): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDiagnosticRecordingStartedStatusMessage()
        }.getOrNull()
    }

    fun diagnosticRecordingExportedStatusMessage(fileName: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeDiagnosticRecordingExportedStatusMessage(fileName)
        }.getOrNull()
    }

    fun homeDockBoardSummaryLabel(activeCount: Int, activeLabel: String, todayLabel: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeHomeDockBoardSummaryLabel(activeCount, activeLabel, todayLabel)
        }.getOrNull()
    }

    fun homeDockBoardSummaryValue(activeCount: Int, todayTotal: Long, todayTotalLabel: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeHomeDockBoardSummaryValue(activeCount, todayTotal, todayTotalLabel)
        }.getOrNull()
    }

    fun homeDockHistorySummaryLabel(
        financeHasEntries: Boolean,
        latestSessionExists: Boolean,
        coverageLabel: String,
        recentLabel: String,
        archiveLabel: String
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeHomeDockHistorySummaryLabel(
                financeHasEntries = financeHasEntries,
                latestSessionExists = latestSessionExists,
                coverageLabel = coverageLabel,
                recentLabel = recentLabel,
                archiveLabel = archiveLabel
            )
        }.getOrNull()
    }

    fun homeDockHistorySummaryValue(
        financeHasEntries: Boolean,
        latestSessionExists: Boolean,
        coverageValue: String,
        latestSessionTimeLabel: String,
        archivedTaskCount: Int
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeHomeDockHistorySummaryValue(
                financeHasEntries = financeHasEntries,
                latestSessionExists = latestSessionExists,
                coverageValue = coverageValue,
                latestSessionTimeLabel = latestSessionTimeLabel,
                archivedTaskCount = archivedTaskCount
            )
        }.getOrNull()
    }

    fun noteUpdatedLabel(isToday: Boolean, timeLabel: String, dateLabel: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeNoteUpdatedLabel(isToday, timeLabel, dateLabel)
        }.getOrNull()
    }

    fun shareableNoteText(title: String, content: String): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeShareableNoteText(title, content)
        }.getOrNull()
    }

    fun restoreIntoSlotLabel(slotId: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeRestoreIntoSlotLabel(slotId)
        }.getOrNull()
    }

    fun slotReferenceText(slotId: Int): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSlotReferenceText(slotId)
        }.getOrNull()
    }

    fun isTimerSlotBlankSlate(
        title: String,
        hasCategory: Boolean,
        note: String,
        accumulatedMillis: Long,
        runningSinceEpochMillis: Long?,
        phase: MicroBreakPhase,
        cycleIndex: Int,
        phaseProgressMillis: Long
    ): Boolean? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeIsTimerSlotBlankSlate(
                title = title,
                hasCategory = hasCategory,
                note = note,
                accumulatedMillis = accumulatedMillis,
                runningSinceEpochMillis = runningSinceEpochMillis ?: -1L,
                phaseCode = phase.nativeCode,
                cycleIndex = cycleIndex,
                phaseProgressMillis = phaseProgressMillis
            )
        }.getOrNull()
    }

    fun restoreTargetSlotId(
        originalSlotId: Int,
        slotIds: IntArray,
        blankFlags: BooleanArray
    ): Int? {
        if (slotIds.size != blankFlags.size) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeRestoreTargetSlotId(
                originalSlotId = originalSlotId,
                slotIds = slotIds,
                blankFlags = blankFlags
            )
        }.getOrNull()
            ?.takeIf { it >= 0 }
    }

    fun shiftFinanceDayKey(value: String, offset: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeShiftFinanceDayKey(value, offset)
        }.getOrNull()
    }

    fun shiftFinanceMonthKey(value: String, offset: Long): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeShiftFinanceMonthKey(value, offset)
        }.getOrNull()
    }

    fun hasFinanceIncomeDraftContent(name: String, amount: Long, note: String): Boolean? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeHasFinanceIncomeDraftContent(name, amount, note)
        }.getOrNull()
    }

    fun hasFinanceExpenseDraftContent(name: String, amount: Long, note: String): Boolean? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeHasFinanceExpenseDraftContent(name, amount, note)
        }.getOrNull()
    }

    fun hasFinanceNamedAmountDraftContent(name: String, amount: Long): Boolean? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeHasFinanceNamedAmountDraftContent(name, amount)
        }.getOrNull()
    }

    fun normalizeRepositoryText(
        value: String,
        maxLength: Int,
        trimStartOnly: Boolean,
        compactWhitespace: Boolean
    ): String? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeNormalizeRepositoryText(
                value = value,
                maxLength = maxLength.coerceAtLeast(0),
                trimStartOnly = trimStartOnly,
                compactWhitespace = compactWhitespace
            )
        }.getOrNull()
    }

    fun missingExistingAttachmentIndices(existingIds: Array<String>, incomingIds: Array<String>): IntArray? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeMissingExistingAttachmentIndices(existingIds, incomingIds)
        }.getOrNull()
            ?.takeIf { indices -> indices.all { it in existingIds.indices } }
    }

    fun shouldCaptureNoteRevision(
        structureChanged: Boolean,
        metadataChanged: Boolean,
        lastCapturedAtEpochMillis: Long?,
        timestamp: Long
    ): Boolean? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeShouldCaptureNoteRevision(
                structureChanged = structureChanged,
                metadataChanged = metadataChanged,
                lastCapturedAtEpochMillis = lastCapturedAtEpochMillis ?: -1L,
                timestamp = timestamp
            )
        }.getOrNull()
    }

    fun buildNoteRevisionPlan(
        revisionIds: Array<String>,
        capturedAtEpochMillis: LongArray,
        matchesPreviousFlags: BooleanArray,
        previousExists: Boolean,
        shouldCapture: Boolean,
        snapshotId: String,
        maxCount: Int
    ): IntArray? {
        if (
            revisionIds.size != capturedAtEpochMillis.size ||
            revisionIds.size != matchesPreviousFlags.size ||
            maxCount <= 0
        ) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeBuildNoteRevisionPlan(
                revisionIds = revisionIds,
                capturedAtEpochMillis = capturedAtEpochMillis,
                matchesPreviousFlags = matchesPreviousFlags,
                previousExists = previousExists,
                shouldCapture = shouldCapture,
                snapshotId = snapshotId,
                maxCount = maxCount
            )
        }.getOrNull()
            ?.takeIf { values -> values.all { it == -1 || it in revisionIds.indices } }
    }

    fun sortNoteIndices(
        sortModeCode: Int,
        pinnedFlags: BooleanArray,
        createdAtEpochMillis: LongArray,
        updatedAtEpochMillis: LongArray,
        titles: Array<String>
    ): IntArray? {
        val count = pinnedFlags.size
        if (
            createdAtEpochMillis.size != count ||
            updatedAtEpochMillis.size != count ||
            titles.size != count
        ) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSortNoteIndices(
                sortModeCode = sortModeCode,
                pinnedFlags = pinnedFlags,
                createdAtEpochMillis = createdAtEpochMillis,
                updatedAtEpochMillis = updatedAtEpochMillis,
                titles = titles
            )
        }.getOrNull()
            ?.takeIf { indices -> indices.size == count && indices.all { it in 0 until count } }
    }

    fun sortTrashedNoteIndices(
        deletedAtEpochMillis: LongArray,
        updatedAtEpochMillis: LongArray
    ): IntArray? {
        val count = deletedAtEpochMillis.size
        if (updatedAtEpochMillis.size != count) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeSortTrashedNoteIndices(
                deletedAtEpochMillis = deletedAtEpochMillis,
                updatedAtEpochMillis = updatedAtEpochMillis
            )
        }.getOrNull()
            ?.takeIf { indices -> indices.size == count && indices.all { it in 0 until count } }
    }

    fun projectTimerHistory(
        ids: IntArray, ended: LongArray, durations: LongArray, archived: IntArray,
        dayStart: Long, dayEnd: Long
    ): LongArray? {
        if (!nativeAvailable) return null
        return runCatching {
            nativeProjectTimerHistory(ids, ended, durations, archived, dayStart, dayEnd)
        }.getOrNull()
    }

    fun resolveTimerSlotDropTargetId(
        slotIds: IntArray,
        candidateBounds: FloatArray,
        candidateTranslations: FloatArray,
        draggedBounds: FloatArray,
        pointerPosition: FloatArray,
        draggedCenter: FloatArray,
        excludedSlotId: Int
    ): Int? {
        if (
            slotIds.isEmpty() ||
            candidateBounds.size != slotIds.size * TIMER_DROP_TARGET_RECT_FIELD_COUNT ||
            candidateTranslations.size != slotIds.size * TIMER_DROP_TARGET_TRANSLATION_FIELD_COUNT ||
            draggedBounds.size != TIMER_DROP_TARGET_RECT_FIELD_COUNT ||
            pointerPosition.size != TIMER_DROP_TARGET_POINT_FIELD_COUNT ||
            draggedCenter.size != TIMER_DROP_TARGET_POINT_FIELD_COUNT
        ) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeResolveTimerSlotDropTargetId(
                slotIds = slotIds,
                candidateBounds = candidateBounds,
                candidateTranslations = candidateTranslations,
                draggedBounds = draggedBounds,
                pointerPosition = pointerPosition,
                draggedCenter = draggedCenter,
                excludedSlotId = excludedSlotId
            )
        }.getOrNull()
            ?.takeIf { it >= 0 }
    }

    fun resolveTimerSlotInsertIndex(
        slotIndices: IntArray,
        candidateBounds: FloatArray,
        currentInsertIndex: Int,
        draggedCenterX: Float,
        draggedCenterY: Float,
        autoScrolling: Boolean,
        nowUptimeMs: Long,
        lastSwitchUptimeMs: Long,
        minimumHysteresisPx: Float
    ): Int? {
        if (
            slotIndices.isEmpty() ||
            candidateBounds.size != slotIndices.size * TIMER_DROP_TARGET_RECT_FIELD_COUNT
        ) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeResolveTimerSlotInsertIndex(
                slotIndices = slotIndices,
                candidateBounds = candidateBounds,
                currentInsertIndex = currentInsertIndex,
                draggedCenterX = draggedCenterX,
                draggedCenterY = draggedCenterY,
                autoScrolling = autoScrolling,
                nowUptimeMs = nowUptimeMs,
                lastSwitchUptimeMs = lastSwitchUptimeMs,
                minimumHysteresisPx = minimumHysteresisPx
            )
        }.getOrNull()
    }

    fun stabilizeTimerSlotInsertIndex(
        currentInsertIndex: Int,
        rawInsertIndex: Int,
        pendingInsertIndex: Int?,
        pendingInsertIndexSinceUptimeMs: Long,
        nowUptimeMs: Long,
        holdMillis: Long
    ): LongArray? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeStabilizeTimerSlotInsertIndex(
                currentInsertIndex = currentInsertIndex,
                rawInsertIndex = rawInsertIndex,
                pendingInsertIndex = pendingInsertIndex ?: -1,
                pendingInsertIndexSinceUptimeMs = pendingInsertIndexSinceUptimeMs,
                nowUptimeMs = nowUptimeMs,
                holdMillis = holdMillis
            )
        }.getOrNull()
            ?.takeIf { it.size == TIMER_INSERT_INDEX_STABILIZATION_FIELD_COUNT }
    }

    fun reorderTimerSlotIds(
        baseSlotOrder: IntArray,
        draggedSlotId: Int,
        insertIndex: Int
    ): IntArray? {
        if (baseSlotOrder.isEmpty() || insertIndex !in baseSlotOrder.indices) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeReorderTimerSlotIds(
                baseSlotOrder = baseSlotOrder,
                draggedSlotId = draggedSlotId,
                insertIndex = insertIndex
            )
        }.getOrNull()
            ?.takeIf { it.size == baseSlotOrder.size }
    }

    fun timerSlotDisplacementTargetPairs(
        displaySlotOrder: IntArray,
        previewSlotOrder: IntArray,
        draggedSlotId: Int
    ): IntArray? {
        if (displaySlotOrder.isEmpty() || previewSlotOrder.size != displaySlotOrder.size) {
            return null
        }
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeTimerSlotDisplacementTargetPairs(
                displaySlotOrder = displaySlotOrder,
                previewSlotOrder = previewSlotOrder,
                draggedSlotId = draggedSlotId
            )
        }.getOrNull()
            ?.takeIf { it.size % 2 == 0 }
    }

    fun timerTileAutoScrollStep(overscroll: Float, edgeSizePx: Float): Float? {
        if (!nativeAvailable) {
            return null
        }
        return runCatching {
            nativeTimerTileAutoScrollStep(overscroll, edgeSizePx)
        }.getOrNull()
    }

    private fun fallbackBatchMatchHistoryQuery(query: String, haystacks: List<String>): BooleanArray {
        val keywords = normalizeHistoryQueryKeywords(query)
        if (keywords.isEmpty()) {
            return BooleanArray(haystacks.size) { true }
        }
        return BooleanArray(haystacks.size) { index ->
            matchesFallbackHistoryKeywords(haystacks[index], keywords)
        }
    }

    private fun fallbackRankKnowledgeSources(
        query: String,
        titles: Array<String>,
        bodies: Array<String>,
        folders: Array<String>
    ): IntArray {
        val sourceCount = minOf(titles.size, bodies.size)
        val keywords = normalizeHistoryQueryKeywords(query)
        return (0 until sourceCount)
            .mapNotNull { index ->
                val title = titles[index].lowercase(Locale.ROOT)
                val body = bodies[index].lowercase(Locale.ROOT)
                val folder = folders.getOrNull(index).orEmpty().lowercase(Locale.ROOT)
                var score = if (keywords.isEmpty()) 1 else 0
                keywords.forEach { keyword ->
                    if (title.contains(keyword)) score += 80
                    if (folder.contains(keyword)) score += 28
                    if (body.contains(keyword)) score += 12
                }
                if (score > 0) score to index else null
            }
            .sortedWith(compareByDescending<Pair<Int, Int>> { it.first }.thenBy { it.second })
            .map { it.second }
            .toIntArray()
    }

    private fun filterHistoryArchivedFallback(
        query: String,
        filterCategoryId: String?,
        filterSlotId: Int?,
        categoryIds: Array<String>,
        slotIds: IntArray,
        haystacks: Array<String>
    ): IntArray {
        val keywords = normalizeHistoryQueryKeywords(query)
        val targetCategoryId = filterCategoryId.orEmpty()
        val targetSlotId = filterSlotId ?: -1
        val matchedIndices = IntArray(haystacks.size)
        var matchCount = 0

        for (index in haystacks.indices) {
            if (targetCategoryId.isNotEmpty() && categoryIds[index] != targetCategoryId) {
                continue
            }
            if (targetSlotId >= 0 && slotIds[index] != targetSlotId) {
                continue
            }
            if (!matchesFallbackHistoryKeywords(haystacks[index], keywords)) {
                continue
            }
            matchedIndices[matchCount++] = index
        }

        return matchedIndices.copyOf(matchCount)
    }

    private fun filterHistorySessionsFallback(
        query: String,
        filterCategoryId: String?,
        filterSlotId: Int?,
        categoryIds: Array<String>,
        slotIds: IntArray,
        endedAtEpochMillis: LongArray,
        durationMillis: LongArray,
        haystacks: Array<String>,
        dayStartEpochMillis: Long,
        nextDayStartEpochMillis: Long,
        weekWindowStartEpochMillis: Long
    ): HistorySessionFilterResult {
        val keywords = normalizeHistoryQueryKeywords(query)
        val targetCategoryId = filterCategoryId.orEmpty()
        val targetSlotId = filterSlotId ?: -1
        val matchedIndices = IntArray(haystacks.size)
        var matchCount = 0
        var todayTotalMillis = 0L
        var weekTotalMillis = 0L

        for (index in haystacks.indices) {
            if (targetCategoryId.isNotEmpty() && categoryIds[index] != targetCategoryId) {
                continue
            }
            if (targetSlotId >= 0 && slotIds[index] != targetSlotId) {
                continue
            }
            if (!matchesFallbackHistoryKeywords(haystacks[index], keywords)) {
                continue
            }

            val endedAt = endedAtEpochMillis[index]
            val safeDuration = durationMillis[index].coerceAtLeast(0L)
            if (endedAt >= dayStartEpochMillis && endedAt < nextDayStartEpochMillis) {
                todayTotalMillis += safeDuration
            }
            if (endedAt >= weekWindowStartEpochMillis) {
                weekTotalMillis += safeDuration
            }
            matchedIndices[matchCount++] = index
        }

        return HistorySessionFilterResult(
            matchedIndices = matchedIndices.copyOf(matchCount),
            todayTotalMillis = todayTotalMillis,
            weekTotalMillis = weekTotalMillis
        )
    }

    private fun normalizeHistoryQueryKeywords(query: String): List<String> {
        return query
            .trim()
            .lowercase(Locale.ROOT)
            .split(Regex("\\s+"))
            .filter(String::isNotBlank)
    }

    private fun matchesFallbackHistoryKeywords(haystack: String, keywords: List<String>): Boolean {
        if (keywords.isEmpty()) {
            return true
        }
        val normalizedHaystack = haystack.lowercase(Locale.ROOT)
        return keywords.all(normalizedHaystack::contains)
    }

    private fun historyFilterInputsAreValid(categoryIds: Array<String>, vararg sizes: Int): Boolean {
        return sizes.all { it == categoryIds.size }
    }

    private fun financeLedgerAggregateFromNative(values: LongArray): FinanceLedgerAggregate {
        return FinanceLedgerAggregate(
            activeIncomeTotal = values[0],
            assetIncomeTotal = values[1],
            otherIncomeTotal = values[2],
            bucketTotals = FinanceBucketTotals(
                debt = values[3],
                food = values[4],
                btc = values[5],
                living = values[6],
                learning = values[7],
                other = values[8]
            ),
            daysWithEntries = values[9].toInt().coerceAtLeast(0)
        )
    }

    private val MicroBreakPhase.nativeCode: Int
        get() = when (this) {
            MicroBreakPhase.FOCUS -> MICRO_BREAK_PHASE_FOCUS
            MicroBreakPhase.BREAK -> MICRO_BREAK_PHASE_BREAK
        }

    private val HomeFocusKind.nativeCode: Int
        get() = when (this) {
            HomeFocusKind.RUNNING -> HOME_FOCUS_KIND_RUNNING
            HomeFocusKind.RESUME -> HOME_FOCUS_KIND_RESUME
            HomeFocusKind.START_FRESH -> HOME_FOCUS_KIND_START_FRESH
        }

    private fun parseNativeMicroBreakResolution(values: LongArray): NativeMicroBreakResolution? {
        if (values.size < MICRO_BREAK_RESOLUTION_HEADER_FIELD_COUNT) {
            return null
        }
        val sessionCount = values[6].toInt().coerceAtLeast(0)
        val transitionCount = values[7].toInt().coerceAtLeast(0)
        val expectedSize = MICRO_BREAK_RESOLUTION_HEADER_FIELD_COUNT +
            sessionCount * MICRO_BREAK_SESSION_FIELD_COUNT +
            transitionCount * MICRO_BREAK_TRANSITION_FIELD_COUNT
        if (values.size != expectedSize) {
            return null
        }
        val phase = when (values[2].toInt()) {
            MICRO_BREAK_PHASE_FOCUS -> MicroBreakPhase.FOCUS
            MICRO_BREAK_PHASE_BREAK -> MicroBreakPhase.BREAK
            else -> return null
        }

        var offset = MICRO_BREAK_RESOLUTION_HEADER_FIELD_COUNT
        val sessions = buildList(sessionCount) {
            repeat(sessionCount) {
                add(
                    NativeMicroBreakSession(
                        startedAtEpochMillis = values[offset],
                        endedAtEpochMillis = values[offset + 1],
                        durationMillis = values[offset + 2]
                    )
                )
                offset += MICRO_BREAK_SESSION_FIELD_COUNT
            }
        }
        val transitions = buildList(transitionCount) {
            repeat(transitionCount) {
                add(
                    NativeMicroBreakTransition(
                        typeCode = values[offset].toInt(),
                        occurredAtEpochMillis = values[offset + 1]
                    )
                )
                offset += MICRO_BREAK_TRANSITION_FIELD_COUNT
            }
        }

        return NativeMicroBreakResolution(
            accumulatedMillis = values[0],
            runningSinceEpochMillis = values[1],
            microBreakPhase = phase,
            microBreakCycleIndex = values[3].toInt().coerceAtLeast(0),
            microBreakPhaseProgressMillis = values[4].coerceAtLeast(0L),
            updatedAt = values[5].coerceAtLeast(0L),
            sessions = sessions,
            transitions = transitions
        )
    }

    private fun parseNativeNoteCollectionSections(values: LongArray): List<NativeNoteCollectionSection>? {
        if (values.isEmpty()) {
            return emptyList()
        }
        val sectionCount = values[0].toInt().coerceAtLeast(0)
        val sections = ArrayList<NativeNoteCollectionSection>(sectionCount)
        var offset = 1
        repeat(sectionCount) {
            if (offset + NOTE_COLLECTION_SECTION_HEADER_FIELD_COUNT > values.size) {
                return null
            }
            val kindCode = values[offset].toInt()
            val epochDay = values[offset + 1]
            val noteCount = values[offset + 2].toInt().coerceAtLeast(0)
            offset += NOTE_COLLECTION_SECTION_HEADER_FIELD_COUNT
            if (offset + noteCount > values.size) {
                return null
            }
            val noteIndices = IntArray(noteCount) { index -> values[offset + index].toInt() }
            offset += noteCount
            if (
                kindCode != NOTE_COLLECTION_SECTION_KIND_PINNED &&
                kindCode != NOTE_COLLECTION_SECTION_KIND_DAY
            ) {
                return null
            }
            sections += NativeNoteCollectionSection(
                kindCode = kindCode,
                epochDay = epochDay,
                noteIndices = noteIndices
            )
        }
        return sections.takeIf { offset == values.size }
    }

    private fun Long.toValidSessionIndex(sessionCount: Int): Int? {
        val index = toInt()
        return index.takeIf { it in 0 until sessionCount }
    }

    private fun deriveSmartNoteDigestFallback(
        title: String,
        content: String,
        attachmentCount: Int
    ): SmartNoteDigest {
        val explicitTitle = title.trim()
        val titleLines = meaningfulNoteLines(content, preserveStructure = false)
        val previewLines = meaningfulNoteLines(content, preserveStructure = true)
        val resolvedTitle = when {
            explicitTitle.isNotEmpty() -> explicitTitle
            titleLines.isNotEmpty() -> titleLines.first()
            attachmentCount > 0 -> "图片便签"
            else -> "空白便签"
        }
        val resolvedPreview = (
            when {
                explicitTitle.isNotEmpty() -> previewLines.firstOrNull()
                previewLines.size > 1 -> previewLines[1]
                previewLines.size == 1 && previewLines.first() != resolvedTitle -> previewLines.first()
                else -> null
            }
            ) ?: if (attachmentCount == 1) {
            "包含 1 张图片"
        } else if (attachmentCount > 1) {
            "包含 $attachmentCount 张图片"
        } else {
            "写下今天最想记住的事，回来时就能直接接上。"
        }
        return SmartNoteDigest(
            title = resolvedTitle,
            preview = resolvedPreview
        )
    }

    private fun fallbackComputeMicroBreakTargetMillis(slotId: Int, cycleIndex: Int): Long {
        val mixed = mixMicroBreakSeed(slotId, cycleIndex)
        val variantIndex = (mixed % MICRO_BREAK_FOCUS_VARIANT_COUNT.toLong()).toInt()
        return MICRO_BREAK_FOCUS_MIN_MILLIS + (variantIndex * MICRO_BREAK_FOCUS_STEP_MILLIS)
    }

    private fun mixMicroBreakSeed(slotId: Int, cycleIndex: Int): Long {
        var value = (slotId.toLong() shl 32) xor cycleIndex.toLong()
        value = value xor (value ushr 33)
        value *= -0xae502812aa7333L
        value = value xor (value ushr 33)
        value *= -0x3b314601e57a13adL
        value = value xor (value ushr 33)
        return value and Long.MAX_VALUE
    }

    private fun meaningfulNoteLines(
        content: String,
        preserveStructure: Boolean
    ): List<String> {
        return content
            .replace("\r\n", "\n")
            .lineSequence()
            .map { it.toSmartNoteLine(preserveStructure) }
            .map(String::trim)
            .filter(String::isNotEmpty)
            .toList()
    }

    private fun String.toSmartNoteLine(preserveStructure: Boolean): String {
        val trimmed = trim()
        if (trimmed.isEmpty()) {
            return ""
        }
        val plainBold = trimmed
            .replace("**", "")
            .replace("__", "")
        val centeredPayload = when {
            plainBold.startsWith("【居中】") -> plainBold.removePrefix("【居中】").trimStart()
            plainBold.startsWith("[") && plainBold.endsWith("]") && plainBold.length > 2 ->
                plainBold.substring(1, plainBold.length - 1).trim()
            else -> null
        }
        if (!centeredPayload.isNullOrBlank()) {
            return centeredPayload
        }
        return when {
            plainBold.startsWith("- [ ] ") -> {
                val payload = plainBold.removePrefix("- [ ] ").trimStart()
                if (preserveStructure) "☐ $payload" else payload
            }
            plainBold.startsWith("- [x] ", ignoreCase = true) -> {
                val payload = plainBold.substring("- [x] ".length).trimStart()
                if (preserveStructure) "☑ $payload" else payload
            }
            plainBold.startsWith("# ") -> plainBold.removePrefix("# ").trimStart()
            plainBold.startsWith("> ") -> {
                val payload = plainBold.removePrefix("> ").trimStart()
                if (preserveStructure) "“$payload”" else payload
            }
            plainBold.startsWith("- ") -> {
                val payload = plainBold.removePrefix("- ").trimStart()
                if (preserveStructure) "• $payload" else payload
            }
            plainBold.matches(Regex("^\\d+\\.\\s+.*$")) -> plainBold
            else -> plainBold
        }
    }

    @JvmStatic
    private external fun nativeVerifySyncRendezvousSignature(
        payload: String,
        publicKeyBase64: String,
        signatureBase64: String
    ): Boolean

    @JvmStatic
    private external fun nativeBatchMatchHistoryQuery(
        query: String,
        haystacks: Array<String>
    ): BooleanArray

    @JvmStatic
    private external fun nativeComputeFinanceSnapshot(
        activeIncomeMonthly: Long,
        assetIncomeMonthly: Long,
        livingExpenseMonthly: Long,
        liabilityPaymentMonthly: Long,
        cashReserve: Long,
        productiveAssetValue: Long,
        liabilityBalance: Long
    ): DoubleArray

    @JvmStatic
    private external fun nativeComputeFinanceReportSnapshot(
        activeIncomeMonthly: Long,
        assetIncomeMonthly: Long,
        livingExpenseMonthly: Long,
        liabilityPaymentMonthly: Long,
        cashReserve: Long,
        productiveAssetValue: Long,
        liabilityBalance: Long,
        periodCode: Int
    ): DoubleArray

    private external fun nativeEvaluateFinanceLedgerHint(
        periodCode: Int,
        incomeTotal: Long,
        expenseTotal: Long,
        debtTotal: Long,
        foodTotal: Long,
        btcTotal: Long,
        livingTotal: Long,
        learningTotal: Long,
        daysWithEntries: Int,
        netCashflow: Long,
        openingNetWorth: Long,
        closingNetWorth: Long
    ): Int

    private external fun nativeEvaluateFinanceLedgerHintWithTargets(
        periodCode: Int,
        incomeTotal: Long,
        expenseTotal: Long,
        debtTotal: Long,
        foodTotal: Long,
        btcTotal: Long,
        livingTotal: Long,
        learningTotal: Long,
        daysWithEntries: Int,
        netCashflow: Long,
        openingNetWorth: Long,
        closingNetWorth: Long,
        targetShares: FloatArray
    ): Int

    @JvmStatic
    private external fun nativeAggregateFinanceLedgers(
        periodCode: Int,
        referenceYear: Int,
        referenceMonth: Int,
        referenceDay: Int,
        ledgerDayCodes: IntArray,
        ledgerNoteFlags: IntArray,
        incomeDayCodes: IntArray,
        incomeKindCodes: IntArray,
        incomeAmounts: LongArray,
        expenseDayCodes: IntArray,
        expenseBucketCodes: IntArray,
        expenseAmounts: LongArray
    ): LongArray

    @JvmStatic
    private external fun nativeAggregateFinanceDayLedger(
        incomeKindCodes: IntArray,
        incomeAmounts: LongArray,
        expenseBucketCodes: IntArray,
        expenseAmounts: LongArray,
        isConfirmed: Boolean
    ): LongArray

    @JvmStatic
    private external fun nativeSummarizeFinanceMonthSnapshot(
        assetKindCodes: IntArray,
        assetAmounts: LongArray,
        liabilityAmounts: LongArray
    ): LongArray

    @JvmStatic
    private external fun nativeRecentFinanceTemplateIndices(
        dayCodes: IntArray,
        kindCodes: IntArray,
        names: Array<String>,
        limit: Int
    ): IntArray

    @JvmStatic
    private external fun nativeFinanceMissingTemplateIndices(
        rowKindCodes: IntArray,
        rowNames: Array<String>,
        templateKindCodes: IntArray,
        templateNames: Array<String>
    ): IntArray

    @JvmStatic
    private external fun nativeAppendMissingFinanceIncomeTemplatesJson(
        rowsJson: String,
        templatesJson: String
    ): String?

    @JvmStatic
    private external fun nativeAppendMissingFinanceExpenseTemplatesJson(
        rowsJson: String,
        templatesJson: String
    ): String?

    @JvmStatic
    private external fun nativeAppendMissingFinanceNamedAmountTemplatesJson(
        rowsJson: String,
        templatesJson: String
    ): String?

    @JvmStatic
    private external fun nativeFinanceRowEditJson(
        rowKindCode: Int,
        operationCode: Int,
        rowsJson: String,
        index: Int,
        entryJson: String
    ): String?

    @JvmStatic
    private external fun nativeFilterHistoryArchived(
        query: String,
        filterCategoryId: String,
        filterSlotId: Int,
        categoryIds: Array<String>,
        slotIds: IntArray,
        haystacks: Array<String>
    ): IntArray

    @JvmStatic
    private external fun nativeFilterHistorySessions(
        query: String,
        filterCategoryId: String,
        filterSlotId: Int,
        categoryIds: Array<String>,
        slotIds: IntArray,
        endedAtEpochMillis: LongArray,
        durationMillis: LongArray,
        haystacks: Array<String>,
        dayStartEpochMillis: Long,
        nextDayStartEpochMillis: Long,
        weekWindowStartEpochMillis: Long
    ): LongArray

    @JvmStatic
    private external fun nativeTransformNoteContent(
        actionCode: Int,
        content: String,
        selectionStart: Int,
        selectionEnd: Int
    ): Array<String>

    @JvmStatic
    private external fun nativeEncryptNote(noteJson: String, password: String): Array<String>

    @JvmStatic
    private external fun nativeUnlockNote(noteJson: String, password: String): Array<String>

    @JvmStatic
    private external fun nativeSealEncryptedNote(noteJson: String, sessionToken: String): String?

    @JvmStatic
    private external fun nativeChangeEncryptedNotePassword(
        noteJson: String,
        sessionToken: String,
        newPassword: String
    ): String?

    @JvmStatic
    private external fun nativeCommitEncryptedNotePasswordChange(
        noteJson: String,
        sessionToken: String
    ): Boolean

    @JvmStatic
    private external fun nativeAbortEncryptedNotePasswordChange(
        noteJson: String,
        sessionToken: String
    ): Boolean

    @JvmStatic
    private external fun nativeCloseEncryptedNoteSession(sessionToken: String): Boolean

    @JvmStatic
    private external fun nativeRenderNoteDocumentHtml(
        payloadJson: String
    ): String?

    @JvmStatic
    private external fun nativeRenderAndroidAiAnswerHtml(
        content: String,
        darkTheme: Boolean
    ): String?

    @JvmStatic
    private external fun nativeRenderAndroidStickyNoteHtml(
        content: String,
        darkTheme: Boolean
    ): String?

    @JvmStatic
    private external fun nativeRenderRichTextBody(
        content: String,
        markdownEnabled: Boolean
    ): String?

    @JvmStatic
    private external fun nativeSanitizeRichTextHtml(
        content: String
    ): String?

    @JvmStatic
    private external fun nativeSanitizeFinanceProfileJson(
        profileJson: String
    ): String?

    @JvmStatic
    private external fun nativeDecodeFinanceBackupProfileJson(
        backupJson: String
    ): String?

    @JvmStatic
    private external fun nativeEncodeFinanceBackupJson(
        profileJson: String,
        appVersionName: String,
        exportedAtEpochMillis: Long
    ): String?

    @JvmStatic
    private external fun nativeBuildFinanceTrendSnapshot(
        profileJson: String,
        periodCode: Int,
        referenceYear: Int,
        referenceMonth: Int,
        referenceDay: Int
    ): DoubleArray

    @JvmStatic
    private external fun nativeBuildFinanceHealthScore(
        profileJson: String,
        periodCode: Int,
        referenceYear: Int,
        referenceMonth: Int,
        referenceDay: Int
    ): DoubleArray

    @JvmStatic
    private external fun nativeBuildFinanceRiskCockpitJson(
        profileJson: String,
        periodCode: Int,
        referenceYear: Int,
        referenceMonth: Int,
        referenceDay: Int
    ): String?

    @JvmStatic
    private external fun nativePrepareLegalScan(
        appDataJson: String,
        workspaceId: String,
        capturedAt: Long,
        unlockedNotesJson: String,
        attachmentsJson: String
    ): String?

    @JvmStatic
    private external fun nativeLegalScanEvidenceIndexJson(scanId: String): String?

    @JvmStatic
    private external fun nativeLegalScanEvidenceJson(scanId: String, evidenceId: String): String?

    @JvmStatic
    private external fun nativeRunLegalScan(
        scanId: String,
        apiKey: String,
        baseUrl: String,
        model: String
    ): String?

    @JvmStatic
    private external fun nativeTestAiConnection(apiKey: String, baseUrl: String, model: String): String?

    @JvmStatic
    private external fun nativeCancelLegalScan(scanId: String)

    @JvmStatic
    private external fun nativeCloseLegalScan(scanId: String)

    @JvmStatic
    private external fun nativeBuildAndroidFinanceRiskV2Json(
        profileJson: String,
        receiptsJson: String,
        year: Int,
        month: Int,
        day: Int
    ): String?

    @JvmStatic
    private external fun nativeBuildAndroidFinanceReviewFingerprintsJson(
        profileJson: String,
        monthKey: String
    ): String?

    @JvmStatic
    private external fun nativeBuildFinanceAlertPlan(
        profileJson: String,
        periodCode: Int,
        referenceYear: Int,
        referenceMonth: Int,
        referenceDay: Int
    ): IntArray

    @JvmStatic
    private external fun nativeBuildFinanceAlertRenderArgs(
        profileJson: String,
        periodCode: Int,
        referenceYear: Int,
        referenceMonth: Int,
        referenceDay: Int
    ): Array<String>

    @JvmStatic
    private external fun nativeFinanceNarrativeCode(
        hasEntries: Boolean,
        passiveCoverageRatio: Float,
        totalOutflow: Long,
        assetYieldRatio: Float,
        liabilityPressureRatio: Float,
        freedomGap: Long
    ): Int

    @JvmStatic
    private external fun nativeBuildDetailedFinanceSnapshot(
        profileJson: String,
        referenceYear: Int,
        referenceMonth: Int
    ): DoubleArray

    @JvmStatic
    private external fun nativeBuildDetailedFinanceReportSnapshot(
        profileJson: String,
        periodCode: Int,
        referenceYear: Int,
        referenceMonth: Int,
        referenceDay: Int
    ): DoubleArray

    @JvmStatic
    private external fun nativeYearNetWorthSummary(
        profileJson: String,
        year: Int,
        throughMonth: Int
    ): LongArray

    @JvmStatic
    private external fun nativeLatestSnapshotMonthKeyUpTo(
        profileJson: String,
        referenceMonthKey: String
    ): String?

    @JvmStatic
    private external fun nativePreviousRecordedDayKey(
        profileJson: String,
        beforeDayKey: String
    ): String?

    @JvmStatic
    private external fun nativePreviousRecordedMonthKey(
        profileJson: String,
        beforeMonthKey: String
    ): String?

    @JvmStatic
    private external fun nativeFinanceProfileSummaryFlags(
        profileJson: String
    ): IntArray

    @JvmStatic
    private external fun nativeAggregateFinanceProfileLedgers(
        profileJson: String,
        periodCode: Int,
        referenceYear: Int,
        referenceMonth: Int,
        referenceDay: Int
    ): LongArray

    @JvmStatic
    private external fun nativeUpsertFinanceDayLedgerJson(
        profileJson: String,
        dayKey: String,
        ledgerJson: String
    ): String?

    @JvmStatic
    private external fun nativeUpsertFinanceMonthSnapshotJson(
        profileJson: String,
        monthKey: String,
        snapshotJson: String
    ): String?

    @JvmStatic
    private external fun nativeFinanceDayLedgerOrDefaultJson(
        profileJson: String,
        dayKey: String
    ): String?

    @JvmStatic
    private external fun nativeFinanceMonthSnapshotOrDefaultJson(
        profileJson: String,
        monthKey: String
    ): String?

    @JvmStatic
    private external fun nativeSanitizeFinanceSettingsJson(
        settingsJson: String
    ): String?

    @JvmStatic
    private external fun nativeFinanceSettingsConfigForJson(
        settingsJson: String,
        bucketCode: Int
    ): String?

    @JvmStatic
    private external fun nativeReplaceFinanceExpenseCategoryConfigJson(
        settingsJson: String,
        bucketCode: Int,
        configJson: String
    ): String?

    @JvmStatic
    private external fun nativeSanitizeFinanceExpenseCategoryConfigJson(
        configJson: String,
        fallbackBucketCode: Int
    ): String?

    @JvmStatic
    private external fun nativeDefaultFinanceExpenseCategoryConfigsJson(): String?

    @JvmStatic
    private external fun nativeDefaultFinanceExpenseCategoryConfigJson(
        bucketCode: Int
    ): String?

    @JvmStatic
    private external fun nativeDefaultFinanceExpenseEntriesJson(): String?

    @JvmStatic
    private external fun nativeDefaultFinanceIncomeEntriesJson(): String?

    @JvmStatic
    private external fun nativeDefaultFinanceAssetEntriesJson(): String?

    @JvmStatic
    private external fun nativeDefaultFinanceLiabilityEntriesJson(): String?

    @JvmStatic
    private external fun nativeSanitizeAppDataJson(
        appDataJson: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeMergeSyncAppDataJson(
        accountAppDataJson: String,
        localAppDataJson: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeRegisterSyncAccount(
        serverUrl: String,
        email: String,
        password: String,
        deviceName: String
    ): String?

    @JvmStatic
    private external fun nativeLoginSyncAccount(
        serverUrl: String,
        email: String,
        password: String,
        deviceName: String
    ): String?

    @JvmStatic
    private external fun nativeSyncAppData(
        serverUrl: String,
        token: String,
        serverInstanceId: String,
        accountNamespace: String,
        workspaceId: String,
        workspaceProof: String,
        appDataJson: String,
        clientUpdatedAtEpochMillis: Long,
        acknowledgedGeneration: Long,
        restoreReceipt: String,
        deviceName: String
    ): String?

    @JvmStatic
    private external fun nativeUploadLocalAppData(
        serverUrl: String,
        token: String,
        serverInstanceId: String,
        accountNamespace: String,
        workspaceId: String,
        workspaceProof: String,
        appDataJson: String,
        clientUpdatedAtEpochMillis: Long,
        acknowledgedGeneration: Long,
        restoreReceipt: String,
        deviceName: String
    ): String?

    @JvmStatic
    private external fun nativeDownloadAccountAppData(
        serverUrl: String,
        token: String,
        serverInstanceId: String,
        accountNamespace: String,
        workspaceId: String,
        workspaceProof: String,
        appDataJson: String,
        clientUpdatedAtEpochMillis: Long,
        acknowledgedGeneration: Long,
        restoreReceipt: String,
        deviceName: String
    ): String?

    @JvmStatic
    private external fun nativeCompleteNoteWithAi(
        apiKey: String,
        baseUrl: String,
        model: String,
        title: String,
        content: String,
        userInstruction: String
    ): Array<String>?

    @JvmStatic
    private external fun nativeRankKnowledgeSources(
        query: String,
        titles: Array<String>,
        bodies: Array<String>,
        folders: Array<String>
    ): IntArray

    @JvmStatic
    private external fun nativeCompleteKnowledgeWithAi(
        apiKey: String,
        baseUrl: String,
        model: String,
        question: String,
        sourceTitles: Array<String>,
        sourceFolders: Array<String>,
        sourceExcerpts: Array<String>
    ): Array<String>?

    @JvmStatic
    private external fun nativeCompleteAndroidAiQuery(
        apiKey: String,
        baseUrl: String,
        model: String,
        mode: String,
        question: String,
        sourceTitles: Array<String>,
        sourceFolders: Array<String>,
        sourceExcerpts: Array<String>
    ): Array<String>?

    @JvmStatic
    private external fun nativeRunAndroidKnowledgeAgent(
        apiKey: String,
        baseUrl: String,
        model: String,
        scopeJson: String,
        taskId: String
    ): String?

    @JvmStatic
    private external fun nativeCancelAndroidKnowledgeAgent(taskId: String): Boolean
    private external fun nativeAndroidKnowledgeAgentProgress(taskId: String): String?
    private external fun nativeFinishAndroidKnowledgeAgent(taskId: String): Boolean

    @JvmStatic
    private external fun nativeSelectPersistedAppDataJson(
        primaryJson: String,
        backupJson: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeDeleteSessionAppDataJson(
        appDataJson: String,
        sessionId: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeDeleteArchivedTaskAppDataJson(
        appDataJson: String,
        archivedTaskId: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeUpsertNoteAppDataJson(
        appDataJson: String,
        noteJson: String,
        now: Long
    ): Array<String>?

    @JvmStatic
    private external fun nativeCreateNoteVersionAppDataJson(
        appDataJson: String,
        noteJson: String,
        sourceVersionId: String,
        expectedLatestVersionId: String,
        newVersionId: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeHistoryDeletionSummary(
        appDataJson: String,
        sessionId: String,
        archivedTaskId: String,
        now: Long
    ): LongArray

    @JvmStatic
    private external fun nativeUpdateSlotTitleAppDataJson(
        appDataJson: String,
        slotId: Int,
        title: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeUpdateSlotNoteAppDataJson(
        appDataJson: String,
        slotId: Int,
        note: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeSetSlotCategoryAppDataJson(
        appDataJson: String,
        slotId: Int,
        categoryId: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeSetSlotOrderAppDataJson(
        appDataJson: String,
        slotOrder: IntArray,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeAddCategoryAndAssignAppDataJson(
        appDataJson: String,
        slotId: Int,
        categoryId: String,
        name: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeStartSlotAppDataJson(
        appDataJson: String,
        slotId: Int,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativePauseSlotsAppDataJson(
        appDataJson: String,
        slotIds: IntArray,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeResetSlotAppDataJson(
        appDataJson: String,
        slotId: Int,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeCreateNoteFolderAppDataJson(
        appDataJson: String,
        folderId: String,
        name: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeRenameNoteFolderAppDataJson(
        appDataJson: String,
        folderId: String,
        name: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeDeleteNoteFolderAppDataJson(
        appDataJson: String,
        folderId: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeSetSelectedNoteFolderAppDataJson(
        appDataJson: String,
        folderId: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeSetNoteSortModeAppDataJson(
        appDataJson: String,
        sortModeCode: Int,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeMoveNoteToFolderAppDataJson(
        appDataJson: String,
        noteId: String,
        folderId: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeRestoreNoteAppDataJson(
        appDataJson: String,
        noteId: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeDeleteNoteAppDataJson(
        appDataJson: String,
        noteId: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeSetNotePinnedAppDataJson(
        appDataJson: String,
        noteId: String,
        pinned: Boolean,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeCaptureNoteRevisionAppDataJson(
        appDataJson: String,
        noteId: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeRestoreNoteRevisionAppDataJson(
        appDataJson: String,
        noteId: String,
        revisionId: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeDeleteNotePermanentlyAppDataJson(
        appDataJson: String,
        noteId: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeEmptyNoteTrashAppDataJson(
        appDataJson: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeSetThemeModeAppDataJson(
        appDataJson: String,
        themeModeCode: Int,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeResolveThemeTokens(
        preferenceCode: Int,
        systemIsDark: Boolean
    ): LongArray

    @JvmStatic
    private external fun nativeNoteFolderCountPairs(
        appDataJson: String
    ): Array<String>

    @JvmStatic
    private external fun nativeNoteVisibilityIndices(
        appDataJson: String,
        deleted: Boolean
    ): IntArray

    @JvmStatic
    private external fun nativeIsNoteBlankDraftJson(
        noteJson: String,
        now: Long
    ): Boolean

    @JvmStatic
    private external fun nativeUpdateFinanceProfileAppDataJson(
        appDataJson: String,
        profileJson: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeMergeFinanceProfileAppDataJson(
        appDataJson: String,
        profileJson: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeArchiveSlotAppDataJson(
        appDataJson: String,
        slotId: Int,
        archivedTaskId: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeRestoreArchivedTaskAppDataJson(
        appDataJson: String,
        archivedTaskId: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeImportNoteImageAttachmentAppDataJson(
        appDataJson: String,
        noteId: String,
        attachmentJson: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeDeleteNoteAttachmentAppDataJson(
        appDataJson: String,
        noteId: String,
        attachmentId: String,
        now: Long
    ): String?

    @JvmStatic
    private external fun nativeNoteImageImportPolicy(
        noteExists: Boolean,
        noteDeleted: Boolean,
        attachmentCount: Int,
        maxAttachmentCount: Int
    ): Int

    @JvmStatic
    private external fun nativeShouldDeleteUnattachedImportedNoteImage(
        imported: Boolean,
        attached: Boolean
    ): Boolean

    @JvmStatic
    private external fun nativeRepositoryPersistPlanFlags(
        stateFileExists: Boolean,
        backupFileExists: Boolean
    ): Int

    @JvmStatic
    private external fun nativeDeriveSmartNoteDigest(
        title: String,
        content: String,
        attachmentCount: Int
    ): Array<String>?

    @JvmStatic
    private external fun nativeBuildNoteDocumentTextDigest(
        richTextEnabled: Boolean,
        richTextPlainText: String,
        blockTypeCodes: IntArray,
        blockTexts: Array<String>,
        blockCaptions: Array<String>,
        blockContactNames: Array<String>,
        blockContactOrganizations: Array<String>,
        blockFirstContactPhoneNumbers: Array<String>,
        blockContactPhoneSearchTexts: Array<String>,
        blockCallContactNames: Array<String>,
        blockCallPhoneNumbers: Array<String>,
        blockCallDirectionNames: Array<String>,
        preserveStructure: Boolean,
        skipLeadingTitleLine: Boolean,
        excludedText: String
    ): Array<String>

    @JvmStatic
    private external fun nativeRichTextAttachmentIds(
        html: String
    ): Array<String>

    @JvmStatic
    private external fun nativeRemoveRichTextAttachmentReference(
        html: String,
        attachmentId: String
    ): String?

    @JvmStatic
    private external fun nativeBuildNoteCollectionSections(
        updatedEpochDays: LongArray,
        pinnedFlags: BooleanArray
    ): LongArray

    @JvmStatic
    private external fun nativeNormalizeSlotOrder(
        slotIds: IntArray,
        minSlotId: Int,
        maxSlotId: Int
    ): IntArray

    @JvmStatic
    private external fun nativeIsValidFinanceDateKey(value: String): Boolean

    @JvmStatic
    private external fun nativeIsValidFinanceMonthKey(value: String): Boolean

    @JvmStatic
    private external fun nativeCountNoteChecklistStats(content: String): IntArray

    @JvmStatic
    private external fun nativeCountNoteAttachments(
        attachmentKindCodes: IntArray,
        targetKindCode: Int
    ): Int

    @JvmStatic
    private external fun nativeDisplayNoteLine(line: String, preserveStructure: Boolean): String?

    @JvmStatic
    private external fun nativeHomeFocusSuggestion(
        slotIds: IntArray,
        blankFlags: IntArray,
        runningSinceEpochMillis: LongArray,
        updatedAtEpochMillis: LongArray
    ): LongArray

    @JvmStatic
    private external fun nativeSafeElapsedMillis(
        accumulatedMillis: Long,
        runningSinceEpochMillis: Long,
        phaseCode: Int,
        now: Long
    ): Long

    @JvmStatic
    private external fun nativeSumTimerSessionDurationsInWindow(
        endedAtEpochMillis: LongArray,
        durationMillis: LongArray,
        windowStartEpochMillis: Long,
        windowEndEpochMillis: Long
    ): Long

    @JvmStatic
    private external fun nativeSummarizeTimerSessionsInWindow(
        slotIds: IntArray,
        endedAtEpochMillis: LongArray,
        durationMillis: LongArray,
        windowStartEpochMillis: Long,
        windowEndEpochMillis: Long
    ): LongArray

    @JvmStatic
    private external fun nativeNextMicroBreakDelayMillis(
        slotIds: IntArray,
        runningSinceEpochMillis: LongArray,
        phaseCodes: IntArray,
        cycleIndices: IntArray,
        phaseProgressMillis: LongArray,
        now: Long
    ): Long

    @JvmStatic
    private external fun nativeComputeMicroBreakTargetMillis(
        slotId: Int,
        cycleIndex: Int
    ): Long

    @JvmStatic
    private external fun nativeResolveMicroBreak(
        now: Long,
        slotId: Int,
        accumulatedMillis: Long,
        runningSinceEpochMillis: Long,
        phaseCode: Int,
        cycleIndex: Int,
        phaseProgressMillis: Long,
        updatedAt: Long
    ): LongArray

    @JvmStatic
    private external fun nativePauseMicroBreak(
        now: Long,
        slotId: Int,
        accumulatedMillis: Long,
        runningSinceEpochMillis: Long,
        phaseCode: Int,
        cycleIndex: Int,
        phaseProgressMillis: Long,
        updatedAt: Long
    ): LongArray

    @JvmStatic
    private external fun nativeFinanceStructureHeadline(
        incomeTotal: Long,
        expenseTotal: Long,
        netCashflow: Long
    ): String?

    @JvmStatic
    private external fun nativeFinanceIncomeKindLabel(kindCode: Int): String?

    @JvmStatic
    private external fun nativeFinanceNamedAmountKindLabel(kindCode: Int): String?

    @JvmStatic
    private external fun nativeFinanceDefaultTemplateKindCodes(templateKindCode: Int): IntArray

    @JvmStatic
    private external fun nativeFinanceAssetKindCodes(): IntArray

    @JvmStatic
    private external fun nativeFinanceLiabilityKindCodes(): IntArray

    @JvmStatic
    private external fun nativeSanitizeFinanceDraft(value: String, maxLength: Int): String?

    @JvmStatic
    private external fun nativeParseFinanceAmountDraft(value: String, maxDigits: Int, maxAmount: Long): Long
    private external fun nativeFinanceMinorInputHint(): String
    private external fun nativeParseFinanceMinorDraft(value: String, maxDigits: Int, maxWhole: Long): Long
    private external fun nativeFormatFinanceMinor(amount: Long, prefix: String, signed: Boolean, grouped: Boolean): String
    private external fun nativeProjectFinanceMinorProfileJson(profileJson: String): String?

    @JvmStatic
    private external fun nativeParseFinanceTargetShare(value: String): Float

    @JvmStatic
    private external fun nativeFinanceTargetPercentText(value: Float): String?

    @JvmStatic
    private external fun nativeFinanceScaleLong(periodCode: Int, amount: Long, modeCode: Int): Long

    @JvmStatic
    private external fun nativeFinanceScaleFloat(periodCode: Int, value: Float, modeCode: Int): Float

    @JvmStatic
    private external fun nativeFinanceBucketShare(
        bucketCode: Int,
        shareKindCode: Int,
        incomeTotal: Long,
        expenseTotal: Long,
        debtTotal: Long,
        foodTotal: Long,
        btcTotal: Long,
        livingTotal: Long,
        learningTotal: Long,
        otherTotal: Long
    ): Float

    @JvmStatic
    private external fun nativeFinanceSettingsTargetSummary(
        bucketCodes: IntArray,
        labels: Array<String>,
        targetShares: FloatArray
    ): String?

    @JvmStatic
    private external fun nativeFormatFinanceCurrency(amount: Long): String?

    @JvmStatic
    private external fun nativeFormatFinanceSignedCurrency(amount: Long): String?

    @JvmStatic
    private external fun nativeFormatFinancePercent(value: Float): String?

    @JvmStatic
    private external fun nativeFinanceBucketRatioLine(
        incomeShare: Float,
        expenseShare: Float,
        targetShare: Float
    ): String?

    @JvmStatic
    private external fun nativeFinanceBucketDriftLine(incomeShare: Float, targetShare: Float): String?

    @JvmStatic
    private external fun nativeIsFinanceBucketDriftHealthy(
        bucketCode: Int,
        incomeShare: Float,
        targetShare: Float
    ): Boolean

    @JvmStatic
    private external fun nativeMatchesNoteQuickFilter(
        filterCode: Int,
        pinned: Boolean,
        todoRemaining: Int,
        imageAttachmentCount: Int,
        hasFolder: Boolean
    ): Boolean

    @JvmStatic
    private external fun nativeFormatCurrencyAmount(amount: Long, prefix: String): String?

    @JvmStatic
    private external fun nativeFormatSignedCurrencyAmount(amount: Long, prefix: String): String?

    @JvmStatic
    private external fun nativeFormatRoundedPercent(value: Float): String?

    @JvmStatic
    private external fun nativeFormatSignedPercent(value: Float): String?

    @JvmStatic
    private external fun nativeFormatDefensiveCoverage(coverage: Float, unitLabel: String): String?

    @JvmStatic
    private external fun nativeFormatAssetLiabilityRatio(assetTotal: Long, liabilityTotal: Long): String?

    @JvmStatic
    private external fun nativeFinanceCoverageCaption(periodCode: Int): String?

    @JvmStatic
    private external fun nativeFormatLongDuration(durationMillis: Long): String?

    @JvmStatic
    private external fun nativeFormatCompactTimerDuration(durationMillis: Long): String?

    @JvmStatic
    private external fun nativeFormatCompactDurationLabel(durationMillis: Long): String?

    @JvmStatic
    private external fun nativeTimerTileTodayStatsLabel(
        todayDuration: Long,
        todayTotalDuration: Long
    ): String?

    @JvmStatic
    private external fun nativeFormatCountdownDuration(durationMillis: Long): String?

    @JvmStatic
    private external fun nativeSlotLabel(slotId: Int): String?

    @JvmStatic
    private external fun nativeTimerSlotDisplayTitle(title: String, slotId: Int): String?

    @JvmStatic
    private external fun nativeArchivedTaskDisplayTitle(title: String, originalSlotId: Int): String?

    @JvmStatic
    private external fun nativeLatestFinishBadgeLabel(momentLabel: String): String?

    @JvmStatic
    private external fun nativeLongestSessionBadgeLabel(durationMillis: Long): String?

    @JvmStatic
    private external fun nativeBusiestSlotBadgeLabel(slotId: Int, durationMillis: Long): String?

    @JvmStatic
    private external fun nativeArchivedTaskCountBadgeLabel(count: Int): String?

    @JvmStatic
    private external fun nativeHistoryWeekSummaryNote(archivedTaskCount: Int): String?

    @JvmStatic
    private external fun nativeBuildHistorySearchHaystack(fields: Array<String>): String?

    @JvmStatic
    private external fun nativeElapsedBadgeLabel(durationMillis: Long): String?

    @JvmStatic
    private external fun nativeTodayLogSummaryBadgeLabel(durationMillis: Long, logCount: Int): String?

    @JvmStatic
    private external fun nativeHomeRhythmNarrative(
        activeCount: Int,
        todaySessionCount: Int,
        todayTotal: Long,
        latestMomentLabel: String,
        latestSlotTitle: String,
        latestDuration: Long,
        peakDuration: Long,
        focusKindCode: Int,
        focusSlotTitle: String,
        busiestSlotTitle: String,
        busiestDuration: Long
    ): String?

    @JvmStatic
    private external fun nativeHomeFocusGuidance(
        focusKindCode: Int,
        slotId: Int,
        elapsedMillis: Long,
        hasTitle: Boolean,
        hasNote: Boolean
    ): String?

    @JvmStatic
    private external fun nativeHeaderMetricValue(
        metricCode: Int,
        activeCount: Int,
        todayTotal: Long,
        archivedCount: Int
    ): String?

    @JvmStatic
    private external fun nativeHeaderMetricNote(
        metricCode: Int,
        activeCount: Int,
        todaySessionCount: Int,
        archivedCount: Int
    ): String?

    @JvmStatic
    private external fun nativeTimerSlotStatusLabel(
        isRunning: Boolean,
        isOnBreak: Boolean,
        phaseRemainingMillis: Long,
        runningSinceLabel: String,
        isBlankSlate: Boolean,
        todayDuration: Long,
        latestFinishLabel: String
    ): String?

    @JvmStatic
    private external fun nativeTimerSlotFooterLabel(
        note: String,
        isRunning: Boolean,
        isOnBreak: Boolean,
        canArchive: Boolean,
        sessionCount: Int,
        todayDuration: Long,
        isBlankSlate: Boolean
    ): String?

    @JvmStatic
    private external fun nativeTimerDetailStatusLine(
        isRunning: Boolean,
        isOnBreak: Boolean,
        phaseRemainingMillis: Long,
        canArchive: Boolean
    ): String?

    @JvmStatic
    private external fun nativeTimerDetailSummaryNote(
        summaryKindCode: Int,
        isRunning: Boolean,
        isOnBreak: Boolean,
        canArchive: Boolean,
        todaySessionCount: Int,
        momentLabel: String
    ): String?

    @JvmStatic
    private external fun nativeHistoryEmptyMessage(
        hasSearchQuery: Boolean,
        hasArchivedTasks: Boolean
    ): String?

    @JvmStatic
    private external fun nativeArchivedTaskDetailText(
        archivedAtLabel: String,
        originalSlotId: Int
    ): String?

    @JvmStatic
    private external fun nativeArchivedTaskRestoreTargetText(
        restoreTargetSlotId: Int
    ): String?

    @JvmStatic
    private external fun nativeArchivedTaskRestoreActionLabel(
        restoreTargetSlotId: Int,
        originalSlotId: Int
    ): String?

    @JvmStatic
    private external fun nativeDiagnosticLogButtonLabel(
        isPreparingLog: Boolean,
        recordingActive: Boolean
    ): String?

    @JvmStatic
    private external fun nativeDiagnosticDataExportButtonLabel(
        isExportingData: Boolean
    ): String?

    @JvmStatic
    private external fun nativeDiagnosticDataExportStatusMessage(
        statusKindCode: Int
    ): String?

    @JvmStatic
    private external fun nativeFinanceDataStatusMessage(
        statusKindCode: Int,
        fileName: String
    ): String?

    @JvmStatic
    private external fun nativeFinanceDataActionLabel(
        isExporting: Boolean
    ): String?

    @JvmStatic
    private external fun nativeFinanceBackupFileName(
        versionName: String,
        timestampLabel: String
    ): String?

    @JvmStatic
    private external fun nativeFinanceDataIdleStatusMessage(
        versionName: String
    ): String?

    @JvmStatic
    private external fun nativeFinanceMonthlyLedgerStateValues(
        assetCount: Int,
        liabilityCount: Int,
        assetDraftCount: Int,
        liabilityDraftCount: Int,
        daysWithEntries: Long,
        netCashflow: Long,
        previousSnapshotExists: Boolean,
        canFillAssetTemplates: Boolean,
        canFillLiabilityTemplates: Boolean
    ): LongArray

    @JvmStatic
    private external fun nativeDiagnosticStatusMessage(
        explicitStatus: String,
        recordingActive: Boolean,
        hasCrashReport: Boolean,
        recordingStartedAtLabel: String
    ): String?

    @JvmStatic
    private external fun nativeDiagnosticShareStatusMessage(
        fileName: String,
        shareOpened: Boolean
    ): String?

    @JvmStatic
    private external fun nativeDiagnosticRecordingStartedStatusMessage(): String?

    @JvmStatic
    private external fun nativeDiagnosticRecordingExportedStatusMessage(
        fileName: String
    ): String?

    @JvmStatic
    private external fun nativeHomeDockBoardSummaryLabel(
        activeCount: Int,
        activeLabel: String,
        todayLabel: String
    ): String?

    @JvmStatic
    private external fun nativeHomeDockBoardSummaryValue(
        activeCount: Int,
        todayTotal: Long,
        todayTotalLabel: String
    ): String?

    @JvmStatic
    private external fun nativeHomeDockHistorySummaryLabel(
        financeHasEntries: Boolean,
        latestSessionExists: Boolean,
        coverageLabel: String,
        recentLabel: String,
        archiveLabel: String
    ): String?

    @JvmStatic
    private external fun nativeHomeDockHistorySummaryValue(
        financeHasEntries: Boolean,
        latestSessionExists: Boolean,
        coverageValue: String,
        latestSessionTimeLabel: String,
        archivedTaskCount: Int
    ): String?

    @JvmStatic
    private external fun nativeNoteUpdatedLabel(
        isToday: Boolean,
        timeLabel: String,
        dateLabel: String
    ): String?

    @JvmStatic
    private external fun nativeShareableNoteText(title: String, content: String): String?

    @JvmStatic
    private external fun nativeRestoreIntoSlotLabel(slotId: Int): String?

    @JvmStatic
    private external fun nativeSlotReferenceText(slotId: Int): String?

    @JvmStatic
    private external fun nativeIsTimerSlotBlankSlate(
        title: String,
        hasCategory: Boolean,
        note: String,
        accumulatedMillis: Long,
        runningSinceEpochMillis: Long,
        phaseCode: Int,
        cycleIndex: Int,
        phaseProgressMillis: Long
    ): Boolean

    @JvmStatic
    private external fun nativeRestoreTargetSlotId(
        originalSlotId: Int,
        slotIds: IntArray,
        blankFlags: BooleanArray
    ): Int

    @JvmStatic
    private external fun nativeShiftFinanceDayKey(value: String, offset: Long): String?

    @JvmStatic
    private external fun nativeShiftFinanceMonthKey(value: String, offset: Long): String?

    @JvmStatic
    private external fun nativeHasFinanceIncomeDraftContent(name: String, amount: Long, note: String): Boolean

    @JvmStatic
    private external fun nativeHasFinanceExpenseDraftContent(name: String, amount: Long, note: String): Boolean

    @JvmStatic
    private external fun nativeHasFinanceNamedAmountDraftContent(name: String, amount: Long): Boolean

    @JvmStatic
    private external fun nativeNormalizeRepositoryText(
        value: String,
        maxLength: Int,
        trimStartOnly: Boolean,
        compactWhitespace: Boolean
    ): String?

    @JvmStatic
    private external fun nativeMissingExistingAttachmentIndices(
        existingIds: Array<String>,
        incomingIds: Array<String>
    ): IntArray

    @JvmStatic
    private external fun nativeShouldCaptureNoteRevision(
        structureChanged: Boolean,
        metadataChanged: Boolean,
        lastCapturedAtEpochMillis: Long,
        timestamp: Long
    ): Boolean

    @JvmStatic
    private external fun nativeBuildNoteRevisionPlan(
        revisionIds: Array<String>,
        capturedAtEpochMillis: LongArray,
        matchesPreviousFlags: BooleanArray,
        previousExists: Boolean,
        shouldCapture: Boolean,
        snapshotId: String,
        maxCount: Int
    ): IntArray

    @JvmStatic
    private external fun nativeSortNoteIndices(
        sortModeCode: Int,
        pinnedFlags: BooleanArray,
        createdAtEpochMillis: LongArray,
        updatedAtEpochMillis: LongArray,
        titles: Array<String>
    ): IntArray

    @JvmStatic
    private external fun nativeSortTrashedNoteIndices(
        deletedAtEpochMillis: LongArray,
        updatedAtEpochMillis: LongArray
    ): IntArray

    @JvmStatic
    private external fun nativeProjectTimerHistory(
        ids: IntArray, ended: LongArray, durations: LongArray, archived: IntArray,
        dayStart: Long, dayEnd: Long
    ): LongArray

    @JvmStatic
    private external fun nativeResolveTimerSlotDropTargetId(
        slotIds: IntArray,
        candidateBounds: FloatArray,
        candidateTranslations: FloatArray,
        draggedBounds: FloatArray,
        pointerPosition: FloatArray,
        draggedCenter: FloatArray,
        excludedSlotId: Int
    ): Int

    @JvmStatic
    private external fun nativeResolveTimerSlotInsertIndex(
        slotIndices: IntArray,
        candidateBounds: FloatArray,
        currentInsertIndex: Int,
        draggedCenterX: Float,
        draggedCenterY: Float,
        autoScrolling: Boolean,
        nowUptimeMs: Long,
        lastSwitchUptimeMs: Long,
        minimumHysteresisPx: Float
    ): Int

    @JvmStatic
    private external fun nativeStabilizeTimerSlotInsertIndex(
        currentInsertIndex: Int,
        rawInsertIndex: Int,
        pendingInsertIndex: Int,
        pendingInsertIndexSinceUptimeMs: Long,
        nowUptimeMs: Long,
        holdMillis: Long
    ): LongArray

    @JvmStatic
    private external fun nativeReorderTimerSlotIds(
        baseSlotOrder: IntArray,
        draggedSlotId: Int,
        insertIndex: Int
    ): IntArray

    @JvmStatic
    private external fun nativeTimerSlotDisplacementTargetPairs(
        displaySlotOrder: IntArray,
        previewSlotOrder: IntArray,
        draggedSlotId: Int
    ): IntArray

    @JvmStatic
    private external fun nativeTimerTileAutoScrollStep(
        overscroll: Float,
        edgeSizePx: Float
    ): Float
}
"####,
    },
    KotlinSource {
        path: "com/ofairyo/gridtimer/core/NoteTextFormatter.kt",
        contents: r####"package com.ofairyo.gridtimer.core

internal enum class NoteTextAction(val nativeCode: Int) {
    HEADING(1),
    CENTER(2),
    BULLET_LIST(3),
    BOLD(4),
    QUOTE(5),
    TODO(6);

    companion object {
        fun fromNativeCode(code: Int): NoteTextAction? = values().firstOrNull { it.nativeCode == code }
    }
}

internal data class NoteTextEdit(
    val content: String,
    val selectionStart: Int,
    val selectionEnd: Int
)

internal object NoteTextFormatter {
    private const val CENTER_WRAP_START = "["
    private const val CENTER_WRAP_END = "]"
    private const val HEADING_PREFIX = "# "
    private const val LIST_PREFIX = "- "
    private const val QUOTE_PREFIX = "> "
    private const val TODO_PREFIX = "- [ ] "
    private const val TODO_DONE_PREFIX = "- [x] "
    private const val BOLD_MARK = "**"

    fun apply(
        action: NoteTextAction,
        content: String,
        selectionStart: Int,
        selectionEnd: Int
    ): NoteTextEdit {
        val safeStart = selectionStart.coerceIn(0, content.length)
        val safeEnd = selectionEnd.coerceIn(0, content.length)
        val normalizedStart = minOf(safeStart, safeEnd)
        val normalizedEnd = maxOf(safeStart, safeEnd)
        return when (action) {
            NoteTextAction.HEADING -> transformPrefixedLines(content, normalizedStart, normalizedEnd, HEADING_PREFIX)
            NoteTextAction.CENTER -> transformCenteredLines(content, normalizedStart, normalizedEnd)
            NoteTextAction.BULLET_LIST -> transformPrefixedLines(content, normalizedStart, normalizedEnd, LIST_PREFIX)
            NoteTextAction.QUOTE -> transformPrefixedLines(content, normalizedStart, normalizedEnd, QUOTE_PREFIX)
            NoteTextAction.TODO -> transformChecklistLines(content, normalizedStart, normalizedEnd)
            NoteTextAction.BOLD -> transformBold(content, normalizedStart, normalizedEnd)
        }
    }

    fun parseNativePayload(payload: Array<String>): NoteTextEdit? {
        if (payload.size != 3) {
            return null
        }
        val content = payload[0]
        val selectionStart = payload[1].toIntOrNull()?.coerceIn(0, content.length) ?: return null
        val selectionEnd = payload[2].toIntOrNull()?.coerceIn(0, content.length) ?: return null
        return NoteTextEdit(
            content = content,
            selectionStart = minOf(selectionStart, selectionEnd),
            selectionEnd = maxOf(selectionStart, selectionEnd)
        )
    }

    private fun transformPrefixedLines(
        content: String,
        selectionStart: Int,
        selectionEnd: Int,
        prefix: String
    ): NoteTextEdit {
        val blockRange = lineBlockRange(content, selectionStart, selectionEnd)
        val originalBlock = content.substring(blockRange.first, blockRange.last)
        val lines = originalBlock.split('\n')
        val removing = lines.isNotEmpty() && lines.all { it.startsWith(prefix) }
        val transformedBlock = lines.joinToString("\n") { line ->
            if (removing) {
                line.removePrefix(prefix)
            } else {
                prefix + line
            }
        }
        val updatedContent = content.replaceRange(blockRange.first, blockRange.last, transformedBlock)
        if (selectionStart != selectionEnd) {
            return NoteTextEdit(
                content = updatedContent,
                selectionStart = blockRange.first,
                selectionEnd = blockRange.first + transformedBlock.length
            )
        }

        val lineOffset = selectionStart - blockRange.first
        val currentLineStart = originalBlock.lastIndexOf('\n', (lineOffset - 1).coerceAtLeast(0))
            .let { if (it == -1) 0 else it + 1 }
        val cursorPosition = if (removing) {
            blockRange.first + currentLineStart
        } else {
            blockRange.first + currentLineStart + prefix.length
        }.coerceIn(0, updatedContent.length)
        return NoteTextEdit(
            content = updatedContent,
            selectionStart = cursorPosition,
            selectionEnd = cursorPosition
        )
    }

    private fun transformChecklistLines(
        content: String,
        selectionStart: Int,
        selectionEnd: Int
    ): NoteTextEdit {
        val blockRange = lineBlockRange(content, selectionStart, selectionEnd)
        val originalBlock = content.substring(blockRange.first, blockRange.last)
        val lines = originalBlock.split('\n')
        val transformedLines = lines.map(::toggleChecklistLine)
        val transformedBlock = transformedLines.joinToString("\n")
        val updatedContent = content.replaceRange(blockRange.first, blockRange.last, transformedBlock)
        if (selectionStart != selectionEnd) {
            return NoteTextEdit(
                content = updatedContent,
                selectionStart = blockRange.first,
                selectionEnd = blockRange.first + transformedBlock.length
            )
        }

        val lineOffset = selectionStart - blockRange.first
        val currentLineIndex = originalBlock
            .substring(0, lineOffset.coerceIn(0, originalBlock.length))
            .count { it == '\n' }
        val currentLineStart = originalBlock.lastIndexOf('\n', (lineOffset - 1).coerceAtLeast(0))
            .let { if (it == -1) 0 else it + 1 }
        val cursorOffsetInLine = (selectionStart - blockRange.first - currentLineStart).coerceAtLeast(0)
        val originalLine = lines.getOrElse(currentLineIndex) { "" }
        val transformedLine = transformedLines.getOrElse(currentLineIndex) { "" }
        val originalPrefixLength = checklistPrefixLength(originalLine)
        val transformedPrefixLength = checklistPrefixLength(transformedLine)
        val cursorOffset = when {
            originalPrefixLength == 0 -> cursorOffsetInLine + transformedPrefixLength
            cursorOffsetInLine <= originalPrefixLength -> cursorOffsetInLine.coerceAtMost(transformedPrefixLength)
            else -> transformedPrefixLength + cursorOffsetInLine - originalPrefixLength
        }.coerceIn(0, transformedLine.length)
        val cursorPosition = (blockRange.first + currentLineStart + cursorOffset)
            .coerceIn(0, updatedContent.length)
        return NoteTextEdit(
            content = updatedContent,
            selectionStart = cursorPosition,
            selectionEnd = cursorPosition
        )
    }

    private fun checklistPrefixLength(line: String): Int = when {
        line.startsWith(TODO_PREFIX) -> TODO_PREFIX.length
        line.startsWith(TODO_DONE_PREFIX, ignoreCase = true) -> TODO_DONE_PREFIX.length
        else -> 0
    }

    private fun toggleChecklistLine(line: String): String = when {
        line.startsWith(TODO_PREFIX) -> TODO_DONE_PREFIX + line.removePrefix(TODO_PREFIX)
        line.startsWith(TODO_DONE_PREFIX, ignoreCase = true) ->
            TODO_PREFIX + line.substring(TODO_DONE_PREFIX.length)
        else -> TODO_PREFIX + line
    }

    private fun transformCenteredLines(
        content: String,
        selectionStart: Int,
        selectionEnd: Int
    ): NoteTextEdit {
        val blockRange = lineBlockRange(content, selectionStart, selectionEnd)
        val originalBlock = content.substring(blockRange.first, blockRange.last)
        val lines = originalBlock.split('\n')
        val removing = lines.isNotEmpty() && lines.all(::isCenteredLine)
        val transformedLines = lines.map { line ->
            if (removing) {
                unwrapCenteredLine(line)
            } else {
                wrapCenteredLine(line)
            }
        }
        val transformedBlock = transformedLines.joinToString("\n")
        val updatedContent = content.replaceRange(blockRange.first, blockRange.last, transformedBlock)
        if (selectionStart != selectionEnd) {
            return NoteTextEdit(
                content = updatedContent,
                selectionStart = blockRange.first,
                selectionEnd = blockRange.first + transformedBlock.length
            )
        }

        val lineOffset = selectionStart - blockRange.first
        val currentLineIndex = originalBlock
            .substring(0, lineOffset.coerceIn(0, originalBlock.length))
            .count { it == '\n' }
        val currentLineStart = originalBlock.lastIndexOf('\n', (lineOffset - 1).coerceAtLeast(0))
            .let { if (it == -1) 0 else it + 1 }
        val cursorOffsetInLine = (selectionStart - blockRange.first - currentLineStart).coerceAtLeast(0)
        val originalLine = lines.getOrElse(currentLineIndex) { "" }
        val transformedLine = transformedLines.getOrElse(currentLineIndex) { "" }
        val cursorOffset = if (removing) {
            when {
                cursorOffsetInLine <= CENTER_WRAP_START.length -> 0
                cursorOffsetInLine >= originalLine.length -> transformedLine.length
                else -> (cursorOffsetInLine - CENTER_WRAP_START.length)
                    .coerceIn(0, transformedLine.length)
            }
        } else {
            (cursorOffsetInLine + CENTER_WRAP_START.length).coerceIn(0, transformedLine.length)
        }
        val cursorPosition = (blockRange.first + currentLineStart + cursorOffset).coerceIn(0, updatedContent.length)
        return NoteTextEdit(
            content = updatedContent,
            selectionStart = cursorPosition,
            selectionEnd = cursorPosition
        )
    }

    private fun isCenteredLine(line: String): Boolean {
        return line.startsWith(CENTER_WRAP_START) &&
            line.endsWith(CENTER_WRAP_END) &&
            line.length >= CENTER_WRAP_START.length + CENTER_WRAP_END.length
    }

    private fun wrapCenteredLine(line: String): String = "$CENTER_WRAP_START$line$CENTER_WRAP_END"

    private fun unwrapCenteredLine(line: String): String {
        return if (isCenteredLine(line)) {
            line.substring(CENTER_WRAP_START.length, line.length - CENTER_WRAP_END.length)
        } else {
            line
        }
    }

    private fun transformBold(
        content: String,
        selectionStart: Int,
        selectionEnd: Int
    ): NoteTextEdit {
        if (selectionStart == selectionEnd) {
            val inserted = BOLD_MARK + BOLD_MARK
            val updatedContent = content.substring(0, selectionStart) + inserted + content.substring(selectionEnd)
            val cursor = (selectionStart + BOLD_MARK.length).coerceIn(0, updatedContent.length)
            return NoteTextEdit(
                content = updatedContent,
                selectionStart = cursor,
                selectionEnd = cursor
            )
        }

        val hasLeadingMark = selectionStart >= BOLD_MARK.length &&
            content.regionMatches(selectionStart - BOLD_MARK.length, BOLD_MARK, 0, BOLD_MARK.length)
        val hasTrailingMark = selectionEnd + BOLD_MARK.length <= content.length &&
            content.regionMatches(selectionEnd, BOLD_MARK, 0, BOLD_MARK.length)

        return if (hasLeadingMark && hasTrailingMark) {
            val updatedContent = buildString(content.length - BOLD_MARK.length * 2) {
                append(content, 0, selectionStart - BOLD_MARK.length)
                append(content, selectionStart, selectionEnd)
                append(content, selectionEnd + BOLD_MARK.length, content.length)
            }
            val start = (selectionStart - BOLD_MARK.length).coerceAtLeast(0)
            val end = (selectionEnd - BOLD_MARK.length).coerceAtLeast(start)
            NoteTextEdit(
                content = updatedContent,
                selectionStart = start,
                selectionEnd = end
            )
        } else {
            val updatedContent = buildString(content.length + BOLD_MARK.length * 2) {
                append(content, 0, selectionStart)
                append(BOLD_MARK)
                append(content, selectionStart, selectionEnd)
                append(BOLD_MARK)
                append(content, selectionEnd, content.length)
            }
            NoteTextEdit(
                content = updatedContent,
                selectionStart = selectionStart + BOLD_MARK.length,
                selectionEnd = selectionEnd + BOLD_MARK.length
            )
        }
    }

    private fun lineBlockRange(content: String, selectionStart: Int, selectionEnd: Int): IntRange {
        if (content.isEmpty()) {
            return 0..0
        }
        val blockStart = lineStart(content, selectionStart)
        val inclusiveEndIndex = when {
            selectionStart == selectionEnd -> selectionStart.coerceAtMost(content.lastIndex)
            selectionEnd > selectionStart && content.getOrNull(selectionEnd - 1) == '\n' ->
                (selectionEnd - 2).coerceAtLeast(selectionStart)
            else -> (selectionEnd - 1).coerceAtLeast(selectionStart)
        }.coerceAtMost(content.lastIndex)
        val blockEnd = maxOf(blockStart, lineEnd(content, inclusiveEndIndex))
        return blockStart..blockEnd
    }

    private fun lineStart(content: String, index: Int): Int {
        if (content.isEmpty()) {
            return 0
        }
        val searchIndex = (index - 1).coerceIn(0, content.lastIndex)
        val previousBreak = content.lastIndexOf('\n', startIndex = searchIndex)
        return if (previousBreak == -1) 0 else previousBreak + 1
    }

    private fun lineEnd(content: String, index: Int): Int {
        if (content.isEmpty()) {
            return 0
        }
        val searchIndex = index.coerceIn(0, content.lastIndex)
        val nextBreak = content.indexOf('\n', startIndex = searchIndex)
        return if (nextBreak == -1) content.length else nextBreak
    }
}
"####,
    },
    KotlinSource {
        path: "com/ofairyo/gridtimer/data/FinanceModels.kt",
        contents: r####"package com.ofairyo.gridtimer.data

import com.ofairyo.gridtimer.core.NativeFinanceAlertPlanItem
import com.ofairyo.gridtimer.core.NativeFinanceAlertRenderArgs
import com.ofairyo.gridtimer.core.NativeOptimizerBridge
import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.Serializable
import kotlinx.serialization.decodeFromString
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.decodeFromJsonElement
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import java.io.ByteArrayOutputStream
import java.io.InputStream
import java.time.LocalDate
import java.time.YearMonth
import java.util.Locale
import kotlin.math.roundToLong

private val FINANCE_DAY_KEY_REGEX = Regex("^\\d{4}-\\d{2}-\\d{2}$")
private val FINANCE_MONTH_KEY_REGEX = Regex("^\\d{4}-\\d{2}$")
private const val FINANCE_BACKUP_SCHEMA_VERSION = 1
internal const val MAX_FINANCE_BACKUP_BYTES = 8 * 1024 * 1024
private const val MAX_FINANCE_BACKUP_JSON_CONTAINERS = 100_000
private const val MAX_FINANCE_BACKUP_JSON_DEPTH = 64
private const val MAX_FINANCE_BACKUP_DAY_LEDGERS = 10_000
private const val MAX_FINANCE_BACKUP_MONTH_SNAPSHOTS = 1_200
private const val MAX_FINANCE_BACKUP_ROWS = 50_000
private const val MAX_FINANCE_BACKUP_CATEGORY_CONFIGS = 128

enum class FinanceBackupImportFailure {
    FILE_TOO_LARGE,
    CONTENT_TOO_COMPLEX,
    TOO_MANY_RECORDS,
    INVALID_FORMAT
}

class FinanceBackupImportException(
    val failure: FinanceBackupImportFailure,
    message: String
) : IllegalArgumentException(message)

private fun isValidFinanceDayKey(value: String): Boolean {
    if (!FINANCE_DAY_KEY_REGEX.matches(value)) {
        return false
    }
    return runCatching { LocalDate.parse(value).toString() == value }.getOrDefault(false)
}

private fun isValidFinanceMonthKey(value: String): Boolean {
    if (!FINANCE_MONTH_KEY_REGEX.matches(value)) {
        return false
    }
    return runCatching { YearMonth.parse(value).toString() == value }.getOrDefault(false)
}

@OptIn(ExperimentalSerializationApi::class)
private val financeBackupJson = Json {
    prettyPrint = true
    ignoreUnknownKeys = true
    encodeDefaults = false
    explicitNulls = false
    coerceInputValues = true
}

@OptIn(ExperimentalSerializationApi::class)
private val financeBackupDecodeJson = Json {
    ignoreUnknownKeys = true
    encodeDefaults = false
    explicitNulls = false
    coerceInputValues = false
}

private const val FINANCE_LEDGER_HINT_NEED_DATA = 0
private const val FINANCE_LEDGER_HINT_STRUCTURE_GOOD = 1
private const val FINANCE_LEDGER_HINT_DEBT_HIGH = 2
private const val FINANCE_LEDGER_HINT_BTC_LOW = 3
private const val FINANCE_LEDGER_HINT_LEARNING_LOW = 4
private const val FINANCE_LEDGER_HINT_FOOD_HIGH = 5
private const val FINANCE_LEDGER_HINT_TRIM_EXPENSE = 6
private const val FINANCE_LEDGER_HINT_QUARTER_GOOD = 10
private const val FINANCE_LEDGER_HINT_QUARTER_DEBT_HIGH = 11
private const val FINANCE_LEDGER_HINT_QUARTER_MIXED = 12
private const val FINANCE_LEDGER_HINT_YEAR_UP = 20
private const val FINANCE_LEDGER_HINT_YEAR_CASHFLOW_WEAK = 21
private const val FINANCE_LEDGER_HINT_YEAR_DOWN = 22
private const val FINANCE_LEDGER_HINT_YEAR_TARGET = 23
private const val FINANCE_ALERT_KIND_INITIAL_DATA = 0
private const val FINANCE_ALERT_KIND_NEGATIVE_CASHFLOW = 1
private const val FINANCE_ALERT_KIND_LOW_DEFENSIVE_COVERAGE = 2
private const val FINANCE_ALERT_KIND_LOW_RECORD_DENSITY = 3
private const val FINANCE_ALERT_KIND_TARGET_DRIFT = 4
private const val FINANCE_ALERT_KIND_EMPTY_MONTH_SNAPSHOT = 5
private const val FINANCE_ALERT_KIND_CLEAN = 6
private const val FINANCE_ALERT_KIND_BALANCE_SHEET_RISK = 7
private const val FINANCE_ALERT_KIND_STALE_MONTH_SNAPSHOT = 8
private const val FINANCE_ALERT_KIND_TARGET_OVERCOMMITTED = 9
private const val FINANCE_ALERT_KIND_CASHFLOW_MISSING = 10
private const val FINANCE_ALERT_KIND_LEGACY_CASHFLOW_ESTIMATE = 11
private const val FINANCE_NARRATIVE_INITIAL_DATA = 0
private const val FINANCE_NARRATIVE_PASSIVE_COVERED = 1
private const val FINANCE_NARRATIVE_NEEDS_ASSETS = 2
private const val FINANCE_NARRATIVE_LIABILITY_FIRST = 3
private const val FINANCE_NARRATIVE_FREEDOM_GAP = 4
private const val FINANCE_NARRATIVE_STABLE_CONVERSION = 5

@Serializable
data class FinanceProfile(
    val activeIncomeMonthly: Long = 0L,
    val assetIncomeMonthly: Long = 0L,
    val livingExpenseMonthly: Long = 0L,
    val liabilityPaymentMonthly: Long = 0L,
    val cashReserve: Long = 0L,
    val productiveAssetValue: Long = 0L,
    val liabilityBalance: Long = 0L,
    val legacyAmountMinor: Map<String, Long> = emptyMap(),
    val acquisitionFocus: String = "",
    val liabilityFocus: String = "",
    val settings: FinanceSettings = FinanceSettings(),
    val dailyLedgers: Map<String, FinanceDayLedger> = emptyMap(),
    val monthlySnapshots: Map<String, FinanceMonthSnapshot> = emptyMap()
)

@Serializable
enum class FinanceExpenseBucket(
    val nativeCode: Int,
    val storageKey: String,
    val label: String,
    val targetShareOfIncome: Float? = null
) {
    DEBT(0, "debt", "\u503a\u52a1\u538b\u964d", 0.25f),
    FOOD(1, "food", "\u65e5\u5e38\u6d88\u8d39", 0.18f),
    BTC(2, "btc", "\u957f\u671f\u914d\u7f6e", 0.12f),
    LIVING(3, "living", "\u56fa\u5b9a\u652f\u51fa", 0.30f),
    LEARNING(4, "learning", "\u6210\u957f\u6295\u5165", 0.15f),
    OTHER(5, "other", "\u673a\u52a8\u9884\u7559", null);

    companion object {
        val primaryBuckets: List<FinanceExpenseBucket> = listOf(DEBT, FOOD, BTC, LIVING, LEARNING)

        fun fromNativeCode(code: Int): FinanceExpenseBucket? =
            values().firstOrNull { bucket -> bucket.nativeCode == code }
    }
}

@Serializable
enum class FinanceIncomeKind(val nativeCode: Int) {
    ACTIVE(0),
    ASSET(1),
    OTHER(2);

    companion object {
        fun fromNativeCode(code: Int): FinanceIncomeKind? =
            values().firstOrNull { kind -> kind.nativeCode == code }
    }
}

@Serializable
enum class FinanceNamedAmountKind(val nativeCode: Int) {
    CASH_RESERVE(0),
    PRODUCTIVE_ASSET(1),
    OTHER_ASSET(2),
    LIABILITY_BALANCE(3),
    OTHER_LIABILITY(4);

    companion object {
        fun fromNativeCode(code: Int): FinanceNamedAmountKind? =
            values().firstOrNull { kind -> kind.nativeCode == code }
    }
}

@Serializable
data class FinanceExpenseCategoryConfig(
    val bucket: FinanceExpenseBucket = FinanceExpenseBucket.OTHER,
    val label: String = "",
    val targetShareOfIncome: Float? = null
)

@Serializable
data class FinanceSettings(
    val expenseCategories: List<FinanceExpenseCategoryConfig> = defaultFinanceExpenseCategoryConfigs()
)

@Serializable
data class FinanceIncomeEntry(
    val id: String = "",
    val updatedAtEpochMillis: Long = 0L,
    val deletedAtEpochMillis: Long = 0L,
    val name: String = "",
    val kind: FinanceIncomeKind = FinanceIncomeKind.ACTIVE,
    val amount: Long = 0L,
    val amountMinor: Long? = null,
    val note: String = ""
)

@Serializable
data class FinanceExpenseEntry(
    val id: String = "",
    val updatedAtEpochMillis: Long = 0L,
    val deletedAtEpochMillis: Long = 0L,
    val name: String = "",
    val bucket: FinanceExpenseBucket = FinanceExpenseBucket.OTHER,
    val amount: Long = 0L,
    val amountMinor: Long? = null,
    val note: String = ""
)

@Serializable
data class FinanceNamedAmountEntry(
    val id: String = "",
    val updatedAtEpochMillis: Long = 0L,
    val deletedAtEpochMillis: Long = 0L,
    val name: String = "",
    val kind: FinanceNamedAmountKind = FinanceNamedAmountKind.OTHER_ASSET,
    val amount: Long = 0L,
    val amountMinor: Long? = null
)

fun FinanceIncomeEntry.isDeletedFinanceEntry(): Boolean = deletedAtEpochMillis > 0L

fun FinanceExpenseEntry.isDeletedFinanceEntry(): Boolean = deletedAtEpochMillis > 0L

fun FinanceNamedAmountEntry.isDeletedFinanceEntry(): Boolean = deletedAtEpochMillis > 0L

fun FinanceDayLedger.visibleIncomes(): List<FinanceIncomeEntry> =
    incomes.filterNot(FinanceIncomeEntry::isDeletedFinanceEntry)

fun FinanceDayLedger.visibleExpenses(): List<FinanceExpenseEntry> =
    expenses.filterNot(FinanceExpenseEntry::isDeletedFinanceEntry)

fun FinanceMonthSnapshot.visibleAssets(): List<FinanceNamedAmountEntry> =
    assets.filterNot(FinanceNamedAmountEntry::isDeletedFinanceEntry)

fun FinanceMonthSnapshot.visibleLiabilities(): List<FinanceNamedAmountEntry> =
    liabilities.filterNot(FinanceNamedAmountEntry::isDeletedFinanceEntry)

fun FinanceIncomeEntry.asNewTemplate(): FinanceIncomeEntry = copy(
    id = "",
    updatedAtEpochMillis = 0L,
    deletedAtEpochMillis = 0L,
    amount = 0L,
    amountMinor = null,
    note = ""
)

fun FinanceExpenseEntry.asNewTemplate(): FinanceExpenseEntry = copy(
    id = "",
    updatedAtEpochMillis = 0L,
    deletedAtEpochMillis = 0L,
    amount = 0L,
    amountMinor = null,
    note = ""
)

fun FinanceNamedAmountEntry.asNewTemplate(): FinanceNamedAmountEntry = copy(
    id = "",
    updatedAtEpochMillis = 0L,
    deletedAtEpochMillis = 0L,
    amount = 0L,
    amountMinor = null
)

@Serializable
data class FinanceDayLedger(
    val incomes: List<FinanceIncomeEntry> = emptyList(),
    val expenses: List<FinanceExpenseEntry> = emptyList(),
    val note: String = "",
    val confirmedAtEpochMillis: Long = 0L
)

@Serializable
data class FinanceMonthSnapshot(
    val assets: List<FinanceNamedAmountEntry> = emptyList(),
    val liabilities: List<FinanceNamedAmountEntry> = emptyList(),
    val note: String = "",
    val confirmedAtEpochMillis: Long = 0L
)

data class FinanceBucketTotals(
    val debt: Long = 0L,
    val food: Long = 0L,
    val btc: Long = 0L,
    val living: Long = 0L,
    val learning: Long = 0L,
    val other: Long = 0L
) {
    val total: Long
        get() = saturatedFinanceSum(debt, food, btc, living, learning, other)

    fun amountFor(bucket: FinanceExpenseBucket): Long {
        return when (bucket) {
            FinanceExpenseBucket.DEBT -> debt.coerceAtLeast(0L)
            FinanceExpenseBucket.FOOD -> food.coerceAtLeast(0L)
            FinanceExpenseBucket.BTC -> btc.coerceAtLeast(0L)
            FinanceExpenseBucket.LIVING -> living.coerceAtLeast(0L)
            FinanceExpenseBucket.LEARNING -> learning.coerceAtLeast(0L)
            FinanceExpenseBucket.OTHER -> other.coerceAtLeast(0L)
        }
    }

    fun add(bucket: FinanceExpenseBucket, amount: Long): FinanceBucketTotals {
        if (amount <= 0L) {
            return this
        }
        return when (bucket) {
            FinanceExpenseBucket.DEBT -> copy(debt = saturatedFinanceAdd(debt, amount))
            FinanceExpenseBucket.FOOD -> copy(food = saturatedFinanceAdd(food, amount))
            FinanceExpenseBucket.BTC -> copy(btc = saturatedFinanceAdd(btc, amount))
            FinanceExpenseBucket.LIVING -> copy(living = saturatedFinanceAdd(living, amount))
            FinanceExpenseBucket.LEARNING -> copy(learning = saturatedFinanceAdd(learning, amount))
            FinanceExpenseBucket.OTHER -> copy(other = saturatedFinanceAdd(other, amount))
        }
    }

    operator fun plus(other: FinanceBucketTotals): FinanceBucketTotals {
        return FinanceBucketTotals(
            debt = saturatedFinanceAdd(debt, other.debt),
            food = saturatedFinanceAdd(food, other.food),
            btc = saturatedFinanceAdd(btc, other.btc),
            living = saturatedFinanceAdd(living, other.living),
            learning = saturatedFinanceAdd(learning, other.learning),
            other = saturatedFinanceAdd(this.other, other.other)
        )
    }
}

data class FinanceLedgerAggregate(
    val activeIncomeTotal: Long = 0L,
    val assetIncomeTotal: Long = 0L,
    val otherIncomeTotal: Long = 0L,
    val bucketTotals: FinanceBucketTotals = FinanceBucketTotals(),
    val daysWithEntries: Int = 0
) {
    val incomeTotal: Long
        get() = saturatedFinanceSum(activeIncomeTotal, assetIncomeTotal, otherIncomeTotal)

    val expenseTotal: Long
        get() = bucketTotals.total

    val essentialOutflowTotal: Long
        get() = saturatedFinanceSum(
            bucketTotals.debt,
            bucketTotals.food,
            bucketTotals.living
        )

    val netCashflow: Long
        get() = incomeTotal - expenseTotal

    fun shareOfExpense(bucket: FinanceExpenseBucket): Float {
        NativeOptimizerBridge.financeBucketShare(
            bucketCode = bucket.nativeCode,
            shareKindCode = 0,
            incomeTotal = incomeTotal,
            expenseTotal = expenseTotal,
            debtTotal = bucketTotals.debt,
            foodTotal = bucketTotals.food,
            btcTotal = bucketTotals.btc,
            livingTotal = bucketTotals.living,
            learningTotal = bucketTotals.learning,
            otherTotal = bucketTotals.other
        )?.let { return it }
        val expense = expenseTotal
        if (expense <= 0L) {
            return 0f
        }
        return bucketTotals.amountFor(bucket).toFloat() / expense.toFloat()
    }

    fun shareOfIncome(bucket: FinanceExpenseBucket): Float {
        NativeOptimizerBridge.financeBucketShare(
            bucketCode = bucket.nativeCode,
            shareKindCode = 1,
            incomeTotal = incomeTotal,
            expenseTotal = expenseTotal,
            debtTotal = bucketTotals.debt,
            foodTotal = bucketTotals.food,
            btcTotal = bucketTotals.btc,
            livingTotal = bucketTotals.living,
            learningTotal = bucketTotals.learning,
            otherTotal = bucketTotals.other
        )?.let { return it }
        if (incomeTotal <= 0L) {
            return 0f
        }
        return bucketTotals.amountFor(bucket).toFloat() / incomeTotal.toFloat()
    }
}

data class FinanceMonthSnapshotSummary(
    val assetTotal: Long = 0L,
    val liabilityTotal: Long = 0L,
    val cashReserveTotal: Long = 0L,
    val productiveAssetTotal: Long = 0L
) {
    val netWorth: Long
        get() = assetTotal - liabilityTotal

    val assetLiabilityRatio: Float?
        get() = if (liabilityTotal <= 0L) null else assetTotal.toFloat() / liabilityTotal.toFloat()
}

data class FinanceYearNetWorthSummary(
    val openingNetWorth: Long = 0L,
    val closingNetWorth: Long = 0L,
    val openingMonthCode: Int = 0,
    val closingMonthCode: Int = 0,
    val hasCalendarYearOpening: Boolean = false
) {
    val delta: Long
        get() = closingNetWorth - openingNetWorth

    val hasComparison: Boolean
        get() = openingMonthCode > 0 &&
            closingMonthCode > 0 &&
            openingMonthCode != closingMonthCode

    val openingMonthLabel: String
        get() = financeMonthCodeLabel(openingMonthCode)

    val closingMonthLabel: String
        get() = financeMonthCodeLabel(closingMonthCode)
}

private fun financeMonthCodeLabel(monthCode: Int): String {
    val year = monthCode / 100
    val month = monthCode % 100
    return if (year > 0 && month in 1..12) {
        "%04d-%02d".format(Locale.ROOT, year, month)
    } else {
        "--"
    }
}

data class FinanceSnapshot(
    val totalIncomeMonthly: Long,
    val totalOutflowMonthly: Long,
    val netCashflowMonthly: Long,
    val freedomGapMonthly: Long,
    val passiveCoverageRatio: Float,
    val wageDependenceRatio: Float,
    val liabilityPressureRatio: Float,
    val netWorth: Long,
    val defensiveMonths: Float?,
    val assetYieldRatio: Float
)

data class FinanceTrendSnapshot(
    val incomeDelta: Long = 0L,
    val outflowDelta: Long = 0L,
    val netCashflowDelta: Long = 0L,
    val netWorthDelta: Long = 0L,
    val currentRecordedDays: Int = 0,
    val previousRecordedDays: Int = 0,
    val mostOffTargetBucket: FinanceExpenseBucket? = null,
    val mostOffTargetRatioDelta: Float = 0f,
    val cashflowComparisonAvailable: Boolean = false,
    val netWorthComparisonAvailable: Boolean = false
)

enum class FinanceRiskLevel {
    UNKNOWN,
    STEADY,
    WATCH,
    TIGHT,
    CRITICAL;

    companion object {
        fun fromNativeCode(code: Int): FinanceRiskLevel = when (code) {
            3 -> CRITICAL
            2 -> TIGHT
            1 -> WATCH
            0 -> STEADY
            else -> UNKNOWN
        }
    }
}

@Serializable
enum class FinanceRiskState {
    UNKNOWN,
    STABLE,
    WATCH,
    TIGHT,
    CRITICAL
}

data class FinanceHealthScoreSnapshot(
    val score: Int = 0,
    val riskLevel: FinanceRiskLevel = FinanceRiskLevel.UNKNOWN,
    val cashflowScore: Float = 0f,
    val defensiveScore: Float = 0f,
    val liabilityScore: Float = 0f,
    val passiveScore: Float = 0f,
    val wageScore: Float = 0f,
    val recordScore: Float = 0f,
    val disciplineScore: Float = 0f,
    val momentumScore: Float = 0f,
    val warningCount: Int = 0
)

@Serializable
data class FinanceBudgetEnvelopeSnapshot(
    val bucketCode: Int = -1,
    val label: String = "",
    val targetAmount: Long = 0L,
    val actualAmount: Long = 0L,
    val remainingAmount: Long = 0L,
    val statusCode: Int = 4
)

@Serializable
data class FinanceRecurringCandidateSnapshot(
    val name: String = "",
    val occurrences: Int = 0,
    val averageAmount: Long = 0L,
    val monthlyEstimate: Long = 0L
)

@Serializable
data class FinanceRiskActionSnapshot(
    val severityCode: Int = 0,
    val kindCode: Int = 0,
    val bucketCode: Int = -1,
    val amount: Long = 0L
)

@Serializable
data class FinanceRiskCockpitSnapshot(
    val riskState: FinanceRiskState = FinanceRiskState.UNKNOWN,
    val reasonCode: String = "CASHFLOW_BASELINE_MISSING",
    val policyVersion: Int = 0,
    val dataConfidence: Int = 0,
    val usesDetailedCashflow: Boolean = false,
    val hasFreshSnapshot: Boolean = false,
    val forecastAvailable: Boolean = false,
    val balanceSheetAvailable: Boolean = false,
    val safeToSpend: Long = 0L,
    val protectedAllocation: Long = 0L,
    val pendingRecurringReserve: Long = 0L,
    val projectedMonthlyNet: Long = 0L,
    val projectedBalance30Days: Long = 0L,
    val projectedBalance90Days: Long = 0L,
    val stressedBalance30Days: Long = 0L,
    val cashReserve: Long = 0L,
    val emergencyTarget: Long = 0L,
    val emergencyGap: Long = 0L,
    val emergencyMonths: Float? = null,
    val debtBalance: Long = 0L,
    val monthlyDebtPayment: Long = 0L,
    val debtFreeMonths: Float? = null,
    val recurringMonthlyEstimate: Long = 0L,
    val anomalyDayKey: String = "",
    val anomalyAmount: Long = 0L,
    val anomalyRatio: Float = 0f,
    val budgetEnvelopes: List<FinanceBudgetEnvelopeSnapshot> = emptyList(),
    val recurringCandidates: List<FinanceRecurringCandidateSnapshot> = emptyList(),
    val actions: List<FinanceRiskActionSnapshot> = emptyList()
)

enum class FinanceAlertSeverity {
    INFO,
    WARNING
}

data class FinanceAlert(
    val title: String,
    val body: String,
    val severity: FinanceAlertSeverity = FinanceAlertSeverity.INFO
)

@Serializable
data class FinanceBackupPayload(
    val schemaVersion: Int = FINANCE_BACKUP_SCHEMA_VERSION,
    val exportedAtEpochMillis: Long = 0L,
    val appVersionName: String = "",
    val financeProfile: FinanceProfile = FinanceProfile()
)

enum class FinanceReportPeriod(
    val nativeCode: Int,
    val tabLabel: String,
    val statementLabel: String,
    val scopeLabel: String,
    val yieldLabel: String,
    internal val flowScaleFromMonthly: Double
) {
    DAY(
        nativeCode = 0,
        tabLabel = "日账",
        statementLabel = "当日",
        scopeLabel = "今天",
        yieldLabel = "日化",
        flowScaleFromMonthly = 1.0 / 30.0
    ),
    MONTH(
        nativeCode = 1,
        tabLabel = "月报",
        statementLabel = "月度",
        scopeLabel = "本月",
        yieldLabel = "月化",
        flowScaleFromMonthly = 1.0
    ),
    QUARTER(
        nativeCode = 2,
        tabLabel = "季报",
        statementLabel = "季度",
        scopeLabel = "本季度",
        yieldLabel = "季化",
        flowScaleFromMonthly = 3.0
    ),
    YEAR(
        nativeCode = 3,
        tabLabel = "年报",
        statementLabel = "年度",
        scopeLabel = "今年",
        yieldLabel = "年化",
        flowScaleFromMonthly = 12.0
    );

    val entryUnitLabel: String
        get() = when (this) {
            DAY -> "日"
            MONTH -> "月"
            QUARTER -> "季"
            YEAR -> "年"
        }

    val coverageUnitLabel: String
        get() = when (this) {
            DAY -> "天"
            MONTH -> "月"
            QUARTER -> "季"
            YEAR -> "年"
        }

    val cashflowTitle: String
        get() = "${statementLabel}现金流"

    val gapLabel: String
        get() = "${scopeLabel}自由缺口"

    val debtPressureCaption: String
        get() = "${scopeLabel}负债付款 / ${scopeLabel}总收入"

    val yieldTitle: String
        get() = "${yieldLabel}资产收益率"

    val entryHint: String
        get() = "当前录入单位：${entryUnitLabel}，保存时会自动折算为月度底稿。"

    fun displayAmountFromMonthly(monthlyAmount: Long): Long {
        NativeOptimizerBridge.financeScaleLong(nativeCode, monthlyAmount, 0)?.let { return it }
        return scaleUnsignedAmount(monthlyAmount, flowScaleFromMonthly)
    }

    fun displaySignedAmountFromMonthly(monthlyAmount: Long): Long {
        NativeOptimizerBridge.financeScaleLong(nativeCode, monthlyAmount, 1)?.let { return it }
        return scaleSignedAmount(monthlyAmount, flowScaleFromMonthly)
    }

    fun monthlyAmountFromDisplay(displayAmount: Long): Long {
        NativeOptimizerBridge.financeScaleLong(nativeCode, displayAmount, 2)?.let { return it }
        if (displayAmount <= 0L) {
            return 0L
        }
        return (displayAmount.toDouble() / flowScaleFromMonthly)
            .roundToLong()
            .sanitizedFinanceAmount()
    }

    fun coverageFromMonths(months: Float?): Float? {
        NativeOptimizerBridge.financeScaleFloat(nativeCode, months, 0)?.let { return it }
        return months?.let { (it / flowScaleFromMonthly).toFloat() }
    }

    fun coverageToMonths(periodCoverage: Float?): Float? {
        NativeOptimizerBridge.financeScaleFloat(nativeCode, periodCoverage, 1)?.let { return it }
        return periodCoverage?.let { (it * flowScaleFromMonthly).toFloat() }
    }

    fun yieldFromMonthlyRatio(monthlyRatio: Float): Float {
        NativeOptimizerBridge.financeScaleFloat(nativeCode, monthlyRatio, 1)?.let { return it }
        return (monthlyRatio.toDouble() * flowScaleFromMonthly).toFloat()
    }
}

data class FinanceReportSnapshot(
    val period: FinanceReportPeriod,
    val totalIncome: Long,
    val totalOutflow: Long,
    val netCashflow: Long,
    val freedomGap: Long,
    val passiveCoverageRatio: Float,
    val wageDependenceRatio: Float,
    val liabilityPressureRatio: Float,
    val netWorth: Long,
    val defensiveCoveragePeriods: Float?,
    val assetYieldRatio: Float,
    val recordedDays: Int,
    val defensiveCoverageUsesElapsedPeriod: Boolean
)

fun FinanceProfile.sanitized(): FinanceProfile {
    requireValidFinancePrecision()
    // Persistence sanitization must be lossless. Signed values and unfamiliar
    // settings can be rendered defensively at the calculation/UI boundary, but
    // silently rewriting them here would make a fallback load destructive.
    return this
}

fun FinanceProfile.hasEntries(): Boolean {
    toNativeFinanceProfileJson()
        ?.let(NativeOptimizerBridge::financeProfileSummaryFlags)
        ?.let { flags -> return flags[0] != 0 }

    return preciseLegacyAmount("activeIncomeMonthly", activeIncomeMonthly) > 0L ||
        preciseLegacyAmount("assetIncomeMonthly", assetIncomeMonthly) > 0L ||
        preciseLegacyAmount("livingExpenseMonthly", livingExpenseMonthly) > 0L ||
        preciseLegacyAmount("liabilityPaymentMonthly", liabilityPaymentMonthly) > 0L ||
        preciseLegacyAmount("cashReserve", cashReserve) > 0L ||
        preciseLegacyAmount("productiveAssetValue", productiveAssetValue) > 0L ||
        preciseLegacyAmount("liabilityBalance", liabilityBalance) > 0L ||
        acquisitionFocus.isNotBlank() ||
        liabilityFocus.isNotBlank() ||
        dailyLedgers.values.any(FinanceDayLedger::hasVisibleEntries) ||
        monthlySnapshots.values.any(FinanceMonthSnapshot::hasVisibleEntries)
}

fun FinanceProfile.hasDetailedFinanceData(): Boolean {
    return hasDetailedCashflowData() || hasDetailedBalanceSheetData()
}

fun FinanceProfile.hasDetailedCashflowData(): Boolean {
    return dailyLedgers.values.any(FinanceDayLedger::hasRecordedFinanceDay)
}

fun FinanceProfile.hasDetailedBalanceSheetData(): Boolean {
    return monthlySnapshots.values.any(FinanceMonthSnapshot::hasVisibleFinancialEntries)
}

fun FinanceProfile.hasLegacyBalanceSheetBaseline(): Boolean {
    return preciseLegacyAmount("cashReserve", cashReserve) > 0L || preciseLegacyAmount("productiveAssetValue", productiveAssetValue) > 0L || preciseLegacyAmount("liabilityBalance", liabilityBalance) > 0L
}

fun FinanceProfile.hasLegacyCashflowEstimates(): Boolean {
    return preciseLegacyAmount("activeIncomeMonthly", activeIncomeMonthly) > 0L || preciseLegacyAmount("assetIncomeMonthly", assetIncomeMonthly) > 0L ||
        preciseLegacyAmount("livingExpenseMonthly", livingExpenseMonthly) > 0L || preciseLegacyAmount("liabilityPaymentMonthly", liabilityPaymentMonthly) > 0L
}

private fun FinanceProfile.legacyBalanceSheetSummary(): FinanceMonthSnapshotSummary {
    val safeCashReserve = preciseLegacyAmount("cashReserve", cashReserve).coerceAtLeast(0L)
    val safeProductiveAssetValue = preciseLegacyAmount("productiveAssetValue", productiveAssetValue).coerceAtLeast(0L)
    val safeLiabilityBalance = preciseLegacyAmount("liabilityBalance", liabilityBalance).coerceAtLeast(0L)
    return FinanceMonthSnapshotSummary(
        assetTotal = saturatedFinanceSum(safeCashReserve, safeProductiveAssetValue),
        liabilityTotal = safeLiabilityBalance,
        cashReserveTotal = safeCashReserve,
        productiveAssetTotal = safeProductiveAssetValue
    )
}

fun FinanceProfile.toFinanceSnapshot(referenceMonth: YearMonth = YearMonth.now()): FinanceSnapshot {
    if (hasDetailedFinanceData()) {
        return toFinanceSnapshotFromDetail(referenceMonth)
    }
    NativeOptimizerBridge.computeFinanceSnapshot(
        activeIncomeMonthly = preciseLegacyAmount("activeIncomeMonthly", activeIncomeMonthly),
        assetIncomeMonthly = preciseLegacyAmount("assetIncomeMonthly", assetIncomeMonthly),
        livingExpenseMonthly = preciseLegacyAmount("livingExpenseMonthly", livingExpenseMonthly),
        liabilityPaymentMonthly = preciseLegacyAmount("liabilityPaymentMonthly", liabilityPaymentMonthly),
        cashReserve = preciseLegacyAmount("cashReserve", cashReserve),
        productiveAssetValue = preciseLegacyAmount("productiveAssetValue", productiveAssetValue),
        liabilityBalance = preciseLegacyAmount("liabilityBalance", liabilityBalance)
    )?.let { return it }

    return toFinanceSnapshotFallback()
}

fun FinanceProfile.toFinanceReportSnapshot(
    period: FinanceReportPeriod,
    referenceDate: LocalDate = LocalDate.now()
): FinanceReportSnapshot {
    if (hasDetailedFinanceData()) {
        return toFinanceReportSnapshotFromDetail(period, referenceDate)
    }
    NativeOptimizerBridge.computeFinanceReportSnapshot(
        activeIncomeMonthly = preciseLegacyAmount("activeIncomeMonthly", activeIncomeMonthly),
        assetIncomeMonthly = preciseLegacyAmount("assetIncomeMonthly", assetIncomeMonthly),
        livingExpenseMonthly = preciseLegacyAmount("livingExpenseMonthly", livingExpenseMonthly),
        liabilityPaymentMonthly = preciseLegacyAmount("liabilityPaymentMonthly", liabilityPaymentMonthly),
        cashReserve = preciseLegacyAmount("cashReserve", cashReserve),
        productiveAssetValue = preciseLegacyAmount("productiveAssetValue", productiveAssetValue),
        liabilityBalance = preciseLegacyAmount("liabilityBalance", liabilityBalance),
        period = period
    )?.let { return it }

    return toFinanceSnapshot().toFinanceReportSnapshot(period)
}

fun FinanceProfile.buildFinanceTrendSnapshot(
    period: FinanceReportPeriod,
    referenceDate: LocalDate = LocalDate.now()
): FinanceTrendSnapshot {
    if (!hasDetailedFinanceData()) {
        return FinanceTrendSnapshot()
    }
    nativeBuildFinanceTrendSnapshot(period, referenceDate)?.let { return it }

    val currentAggregate = aggregateForPeriod(period, referenceDate)
    val previousReference = previousReferenceDate(period, referenceDate)
    val previousAggregate = aggregateForPeriod(period, previousReference)
    val cashflowComparisonAvailable = trendSamplesAreComparable(
        currentRecordedDays = currentAggregate.daysWithEntries,
        currentExpectedDays = expectedRecordedDays(period, referenceDate),
        previousRecordedDays = previousAggregate.daysWithEntries,
        previousExpectedDays = expectedRecordedDays(period, previousReference)
    )
    val currentSnapshotKey = latestSnapshotMonthKeyUpTo(YearMonth.from(referenceDate))
    val previousSnapshotKey = latestSnapshotMonthKeyUpTo(YearMonth.from(previousReference))
    val netWorthComparisonAvailable = currentSnapshotKey != null &&
        previousSnapshotKey != null && currentSnapshotKey != previousSnapshotKey
    val currentSummary = currentSnapshotKey
        ?.let(monthlySnapshots::get)
        ?.toSummary()
        ?: FinanceMonthSnapshotSummary()
    val previousSummary = previousSnapshotKey
        ?.let(monthlySnapshots::get)
        ?.toSummary()
        ?: FinanceMonthSnapshotSummary()
    val targetDrift = if (currentAggregate.daysWithEntries > 0 && currentAggregate.incomeTotal > 0L) {
        FinanceExpenseBucket.values()
            .mapNotNull { bucket ->
                val target = settings.targetFor(bucket) ?: return@mapNotNull null
                val drift = currentAggregate.shareOfIncome(bucket) - target
                if (isProblematicTargetDrift(bucket, drift)) bucket to drift else null
            }
            .maxByOrNull { (_, drift) -> kotlin.math.abs(drift) }
    } else {
        null
    }

    return FinanceTrendSnapshot(
        incomeDelta = if (cashflowComparisonAvailable) {
            currentAggregate.incomeTotal - previousAggregate.incomeTotal
        } else 0L,
        outflowDelta = if (cashflowComparisonAvailable) {
            currentAggregate.expenseTotal - previousAggregate.expenseTotal
        } else 0L,
        netCashflowDelta = if (cashflowComparisonAvailable) {
            currentAggregate.netCashflow - previousAggregate.netCashflow
        } else 0L,
        netWorthDelta = if (netWorthComparisonAvailable) {
            currentSummary.netWorth - previousSummary.netWorth
        } else 0L,
        currentRecordedDays = currentAggregate.daysWithEntries,
        previousRecordedDays = previousAggregate.daysWithEntries,
        mostOffTargetBucket = targetDrift?.first,
        mostOffTargetRatioDelta = targetDrift?.second ?: 0f,
        cashflowComparisonAvailable = cashflowComparisonAvailable,
        netWorthComparisonAvailable = netWorthComparisonAvailable
    )
}

fun FinanceProfile.mostTargetDisciplineDrift(
    period: FinanceReportPeriod,
    referenceDate: LocalDate
): Pair<FinanceExpenseBucket, Float>? {
    if (!usesDetailedCashflowForPeriod(period, referenceDate)) {
        return null
    }
    val aggregate = aggregateForPeriod(period, referenceDate)
    if (aggregate.incomeTotal <= 0L) {
        return null
    }
    return FinanceExpenseBucket.values()
        .mapNotNull { bucket ->
            val target = settings.targetFor(bucket) ?: return@mapNotNull null
            val drift = aggregate.shareOfIncome(bucket) - target
            if (isTargetDisciplineViolation(bucket, drift)) bucket to drift else null
        }
        .maxByOrNull { (_, drift) -> kotlin.math.abs(drift) }
}

fun FinanceProfile.buildFinanceHealthScore(
    period: FinanceReportPeriod,
    referenceDate: LocalDate = LocalDate.now()
): FinanceHealthScoreSnapshot? {
    if (!hasDetailedFinanceData() && !hasLegacyCashflowEstimates()) {
        return null
    }
    val profileJson = toNativeFinanceProfileJson() ?: return null
    val native = NativeOptimizerBridge.buildFinanceHealthScore(
        profileJson = profileJson,
        period = period,
        referenceYear = referenceDate.year,
        referenceMonth = referenceDate.monthValue,
        referenceDay = referenceDate.dayOfMonth
    ) ?: return null
    return FinanceHealthScoreSnapshot(
        score = native.score,
        riskLevel = FinanceRiskLevel.fromNativeCode(native.riskLevelCode),
        cashflowScore = native.cashflowScore,
        defensiveScore = native.defensiveScore,
        liabilityScore = native.liabilityScore,
        passiveScore = native.passiveScore,
        wageScore = native.wageScore,
        recordScore = native.recordScore,
        disciplineScore = native.disciplineScore,
        momentumScore = native.momentumScore,
        warningCount = native.warningCount
    )
}

fun FinanceProfile.buildFinanceRiskCockpit(
    period: FinanceReportPeriod,
    referenceDate: LocalDate = LocalDate.now()
): FinanceRiskCockpitSnapshot? {
    val profileJson = toNativeFinanceProfileJson() ?: return null
    val cockpitJson = NativeOptimizerBridge.buildFinanceRiskCockpitJson(
        profileJson = profileJson,
        period = period,
        referenceYear = referenceDate.year,
        referenceMonth = referenceDate.monthValue,
        referenceDay = referenceDate.dayOfMonth
    ) ?: return null
    return runCatching {
        financeBackupDecodeJson.decodeFromString<FinanceRiskCockpitSnapshot>(cockpitJson)
    }.getOrNull()
}

fun FinanceProfile.buildFinanceAlerts(
    period: FinanceReportPeriod,
    referenceDate: LocalDate = LocalDate.now()
): List<FinanceAlert> {
    if (!hasDetailedFinanceData() && !hasLegacyCashflowEstimates()) {
        return listOf(
            FinanceAlert(
                title = "先记第一笔",
                body = "风控总览会从日账和月快照自动汇总。先补一笔收支或一份月末快照，后面的趋势和提醒才会开始变准。",
                severity = FinanceAlertSeverity.INFO
            )
        )
    }

    val aggregate = reportAggregateForPeriod(period, referenceDate)
    val usesDetailedCashflow = usesDetailedCashflowForPeriod(period, referenceDate)
    val hasCashflowEvidence = usesDetailedCashflow || hasLegacyCashflowEstimates()
    val summary = latestSnapshotSummaryUpTo(YearMonth.from(referenceDate))
    nativeBuildFinanceAlerts(period, referenceDate, aggregate, summary)?.let { return it }
    val snapshot = toFinanceReportSnapshot(period, referenceDate)
    val expectedDays = expectedRecordedDays(period, referenceDate).coerceAtLeast(1)
    val referenceMonth = YearMonth.from(referenceDate)
    val latestSnapshotMonth = latestSnapshotMonthKeyUpTo(referenceMonth)?.let { key ->
        runCatching { YearMonth.parse(key) }.getOrNull()
    }
    val snapshotAgeMonths = latestSnapshotMonth?.let { month ->
        (referenceMonth.year * 12 + referenceMonth.monthValue) -
            (month.year * 12 + month.monthValue)
    }
    val hasFreshSnapshot = snapshotAgeMonths != null && snapshotAgeMonths in 0..3
    val defensiveCoverageMonths = snapshot.defensiveCoverageMonths(referenceDate)
    val alerts = mutableListOf<FinanceAlert>()
    if (hasCashflowEvidence && aggregate.netCashflow < 0L) {
        alerts += FinanceAlert(
            title = "净现金流转负",
            body = "${period.scopeLabel}流出已经高过流入，先压住可推迟支出，再回头看哪个分类在放大缺口。",
            severity = FinanceAlertSeverity.WARNING
        )
    }
    if (hasFreshSnapshot && defensiveCoverageMonths != null && defensiveCoverageMonths < 2f) {
        alerts += FinanceAlert(
            title = "防守余量偏薄",
            body = "按月度净流出速度折算，现金储备覆盖期不足 2 个月，最好先把缓冲垫补厚。",
            severity = FinanceAlertSeverity.WARNING
        )
    }
    val highBalanceSheetLeverage = hasFreshSnapshot && summary.liabilityTotal > 0L &&
        (summary.assetTotal <= 0L || summary.liabilityTotal.toDouble() / summary.assetTotal.toDouble() >= 0.80)
    if (hasFreshSnapshot && (summary.netWorth < 0L || highBalanceSheetLeverage)) {
        alerts += FinanceAlert(
            title = "资产负债承压",
            body = "最新月快照显示净资产为负，或负债已接近资产规模。先停止新增高成本负债，再核对资产和欠款余额。",
            severity = FinanceAlertSeverity.WARNING
        )
    }
    if (!hasFreshSnapshot) {
        alerts += FinanceAlert(
            title = "月快照缺失或过期",
            body = "近 3 个月没有有效的资产负债快照，当前风险判断已按不确定性收紧。补一份月末快照后再看结论。",
            severity = FinanceAlertSeverity.WARNING
        )
    }
    if (usesDetailedCashflow && expectedDays > 0 && aggregate.daysWithEntries * 2 < expectedDays) {
        alerts += FinanceAlert(
            title = "样本不足",
            body = "${period.scopeLabel}只记了 ${aggregate.daysWithEntries} 天，不足以支撑高置信风控结论，体检分已自动封顶。",
            severity = FinanceAlertSeverity.WARNING
        )
    }
    val targetOvercommit = settings.targetOvercommit()
    if (targetOvercommit > 0.0001f) {
        alerts += FinanceAlert(
            title = "最低承诺超配",
            body = "长期配置、成长投入和机动预留的最低承诺合计 ${formatModelRatioPercent(1f + targetOvercommit)}，超出 ${formatModelRatioPercent(targetOvercommit)}。请调低至可同时完成的范围。",
            severity = FinanceAlertSeverity.WARNING
        )
    }
    FinanceExpenseBucket.values()
        .takeIf { usesDetailedCashflow && aggregate.incomeTotal > 0L }
        ?.mapNotNull { bucket ->
            val target = settings.targetFor(bucket) ?: return@mapNotNull null
            val drift = aggregate.shareOfIncome(bucket) - target
            if (isProblematicTargetDrift(bucket, drift)) {
                bucket to drift
            } else {
                null
            }
        }
        ?.sortedByDescending { (_, drift) -> kotlin.math.abs(drift) }
        ?.take(1)
        ?.forEach { (bucket, drift) ->
            val direction = if (drift > 0f) "高于" else "低于"
            val actual = formatModelRatioPercent(aggregate.shareOfIncome(bucket))
            val target = formatModelRatioPercent(settings.targetFor(bucket) ?: 0f)
            alerts += FinanceAlert(
                title = "${settings.labelFor(bucket)}偏离目标",
                body = financeTargetDriftBody(
                    period = period,
                    bucket = bucket,
                    settings = settings,
                    actual = actual,
                    direction = direction,
                    target = target,
                    drift = drift
                ),
                severity = FinanceAlertSeverity.WARNING
            )
        }
    if (!hasCashflowEvidence) {
        alerts += FinanceAlert(
            title = "现金流数据不足",
            body = "当前周期没有已核对的日账，也没有可用的旧版月度估算。这里只展示资产负债事实，暂不下现金流结论。",
            severity = FinanceAlertSeverity.WARNING
        )
    } else if (!usesDetailedCashflow) {
        alerts += FinanceAlert(
            title = "仍在使用旧版估算",
            body = "当前周期还没有已核对的日账，收入和流出暂按旧版月度估算展示，体检分仅作参考。",
            severity = FinanceAlertSeverity.WARNING
        )
    }
    if (hasFreshSnapshot && summary.assetTotal <= 0L && summary.liabilityTotal <= 0L) {
        alerts += FinanceAlert(
            title = "零余额已确认",
            body = "本月资产与负债已明确核对为 0，净资产和现金储备会按 0 计入。",
            severity = FinanceAlertSeverity.INFO
        )
    }
    if (alerts.isEmpty()) {
        alerts += FinanceAlert(
            title = "本周期干净",
            body = "${period.scopeLabel}没有明显异常。继续把收入、支出和月快照记实，别让好结果停在感觉里。",
            severity = FinanceAlertSeverity.INFO
        )
    }
    val warnings = alerts.filter { it.severity == FinanceAlertSeverity.WARNING }
    val firstInfo = alerts.firstOrNull { it.severity == FinanceAlertSeverity.INFO }
    return warnings + listOfNotNull(firstInfo)
}

private fun financeTargetDriftBody(
    period: FinanceReportPeriod,
    bucket: FinanceExpenseBucket,
    settings: FinanceSettings,
    actual: String,
    direction: String,
    target: String,
    drift: Float
): String {
    return financeTargetDriftBody(
        scope = period.scopeLabel,
        bucket = bucket,
        label = settings.labelFor(bucket),
        actual = actual,
        direction = direction,
        target = target,
        drift = drift
    )
}

private fun financeTargetDriftBody(
    scope: String,
    bucket: FinanceExpenseBucket,
    label: String,
    actual: String,
    direction: String,
    target: String,
    drift: Float
): String {
    return when (bucket) {
        FinanceExpenseBucket.BTC ->
            "${scope}${label}占收入比为 $actual，${direction}目标 $target。若长期配置逻辑没变，后面可以分批补回，不用一次拉满。"
        FinanceExpenseBucket.LEARNING ->
            "${scope}${label}占收入比为 $actual，${direction}目标 $target。给能力建设补回预算，比事后靠意志力补救稳。"
        FinanceExpenseBucket.OTHER ->
            "${scope}${label}占收入比为 $actual，${direction}目标 $target，适合重新归类，别让杂项吞掉判断。"
        FinanceExpenseBucket.DEBT,
        FinanceExpenseBucket.FOOD,
        FinanceExpenseBucket.LIVING -> if (drift > 0f) {
            "${scope}${label}占收入比为 $actual，高于目标 $target，先回看必要性、频次和是否能推迟。"
        } else {
            "${scope}${label}占收入比为 $actual，低于目标 $target，继续守住这个节奏。"
        }
    }
}

private fun FinanceProfile.nativeBuildFinanceTrendSnapshot(
    period: FinanceReportPeriod,
    referenceDate: LocalDate
): FinanceTrendSnapshot? {
    val profileJson = toNativeFinanceProfileJson() ?: return null
    val native = NativeOptimizerBridge.buildFinanceTrendSnapshot(
        profileJson = profileJson,
        period = period,
        referenceYear = referenceDate.year,
        referenceMonth = referenceDate.monthValue,
        referenceDay = referenceDate.dayOfMonth
    ) ?: return null
    return FinanceTrendSnapshot(
        incomeDelta = native.incomeDelta,
        outflowDelta = native.outflowDelta,
        netCashflowDelta = native.netCashflowDelta,
        netWorthDelta = native.netWorthDelta,
        currentRecordedDays = native.currentRecordedDays,
        previousRecordedDays = native.previousRecordedDays,
        mostOffTargetBucket = FinanceExpenseBucket.fromNativeCode(native.mostOffTargetBucketCode),
        mostOffTargetRatioDelta = native.mostOffTargetRatioDelta,
        cashflowComparisonAvailable = native.cashflowComparisonAvailable,
        netWorthComparisonAvailable = native.netWorthComparisonAvailable
    )
}

private fun FinanceProfile.nativeBuildFinanceAlerts(
    period: FinanceReportPeriod,
    referenceDate: LocalDate,
    aggregate: FinanceLedgerAggregate,
    summary: FinanceMonthSnapshotSummary
): List<FinanceAlert>? {
    val profileJson = toNativeFinanceProfileJson() ?: return null
    NativeOptimizerBridge.buildFinanceAlertRenderArgs(
        profileJson = profileJson,
        period = period,
        referenceYear = referenceDate.year,
        referenceMonth = referenceDate.monthValue,
        referenceDay = referenceDate.dayOfMonth
    )?.mapNotNull { item ->
        financeAlertFromNativeArgs(item = item)
    }?.takeIf { it.isNotEmpty() }?.let { return it }
    val plan = NativeOptimizerBridge.buildFinanceAlertPlan(
        profileJson = profileJson,
        period = period,
        referenceYear = referenceDate.year,
        referenceMonth = referenceDate.monthValue,
        referenceDay = referenceDate.dayOfMonth
    ) ?: return null
    val alerts = plan.mapNotNull { item ->
        financeAlertFromNativePlan(
            item = item,
            period = period,
            aggregate = aggregate,
            summary = summary,
            settings = settings
        )
    }
    return alerts.takeIf { it.isNotEmpty() }
}

private fun financeAlertFromNativeArgs(
    item: NativeFinanceAlertRenderArgs
): FinanceAlert? {
    return when (item.kindCode) {
        FINANCE_ALERT_KIND_INITIAL_DATA -> FinanceAlert(
            title = "先记第一笔",
            body = "风控总览会从日账和月快照自动汇总。先补一笔收支或一份月末快照，后面的趋势和提醒才会开始变准。",
            severity = FinanceAlertSeverity.INFO
        )
        FINANCE_ALERT_KIND_NEGATIVE_CASHFLOW -> FinanceAlert(
            title = "净现金流转负",
            body = "${item.scopeLabel}流出已经高过流入，先压住可推迟支出，再回头看哪个分类在放大缺口。",
            severity = FinanceAlertSeverity.WARNING
        )
        FINANCE_ALERT_KIND_LOW_DEFENSIVE_COVERAGE -> FinanceAlert(
            title = "防守余量偏薄",
            body = "按月度净流出速度折算，现金储备覆盖期不足 2 个月，最好先把缓冲垫补厚。",
            severity = FinanceAlertSeverity.WARNING
        )
        FINANCE_ALERT_KIND_LOW_RECORD_DENSITY -> FinanceAlert(
            title = "样本不足",
            body = "${item.scopeLabel}只记了 ${item.recordedDays} 天，不足以支撑高置信风控结论，体检分已自动封顶。",
            severity = FinanceAlertSeverity.WARNING
        )
        FINANCE_ALERT_KIND_TARGET_DRIFT -> {
            val bucket = FinanceExpenseBucket.fromNativeCode(item.bucketCode) ?: return null
            FinanceAlert(
                title = "${item.bucketLabel}偏离目标",
                body = financeTargetDriftBody(
                    scope = item.scopeLabel,
                    bucket = bucket,
                    label = item.bucketLabel,
                    actual = item.actualPercent,
                    direction = item.direction,
                    target = item.targetPercent,
                    drift = item.drift
                ),
                severity = FinanceAlertSeverity.WARNING
            )
        }
        FINANCE_ALERT_KIND_EMPTY_MONTH_SNAPSHOT -> FinanceAlert(
            title = "零余额已确认",
            body = "本月资产与负债已明确核对为 0，净资产和现金储备会按 0 计入。",
            severity = FinanceAlertSeverity.INFO
        )
        FINANCE_ALERT_KIND_CLEAN -> FinanceAlert(
            title = "本周期干净",
            body = "${item.scopeLabel}没有明显异常。继续把收入、支出和月快照记实，别让好结果停在感觉里。",
            severity = FinanceAlertSeverity.INFO
        )
        FINANCE_ALERT_KIND_BALANCE_SHEET_RISK -> FinanceAlert(
            title = "资产负债承压",
            body = "最新月快照显示净资产为负，或负债已接近资产规模。先停止新增高成本负债，再核对资产和欠款余额。",
            severity = FinanceAlertSeverity.WARNING
        )
        FINANCE_ALERT_KIND_STALE_MONTH_SNAPSHOT -> FinanceAlert(
            title = "月快照缺失或过期",
            body = "近 3 个月没有有效的资产负债快照，当前风险判断已按不确定性收紧。补一份月末快照后再看结论。",
            severity = FinanceAlertSeverity.WARNING
        )
        FINANCE_ALERT_KIND_TARGET_OVERCOMMITTED -> FinanceAlert(
            title = "最低承诺超配",
            body = "长期配置、成长投入和机动预留的最低承诺合计 ${formatModelRatioPercent(1f + item.drift)}，超出 ${formatModelRatioPercent(item.drift)}。请调低至可同时完成的范围。",
            severity = FinanceAlertSeverity.WARNING
        )
        FINANCE_ALERT_KIND_CASHFLOW_MISSING -> FinanceAlert(
            title = "现金流数据不足",
            body = "当前周期没有已核对的日账，也没有可用的旧版月度估算。这里只展示资产负债事实，暂不下现金流结论。",
            severity = FinanceAlertSeverity.WARNING
        )
        FINANCE_ALERT_KIND_LEGACY_CASHFLOW_ESTIMATE -> FinanceAlert(
            title = "仍在使用旧版估算",
            body = "当前周期还没有已核对的日账，收入和流出暂按旧版月度估算展示，体检分仅作参考。",
            severity = FinanceAlertSeverity.WARNING
        )
        else -> null
    }
}

private fun financeAlertFromNativePlan(
    item: NativeFinanceAlertPlanItem,
    period: FinanceReportPeriod,
    aggregate: FinanceLedgerAggregate,
    summary: FinanceMonthSnapshotSummary,
    settings: FinanceSettings
): FinanceAlert? {
    return when (item.kindCode) {
        FINANCE_ALERT_KIND_INITIAL_DATA -> FinanceAlert(
            title = "先记第一笔",
            body = "风控总览会从日账和月快照自动汇总。先补一笔收支或一份月末快照，后面的趋势和提醒才会开始变准。",
            severity = FinanceAlertSeverity.INFO
        )
        FINANCE_ALERT_KIND_NEGATIVE_CASHFLOW -> FinanceAlert(
            title = "净现金流转负",
            body = "${period.scopeLabel}流出已经高过流入，先压住可推迟支出，再回头看哪个分类在放大缺口。",
            severity = FinanceAlertSeverity.WARNING
        )
        FINANCE_ALERT_KIND_LOW_DEFENSIVE_COVERAGE -> FinanceAlert(
            title = "防守余量偏薄",
            body = "按月度净流出速度折算，现金储备覆盖期不足 2 个月，最好先把缓冲垫补厚。",
            severity = FinanceAlertSeverity.WARNING
        )
        FINANCE_ALERT_KIND_LOW_RECORD_DENSITY -> FinanceAlert(
            title = "样本不足",
            body = "${period.scopeLabel}只记了 ${aggregate.daysWithEntries} 天，不足以支撑高置信风控结论，体检分已自动封顶。",
            severity = FinanceAlertSeverity.WARNING
        )
        FINANCE_ALERT_KIND_TARGET_DRIFT -> {
            val bucket = FinanceExpenseBucket.fromNativeCode(item.bucketCode) ?: return null
            val direction = if (item.drift > 0f) "高于" else "低于"
            val actual = formatModelRatioPercent(aggregate.shareOfIncome(bucket))
            val target = formatModelRatioPercent(settings.targetFor(bucket) ?: 0f)
            FinanceAlert(
                title = "${settings.labelFor(bucket)}偏离目标",
                body = financeTargetDriftBody(
                    period = period,
                    bucket = bucket,
                    settings = settings,
                    actual = actual,
                    direction = direction,
                    target = target,
                    drift = item.drift
                ),
                severity = FinanceAlertSeverity.WARNING
            )
        }
        FINANCE_ALERT_KIND_EMPTY_MONTH_SNAPSHOT -> if (summary.assetTotal <= 0L && summary.liabilityTotal <= 0L) {
            FinanceAlert(
                title = "零余额已确认",
                body = "本月资产与负债已明确核对为 0，净资产和现金储备会按 0 计入。",
                severity = FinanceAlertSeverity.INFO
            )
        } else {
            null
        }
        FINANCE_ALERT_KIND_CLEAN -> FinanceAlert(
            title = "本周期干净",
            body = "${period.scopeLabel}没有明显异常。继续把收入、支出和月快照记实，别让好结果停在感觉里。",
            severity = FinanceAlertSeverity.INFO
        )
        FINANCE_ALERT_KIND_BALANCE_SHEET_RISK -> FinanceAlert(
            title = "资产负债承压",
            body = "最新月快照显示净资产为负，或负债已接近资产规模。先停止新增高成本负债，再核对资产和欠款余额。",
            severity = FinanceAlertSeverity.WARNING
        )
        FINANCE_ALERT_KIND_STALE_MONTH_SNAPSHOT -> FinanceAlert(
            title = "月快照缺失或过期",
            body = "近 3 个月没有有效的资产负债快照，当前风险判断已按不确定性收紧。补一份月末快照后再看结论。",
            severity = FinanceAlertSeverity.WARNING
        )
        FINANCE_ALERT_KIND_TARGET_OVERCOMMITTED -> FinanceAlert(
            title = "最低承诺超配",
            body = "长期配置、成长投入和机动预留的最低承诺合计 ${formatModelRatioPercent(1f + item.drift)}，超出 ${formatModelRatioPercent(item.drift)}。请调低至可同时完成的范围。",
            severity = FinanceAlertSeverity.WARNING
        )
        FINANCE_ALERT_KIND_CASHFLOW_MISSING -> FinanceAlert(
            title = "现金流数据不足",
            body = "当前周期没有已核对的日账，也没有可用的旧版月度估算。这里只展示资产负债事实，暂不下现金流结论。",
            severity = FinanceAlertSeverity.WARNING
        )
        FINANCE_ALERT_KIND_LEGACY_CASHFLOW_ESTIMATE -> FinanceAlert(
            title = "仍在使用旧版估算",
            body = "当前周期还没有已核对的日账，收入和流出暂按旧版月度估算展示，体检分仅作参考。",
            severity = FinanceAlertSeverity.WARNING
        )
        else -> null
    }
}

private fun FinanceProfile.toFinanceSnapshotFallback(): FinanceSnapshot {
    val safeActiveIncomeMonthly = preciseLegacyAmount("activeIncomeMonthly", activeIncomeMonthly).coerceAtLeast(0L)
    val safeAssetIncomeMonthly = preciseLegacyAmount("assetIncomeMonthly", assetIncomeMonthly).coerceAtLeast(0L)
    val safeLivingExpenseMonthly = preciseLegacyAmount("livingExpenseMonthly", livingExpenseMonthly).coerceAtLeast(0L)
    val safeLiabilityPaymentMonthly = preciseLegacyAmount("liabilityPaymentMonthly", liabilityPaymentMonthly).coerceAtLeast(0L)
    val safeCashReserve = preciseLegacyAmount("cashReserve", cashReserve).coerceAtLeast(0L)
    val safeProductiveAssetValue = preciseLegacyAmount("productiveAssetValue", productiveAssetValue).coerceAtLeast(0L)
    val safeLiabilityBalance = preciseLegacyAmount("liabilityBalance", liabilityBalance).coerceAtLeast(0L)
    val totalIncomeMonthly = saturatedFinanceSum(safeActiveIncomeMonthly, safeAssetIncomeMonthly)
    val totalOutflowMonthly = saturatedFinanceSum(safeLivingExpenseMonthly, safeLiabilityPaymentMonthly)
    val netCashflowMonthly = totalIncomeMonthly - totalOutflowMonthly
    val freedomGapMonthly = (totalOutflowMonthly - safeAssetIncomeMonthly).coerceAtLeast(0L)
    val passiveCoverageRatio = positiveNumeratorRatio(safeAssetIncomeMonthly, totalOutflowMonthly)
    val wageDependenceRatio = safeRatio(safeActiveIncomeMonthly, totalIncomeMonthly)
    val liabilityPressureRatio = positiveNumeratorRatio(safeLiabilityPaymentMonthly, totalIncomeMonthly)
    val netWorth = saturatedFinanceSum(safeProductiveAssetValue, safeCashReserve) - safeLiabilityBalance
    val defensiveBase = totalOutflowMonthly - safeAssetIncomeMonthly
    val defensiveMonths = when {
        defensiveBase <= 0L -> null
        safeCashReserve <= 0L -> 0f
        else -> safeCashReserve.toFloat() / defensiveBase.toFloat()
    }
    val assetYieldRatio = positiveNumeratorRatio(safeAssetIncomeMonthly, safeProductiveAssetValue)

    return FinanceSnapshot(
        totalIncomeMonthly = totalIncomeMonthly,
        totalOutflowMonthly = totalOutflowMonthly,
        netCashflowMonthly = netCashflowMonthly,
        freedomGapMonthly = freedomGapMonthly,
        passiveCoverageRatio = passiveCoverageRatio,
        wageDependenceRatio = wageDependenceRatio,
        liabilityPressureRatio = liabilityPressureRatio,
        netWorth = netWorth,
        defensiveMonths = defensiveMonths,
        assetYieldRatio = assetYieldRatio
    )
}

private fun FinanceProfile.toFinanceSnapshotFromDetail(referenceMonth: YearMonth): FinanceSnapshot {
    toNativeFinanceProfileJson()
        ?.let { profileJson ->
            NativeOptimizerBridge.buildDetailedFinanceSnapshot(
                profileJson = profileJson,
                referenceYear = referenceMonth.year,
                referenceMonth = referenceMonth.monthValue
            )
        }
        ?.let { return it }

    val today = LocalDate.now()
    val referenceDate = if (YearMonth.from(today) == referenceMonth) today else referenceMonth.atEndOfMonth()
    val aggregate = reportAggregateForPeriod(FinanceReportPeriod.MONTH, referenceDate)
    val summary = latestSnapshotSummaryUpTo(referenceMonth)
    val essentialOutflow = aggregate.essentialOutflowTotal
    val freedomGapMonthly = (essentialOutflow - aggregate.assetIncomeTotal).coerceAtLeast(0L)
    val defensiveBase = essentialOutflow - aggregate.assetIncomeTotal
    val defensiveMonths = when {
        defensiveBase <= 0L -> null
        summary.cashReserveTotal <= 0L -> 0f
        else -> summary.cashReserveTotal.toFloat() / defensiveBase.toFloat()
    }

    return FinanceSnapshot(
        totalIncomeMonthly = aggregate.incomeTotal,
        totalOutflowMonthly = aggregate.expenseTotal,
        netCashflowMonthly = aggregate.netCashflow,
        freedomGapMonthly = freedomGapMonthly,
        passiveCoverageRatio = positiveNumeratorRatio(aggregate.assetIncomeTotal, essentialOutflow),
        wageDependenceRatio = safeRatio(aggregate.activeIncomeTotal, aggregate.incomeTotal),
        liabilityPressureRatio = positiveNumeratorRatio(aggregate.bucketTotals.debt, aggregate.incomeTotal),
        netWorth = summary.netWorth,
        defensiveMonths = defensiveMonths,
        assetYieldRatio = positiveNumeratorRatio(aggregate.assetIncomeTotal, summary.productiveAssetTotal)
    )
}

fun FinanceSnapshot.toFinanceReportSnapshot(period: FinanceReportPeriod): FinanceReportSnapshot {
    return FinanceReportSnapshot(
        period = period,
        totalIncome = period.displayAmountFromMonthly(totalIncomeMonthly),
        totalOutflow = period.displayAmountFromMonthly(totalOutflowMonthly),
        netCashflow = period.displaySignedAmountFromMonthly(netCashflowMonthly),
        freedomGap = period.displayAmountFromMonthly(freedomGapMonthly),
        passiveCoverageRatio = passiveCoverageRatio,
        wageDependenceRatio = wageDependenceRatio,
        liabilityPressureRatio = liabilityPressureRatio,
        netWorth = netWorth,
        defensiveCoveragePeriods = period.coverageFromMonths(defensiveMonths),
        assetYieldRatio = period.yieldFromMonthlyRatio(assetYieldRatio),
        recordedDays = 0,
        defensiveCoverageUsesElapsedPeriod = false
    )
}

private fun FinanceProfile.toFinanceReportSnapshotFromDetail(
    period: FinanceReportPeriod,
    referenceDate: LocalDate
): FinanceReportSnapshot {
    toNativeFinanceProfileJson()
        ?.let { profileJson ->
            NativeOptimizerBridge.buildDetailedFinanceReportSnapshot(
                profileJson = profileJson,
                period = period,
                referenceYear = referenceDate.year,
                referenceMonth = referenceDate.monthValue,
                referenceDay = referenceDate.dayOfMonth
            )
        }
        ?.let { return it }

    val aggregate = reportAggregateForPeriod(period, referenceDate)
    val summary = latestSnapshotSummaryUpTo(YearMonth.from(referenceDate))
    val essentialOutflow = aggregate.essentialOutflowTotal
    val freedomGap = (essentialOutflow - aggregate.assetIncomeTotal).coerceAtLeast(0L)
    val defensiveBase = essentialOutflow - aggregate.assetIncomeTotal
    val defensiveCoverage = when {
        defensiveBase <= 0L -> null
        summary.cashReserveTotal <= 0L -> 0f
        else -> summary.cashReserveTotal.toFloat() / defensiveBase.toFloat()
    }
    return FinanceReportSnapshot(
        period = period,
        totalIncome = aggregate.incomeTotal,
        totalOutflow = aggregate.expenseTotal,
        netCashflow = aggregate.netCashflow,
        freedomGap = freedomGap,
        passiveCoverageRatio = positiveNumeratorRatio(aggregate.assetIncomeTotal, essentialOutflow),
        wageDependenceRatio = safeRatio(aggregate.activeIncomeTotal, aggregate.incomeTotal),
        liabilityPressureRatio = positiveNumeratorRatio(aggregate.bucketTotals.debt, aggregate.incomeTotal),
        netWorth = summary.netWorth,
        defensiveCoveragePeriods = defensiveCoverage,
        assetYieldRatio = positiveNumeratorRatio(aggregate.assetIncomeTotal, summary.productiveAssetTotal),
        recordedDays = aggregate.daysWithEntries,
        defensiveCoverageUsesElapsedPeriod = true
    )
}

fun buildFinanceNarrative(profile: FinanceProfile, snapshot: FinanceReportSnapshot): String {
    val narrativeCode = NativeOptimizerBridge.financeNarrativeCode(
        hasEntries = profile.hasEntries(),
        passiveCoverageRatio = snapshot.passiveCoverageRatio,
        totalOutflow = snapshot.totalOutflow,
        assetYieldRatio = snapshot.assetYieldRatio,
        liabilityPressureRatio = snapshot.liabilityPressureRatio,
        freedomGap = snapshot.freedomGap
    ) ?: fallbackFinanceNarrativeCode(profile, snapshot)
    return when (narrativeCode) {
        FINANCE_NARRATIVE_INITIAL_DATA -> {
            "先把第一笔收支或第一份月快照补上。钱这件事先求看清，再谈做大。"
        }

        FINANCE_NARRATIVE_PASSIVE_COVERED -> {
            "按${snapshot.period.scopeLabel}的节奏看，资产端已经能盖住流出。下一步别急着抬高生活成本，先把盈余继续买入会回款的资产。"
        }

        FINANCE_NARRATIVE_NEEDS_ASSETS -> {
            "现在主要还是你本人在上班，不是钱在上班。先把能回款的资产慢慢种出来，比只盯着收入数字更关键。"
        }

        FINANCE_NARRATIVE_LIABILITY_FIRST -> {
            "负债端还在优先拿走现金。先处理持续抽血的负担，让${snapshot.period.scopeLabel}现金流松一口气，再谈扩张，通常更像富人做法。"
        }

        FINANCE_NARRATIVE_FREEDOM_GAP -> {
            "资产回款还没接过生活开支这根接力棒。这个阶段最重要的不是做大账面，而是把${snapshot.period.scopeLabel}自由缺口一格一格压缩。"
        }

        else -> {
            "你已经在把劳动收入转换成会继续替你工作的资产。只要守住这个飞轮，这张报表会越来越像富人资产负债表，而不是高收入穷人的流水账。"
        }
    }
}

private fun fallbackFinanceNarrativeCode(profile: FinanceProfile, snapshot: FinanceReportSnapshot): Int {
    return when {
        !profile.hasEntries() -> FINANCE_NARRATIVE_INITIAL_DATA
        snapshot.passiveCoverageRatio >= 1f && snapshot.totalOutflow > 0L -> FINANCE_NARRATIVE_PASSIVE_COVERED
        snapshot.assetYieldRatio <= 0f && snapshot.passiveCoverageRatio <= 0.05f -> FINANCE_NARRATIVE_NEEDS_ASSETS
        snapshot.liabilityPressureRatio > 0.35f -> FINANCE_NARRATIVE_LIABILITY_FIRST
        snapshot.freedomGap > 0L -> FINANCE_NARRATIVE_FREEDOM_GAP
        else -> FINANCE_NARRATIVE_STABLE_CONVERSION
    }
}

fun FinanceProfile.dayLedgerOrDefault(dateKey: String): FinanceDayLedger {
    toNativeFinanceProfileJson()
        ?.let { profileJson ->
            NativeOptimizerBridge.financeDayLedgerOrDefaultJson(profileJson, dateKey)
        }
        ?.let { ledgerJson ->
            runCatching {
                financeBackupDecodeJson.decodeFromString<FinanceDayLedger>(ledgerJson)
            }.getOrNull()
        }?.let { return it }
    if (!isValidFinanceDayKey(dateKey)) {
        return FinanceDayLedger()
    }
    return dailyLedgers[dateKey] ?: FinanceDayLedger()
}

fun FinanceProfile.monthSnapshotOrDefault(monthKey: String): FinanceMonthSnapshot {
    toNativeFinanceProfileJson()
        ?.let { profileJson ->
            NativeOptimizerBridge.financeMonthSnapshotOrDefaultJson(profileJson, monthKey)
        }
        ?.let { snapshotJson ->
            runCatching {
                financeBackupDecodeJson.decodeFromString<FinanceMonthSnapshot>(snapshotJson)
            }.getOrNull()
        }?.let { return it }
    if (!isValidFinanceMonthKey(monthKey)) {
        return FinanceMonthSnapshot()
    }
    return monthlySnapshots[monthKey] ?: FinanceMonthSnapshot()
}

fun FinanceProfile.updateExpenseCategoryConfig(
    bucket: FinanceExpenseBucket,
    transform: (FinanceExpenseCategoryConfig) -> FinanceExpenseCategoryConfig
): FinanceProfile {
    return copy(settings = settings.updateExpenseCategoryConfig(bucket, transform))
}

fun FinanceSettings.updateExpenseCategoryConfig(
    bucket: FinanceExpenseBucket,
    transform: (FinanceExpenseCategoryConfig) -> FinanceExpenseCategoryConfig
): FinanceSettings {
    val sanitized = sanitized()
    val settingsJson = runCatching {
        financeBackupJson.encodeToString<FinanceSettings>(sanitized)
    }.getOrNull()
    val transformedConfig = transform(sanitized.configFor(bucket)).copy(bucket = bucket)
    val transformedJson = runCatching {
        financeBackupJson.encodeToString<FinanceExpenseCategoryConfig>(transformedConfig)
    }.getOrNull()
    if (settingsJson != null && transformedJson != null) {
        NativeOptimizerBridge.replaceFinanceExpenseCategoryConfigJson(
            settingsJson = settingsJson,
            bucketCode = bucket.nativeCode,
            configJson = transformedJson
        )?.let { updatedSettingsJson ->
            runCatching {
                financeBackupDecodeJson.decodeFromString<FinanceSettings>(updatedSettingsJson)
            }.getOrNull()
        }?.let { return it }
    }
    return copy(
        expenseCategories = FinanceExpenseBucket.values().map { currentBucket ->
            val current = sanitized.configFor(currentBucket)
            if (currentBucket == bucket) {
                transformedConfig.copy(bucket = currentBucket).sanitized()
            } else {
                current
            }
        }
    )
}

fun FinanceProfile.withDayLedger(dateKey: String, ledger: FinanceDayLedger): FinanceProfile {
    if (!isValidFinanceDayKey(dateKey)) {
        return this
    }
    val profileJson = toNativeFinanceProfileJson()
    val ledgerJson = runCatching {
        financeBackupJson.encodeToString<FinanceDayLedger>(ledger)
    }.getOrNull()
    if (profileJson != null && ledgerJson != null) {
        NativeOptimizerBridge.upsertFinanceDayLedgerJson(
            profileJson = profileJson,
            dayKey = dateKey,
            ledgerJson = ledgerJson
        )?.let { updatedJson ->
            runCatching {
                financeBackupDecodeJson.decodeFromString<FinanceProfile>(updatedJson)
            }.getOrNull()
        }?.let { return it }
    }
    val next = dailyLedgers.toMutableMap()
    val sanitizedLedger = ledger.sanitized()
    if (sanitizedLedger.hasEntries()) {
        next[dateKey] = sanitizedLedger
    } else {
        next.remove(dateKey)
    }
    return copy(dailyLedgers = next)
}

fun FinanceProfile.withMonthSnapshot(monthKey: String, snapshot: FinanceMonthSnapshot): FinanceProfile {
    if (!isValidFinanceMonthKey(monthKey)) {
        return this
    }
    val profileJson = toNativeFinanceProfileJson()
    val snapshotJson = runCatching {
        financeBackupJson.encodeToString<FinanceMonthSnapshot>(snapshot)
    }.getOrNull()
    if (profileJson != null && snapshotJson != null) {
        NativeOptimizerBridge.upsertFinanceMonthSnapshotJson(
            profileJson = profileJson,
            monthKey = monthKey,
            snapshotJson = snapshotJson
        )?.let { updatedJson ->
            runCatching {
                financeBackupDecodeJson.decodeFromString<FinanceProfile>(updatedJson)
            }.getOrNull()
        }?.let { return it }
    }
    val next = monthlySnapshots.toMutableMap()
    val sanitizedSnapshot = snapshot.sanitized()
    if (sanitizedSnapshot.hasEntries()) {
        next[monthKey] = sanitizedSnapshot
    } else {
        next.remove(monthKey)
    }
    return copy(monthlySnapshots = next)
}

fun FinanceDayLedger.toAggregate(): FinanceLedgerAggregate {
    val visibleIncomes = visibleIncomes()
    val visibleExpenses = visibleExpenses()
    NativeOptimizerBridge.aggregateFinanceDayLedger(
        incomeKindCodes = IntArray(visibleIncomes.size) { index -> visibleIncomes[index].kind.nativeCode },
        incomeAmounts = LongArray(visibleIncomes.size) { index -> visibleIncomes[index].preciseAmount() },
        expenseBucketCodes = IntArray(visibleExpenses.size) { index -> visibleExpenses[index].bucket.nativeCode },
        expenseAmounts = LongArray(visibleExpenses.size) { index -> visibleExpenses[index].preciseAmount() },
        isConfirmed = confirmedAtEpochMillis > 0L
    )?.let { return it }

    var activeIncomeTotal = 0L
    var assetIncomeTotal = 0L
    var otherIncomeTotal = 0L
    visibleIncomes.forEach { entry ->
        val amount = entry.preciseAmount().coerceAtLeast(0L)
        when (entry.kind) {
            FinanceIncomeKind.ACTIVE -> activeIncomeTotal = saturatedFinanceAdd(activeIncomeTotal, amount)
            FinanceIncomeKind.ASSET -> assetIncomeTotal = saturatedFinanceAdd(assetIncomeTotal, amount)
            FinanceIncomeKind.OTHER -> otherIncomeTotal = saturatedFinanceAdd(otherIncomeTotal, amount)
        }
    }
    val buckets = visibleExpenses.fold(FinanceBucketTotals()) { acc, entry ->
        acc.add(entry.bucket, entry.preciseAmount().coerceAtLeast(0L))
    }
    val hasData = activeIncomeTotal > 0L || assetIncomeTotal > 0L || otherIncomeTotal > 0L ||
        buckets.total > 0L || confirmedAtEpochMillis > 0L
    return FinanceLedgerAggregate(
        activeIncomeTotal = activeIncomeTotal,
        assetIncomeTotal = assetIncomeTotal,
        otherIncomeTotal = otherIncomeTotal,
        bucketTotals = buckets,
        daysWithEntries = if (hasData) 1 else 0
    )
}

fun FinanceMonthSnapshot.toSummary(): FinanceMonthSnapshotSummary {
    val visibleAssets = visibleAssets()
    val visibleLiabilities = visibleLiabilities()
    NativeOptimizerBridge.summarizeFinanceMonthSnapshot(
        assetKindCodes = IntArray(visibleAssets.size) { index -> visibleAssets[index].kind.nativeCode },
        assetAmounts = LongArray(visibleAssets.size) { index -> visibleAssets[index].preciseAmount() },
        liabilityAmounts = LongArray(visibleLiabilities.size) { index -> visibleLiabilities[index].preciseAmount() }
    )?.let { return it }

    val assetTotal = visibleAssets.fold(0L) { acc, entry -> saturatedFinanceAdd(acc, entry.preciseAmount()) }
    val liabilityTotal = visibleLiabilities.fold(0L) { acc, entry -> saturatedFinanceAdd(acc, entry.preciseAmount()) }
    val cashReserveTotal = visibleAssets.fold(0L) { acc, entry ->
        if (entry.kind == FinanceNamedAmountKind.CASH_RESERVE) {
            saturatedFinanceAdd(acc, entry.preciseAmount())
        } else {
            acc
        }
    }
    val productiveAssetTotal = visibleAssets.fold(0L) { acc, entry ->
        if (entry.kind == FinanceNamedAmountKind.PRODUCTIVE_ASSET) {
            saturatedFinanceAdd(acc, entry.preciseAmount())
        } else {
            acc
        }
    }
    return FinanceMonthSnapshotSummary(
        assetTotal = assetTotal,
        liabilityTotal = liabilityTotal,
        cashReserveTotal = cashReserveTotal,
        productiveAssetTotal = productiveAssetTotal
    )
}

fun FinanceProfile.aggregateMonthLedger(
    monthKey: String,
    referenceDate: LocalDate? = null
): FinanceLedgerAggregate {
    if (!isValidFinanceMonthKey(monthKey)) {
        return FinanceLedgerAggregate()
    }
    val month = YearMonth.parse(monthKey)
    val periodStart = month.atDay(1)
    val periodEnd = month.atEndOfMonth()
    val today = LocalDate.now()
    val requestedReference = referenceDate ?: if (today in periodStart..periodEnd) {
        today
    } else {
        periodEnd
    }
    val effectiveReference = requestedReference.coerceIn(periodStart, periodEnd)
    nativeAggregateFinanceLedgers(
        period = FinanceReportPeriod.MONTH,
        referenceDate = effectiveReference
    )?.let { return it }

    return aggregateLedgers { key ->
        isValidFinanceDayKey(key) &&
            key.startsWith("$monthKey-") &&
            key <= effectiveReference.toString()
    }
}

fun FinanceProfile.aggregateQuarterLedger(
    year: Int,
    quarter: Int,
    referenceDate: LocalDate? = null
): FinanceLedgerAggregate {
    if (year <= 0 || quarter !in 1..4) {
        return FinanceLedgerAggregate()
    }
    val firstMonth = ((quarter - 1) * 3) + 1
    val periodStart = LocalDate.of(year, firstMonth, 1)
    val periodEnd = YearMonth.of(year, firstMonth + 2).atEndOfMonth()
    val today = LocalDate.now()
    val requestedReference = referenceDate ?: if (today in periodStart..periodEnd) {
        today
    } else {
        periodEnd
    }
    val effectiveReference = requestedReference.coerceIn(periodStart, periodEnd)
    nativeAggregateFinanceLedgers(
        period = FinanceReportPeriod.QUARTER,
        referenceDate = effectiveReference
    )?.let { return it }

    return aggregateLedgers { key ->
        if (!FINANCE_DAY_KEY_REGEX.matches(key)) {
            false
        } else {
            val parsed = runCatching { LocalDate.parse(key) }.getOrNull()
            parsed != null &&
                parsed <= effectiveReference &&
                parsed.year == year &&
                (((parsed.monthValue - 1) / 3) + 1) == quarter
        }
    }
}

fun FinanceProfile.aggregateYearLedger(
    year: Int,
    referenceDate: LocalDate? = null
): FinanceLedgerAggregate {
    if (year <= 0) {
        return FinanceLedgerAggregate()
    }
    val periodStart = LocalDate.of(year, 1, 1)
    val periodEnd = LocalDate.of(year, 12, 31)
    val today = LocalDate.now()
    val requestedReference = referenceDate ?: if (today in periodStart..periodEnd) {
        today
    } else {
        periodEnd
    }
    val effectiveReference = requestedReference.coerceIn(periodStart, periodEnd)
    nativeAggregateFinanceLedgers(
        period = FinanceReportPeriod.YEAR,
        referenceDate = effectiveReference
    )?.let { return it }

    return aggregateLedgers { key ->
        isValidFinanceDayKey(key) &&
            key <= effectiveReference.toString() &&
            key.substring(0, 4).toIntOrNull() == year
    }
}

fun FinanceProfile.yearNetWorthSummary(
    year: Int,
    referenceMonth: YearMonth
): FinanceYearNetWorthSummary {
    if (year <= 0 || referenceMonth.year != year) {
        return FinanceYearNetWorthSummary()
    }
    toNativeFinanceProfileJson()
        ?.let { profileJson ->
            NativeOptimizerBridge.yearNetWorthSummary(profileJson, year, referenceMonth.monthValue)
        }
        ?.let { values ->
            return FinanceYearNetWorthSummary(
                openingNetWorth = values[0],
                closingNetWorth = values[1],
                openingMonthCode = values[2].toInt(),
                closingMonthCode = values[3].toInt(),
                hasCalendarYearOpening = values[4] != 0L
            )
        }
    val keys = monthlySnapshots.entries
        .filter { (key, snapshot) ->
            isValidFinanceMonthKey(key) &&
                key <= referenceMonth.toString() &&
                key.substring(0, 4).toIntOrNull() == year &&
                snapshot.hasVisibleFinancialEntries()
        }
        .map { (key, _) -> key }
        .sorted()
    if (keys.isEmpty()) {
        return FinanceYearNetWorthSummary()
    }
    val priorOpeningKey = if (year > 1) {
        latestSnapshotMonthKeyUpTo(YearMonth.of(year - 1, 12))
    } else {
        null
    }
    val openingKey = priorOpeningKey ?: keys.first()
    val closingKey = keys.last()
    val opening = monthlySnapshots[openingKey].orEmptyMonthSnapshot().toSummary().netWorth
    val closing = monthlySnapshots[closingKey].orEmptyMonthSnapshot().toSummary().netWorth
    return FinanceYearNetWorthSummary(
        openingNetWorth = opening,
        closingNetWorth = closing,
        openingMonthCode = openingKey.replace("-", "").toIntOrNull() ?: 0,
        closingMonthCode = closingKey.replace("-", "").toIntOrNull() ?: 0,
        hasCalendarYearOpening = priorOpeningKey != null
    )
}

fun FinanceProfile.latestSnapshotMonthKeyUpTo(referenceMonth: YearMonth): String? {
    toNativeFinanceProfileJson()
        ?.let { profileJson -> NativeOptimizerBridge.latestSnapshotMonthKeyUpTo(profileJson, referenceMonth.toString()) }
        ?.let { return it }
    return monthlySnapshots.keys
        .asSequence()
        .filter(::isValidFinanceMonthKey)
        .filter { key -> key <= referenceMonth.toString() }
        .filter { key -> monthlySnapshots[key]?.hasVisibleFinancialEntries() == true }
        .sortedDescending()
        .firstOrNull()
}

fun FinanceProfile.latestSnapshotSummaryUpTo(referenceMonth: YearMonth): FinanceMonthSnapshotSummary {
    val monthKey = latestSnapshotMonthKeyUpTo(referenceMonth)
        ?: return if (hasLegacyBalanceSheetBaseline()) {
            legacyBalanceSheetSummary()
        } else {
            FinanceMonthSnapshotSummary()
        }
    return monthlySnapshots[monthKey].orEmptyMonthSnapshot().toSummary()
}

fun FinanceProfile.previousRecordedDayKey(beforeDayKey: String): String? {
    toNativeFinanceProfileJson()
        ?.let { profileJson -> NativeOptimizerBridge.previousRecordedDayKey(profileJson, beforeDayKey) }
        ?.let { return it }
    return dailyLedgers.keys
        .asSequence()
        .filter(::isValidFinanceDayKey)
        .filter { key -> key < beforeDayKey }
        .filter { key -> dailyLedgers[key]?.hasRecordedFinanceDay() == true }
        .sortedDescending()
        .firstOrNull()
}

fun FinanceProfile.previousRecordedMonthKey(beforeMonthKey: String): String? {
    toNativeFinanceProfileJson()
        ?.let { profileJson -> NativeOptimizerBridge.previousRecordedMonthKey(profileJson, beforeMonthKey) }
        ?.let { return it }
    return monthlySnapshots.keys
        .asSequence()
        .filter(::isValidFinanceMonthKey)
        .filter { key -> key < beforeMonthKey }
        .filter { key -> monthlySnapshots[key]?.hasVisibleFinancialEntries() == true }
        .sortedDescending()
        .firstOrNull()
}

fun buildFinanceLedgerHint(
    period: FinanceReportPeriod,
    aggregate: FinanceLedgerAggregate,
    yearNetWorthSummary: FinanceYearNetWorthSummary = FinanceYearNetWorthSummary(),
    settings: FinanceSettings = FinanceSettings()
): String {
    if (period == FinanceReportPeriod.YEAR && !yearNetWorthSummary.hasComparison) {
        return "至少补两个月的资产负债快照，才能判断净资产变化；当前不作全年结论。"
    }
    if (period == FinanceReportPeriod.YEAR && !yearNetWorthSummary.hasCalendarYearOpening) {
        return "净资产只覆盖 ${yearNetWorthSummary.openingMonthLabel} 至 ${yearNetWorthSummary.closingMonthLabel} 的快照区间，不作为全年结论。"
    }
    val targetShares = FloatArray(FinanceExpenseBucket.primaryBuckets.size) { index ->
        settings.targetFor(FinanceExpenseBucket.primaryBuckets[index]) ?: Float.NaN
    }
    val code = NativeOptimizerBridge.evaluateFinanceLedgerHintWithTargets(
        period = period,
        incomeTotal = aggregate.incomeTotal,
        expenseTotal = aggregate.expenseTotal,
        debtTotal = aggregate.bucketTotals.debt,
        foodTotal = aggregate.bucketTotals.food,
        btcTotal = aggregate.bucketTotals.btc,
        livingTotal = aggregate.bucketTotals.living,
        learningTotal = aggregate.bucketTotals.learning,
        daysWithEntries = aggregate.daysWithEntries,
        netCashflow = aggregate.netCashflow,
        openingNetWorth = yearNetWorthSummary.openingNetWorth,
        closingNetWorth = yearNetWorthSummary.closingNetWorth,
        targetShares = targetShares
    ) ?: fallbackFinanceLedgerHintCode(
        period = period,
        aggregate = aggregate,
        yearNetWorthSummary = yearNetWorthSummary,
        settings = settings
    )
    val targetSummary = settings.targetSummary()
    val debtLabel = settings.labelFor(FinanceExpenseBucket.DEBT)
    val foodLabel = settings.labelFor(FinanceExpenseBucket.FOOD)
    val btcLabel = settings.labelFor(FinanceExpenseBucket.BTC)
    val learningLabel = settings.labelFor(FinanceExpenseBucket.LEARNING)

    return when (period) {
        FinanceReportPeriod.DAY -> when (code) {
            FINANCE_LEDGER_HINT_STRUCTURE_GOOD -> if (targetSummary.isNotBlank()) {
                "今天的支出结构已经比较接近你设定的目标比例：$targetSummary。"
            } else {
                "今天的支出结构已经比较顺了，继续按这个节奏记下去。"
            }
            FINANCE_LEDGER_HINT_DEBT_HIGH -> "${debtLabel}占比偏高，短期可以接受，但别再给负债找新的入口。"
            FINANCE_LEDGER_HINT_BTC_LOW -> "${btcLabel}明显偏低，如果长期逻辑没变，后面几天可以慢慢补回来。"
            FINANCE_LEDGER_HINT_LEARNING_LOW -> "今天几乎没给${learningLabel}留预算，后面可以再主动一点。"
            FINANCE_LEDGER_HINT_FOOD_HIGH -> "${foodLabel}今天偏高，回头看一眼是不是情绪化下单。"
            FINANCE_LEDGER_HINT_TRIM_EXPENSE -> "结构还有优化空间，把低效流出往真正重要的分类上挪。"
            else -> "先把今天的收入和支出记完整，底稿才会开始说真话。"
        }

        FinanceReportPeriod.MONTH -> when (code) {
            FINANCE_LEDGER_HINT_STRUCTURE_GOOD -> "这个月的结构已经开始顺了，接下来重点看净现金流能不能稳定留下来。"
            FINANCE_LEDGER_HINT_DEBT_HIGH -> "本月${debtLabel}占比偏高，先把高压负担往下压，比扩张更重要。"
            FINANCE_LEDGER_HINT_BTC_LOW -> "本月${btcLabel}低于目标线，后面几周可以逐步补足。"
            FINANCE_LEDGER_HINT_LEARNING_LOW -> "这个月${learningLabel}偏少，别只顾着挣钱，也要顾着升级赚钱的能力。"
            FINANCE_LEDGER_HINT_FOOD_HIGH -> "本月${foodLabel}偏高，适合回看几次最不必要的消费。"
            FINANCE_LEDGER_HINT_TRIM_EXPENSE -> "本月结构还不够利落，先给真正重要的项目腾位置。"
            else -> "这个月先记满一些天数，再看结构偏差，判断会更准。"
        }

        FinanceReportPeriod.QUARTER -> when (code) {
            FINANCE_LEDGER_HINT_QUARTER_GOOD -> "这个季度现金流转正，重点分类也基本守住了目标线，势头是对的。"
            FINANCE_LEDGER_HINT_QUARTER_DEBT_HIGH -> "这个季度${debtLabel}压力还是重了些，先停掉不必要的大件冲动。"
            FINANCE_LEDGER_HINT_QUARTER_MIXED -> "季度表现中规中矩，挑一两个月深挖，往往比泛泛复盘更有用。"
            else -> "先把这个季度的日账本记实，再来看趋势，结论才站得住。"
        }

        FinanceReportPeriod.YEAR -> when (code) {
            FINANCE_LEDGER_HINT_YEAR_UP -> "本年度记录期内净现金流和净资产都往上走，底盘正在变厚。"
            FINANCE_LEDGER_HINT_YEAR_CASHFLOW_WEAK -> "净资产没明显下滑，但现金流不够漂亮，说明底盘还不够稳。"
            FINANCE_LEDGER_HINT_YEAR_DOWN -> "本年度记录期内净资产回撤了，建议挑关键月份重看。"
            FINANCE_LEDGER_HINT_YEAR_TARGET -> "本年度记录期内现金流与净资产还没有一起转好。"
            else -> "把这一年的日账本和月快照补齐，年报才会有说服力。"
        }
    }
}

fun defaultFinanceExpenseCategoryConfigs(): List<FinanceExpenseCategoryConfig> {
    NativeOptimizerBridge.defaultFinanceExpenseCategoryConfigsJson()
        ?.let { configsJson ->
            runCatching {
                financeBackupDecodeJson.decodeFromString<List<FinanceExpenseCategoryConfig>>(configsJson)
            }.getOrNull()
        }
        ?.takeIf { it.size == FinanceExpenseBucket.values().size }
        ?.let { return it }
    val nativeDefaults = FinanceExpenseBucket.values().mapNotNull { bucket ->
        NativeOptimizerBridge.defaultFinanceExpenseCategoryConfigJson(bucket.nativeCode)
            ?.let { configJson ->
                runCatching {
                    financeBackupDecodeJson.decodeFromString<FinanceExpenseCategoryConfig>(configJson)
                }.getOrNull()
            }
    }
    if (nativeDefaults.size == FinanceExpenseBucket.values().size) {
        return nativeDefaults
    }
    return FinanceExpenseBucket.values().map { bucket ->
        FinanceExpenseCategoryConfig(
            bucket = bucket,
            label = bucket.label,
            targetShareOfIncome = bucket.targetShareOfIncome
        )
    }
}

fun defaultFinanceExpenseEntries(): List<FinanceExpenseEntry> {
    NativeOptimizerBridge.defaultFinanceExpenseEntriesJson()
        ?.let { entriesJson ->
            runCatching {
                financeBackupDecodeJson.decodeFromString<List<FinanceExpenseEntry>>(entriesJson)
            }.getOrNull()
        }
        ?.takeIf { it.isNotEmpty() }
        ?.let { return it }
    val fallback = listOf(
        FinanceExpenseEntry(name = "\u503a\u52a1\u538b\u964d", bucket = FinanceExpenseBucket.DEBT),
        FinanceExpenseEntry(name = "\u65e5\u5e38\u6d88\u8d39", bucket = FinanceExpenseBucket.FOOD),
        FinanceExpenseEntry(name = "\u56fa\u5b9a\u652f\u51fa", bucket = FinanceExpenseBucket.LIVING),
        FinanceExpenseEntry(name = "\u957f\u671f\u914d\u7f6e", bucket = FinanceExpenseBucket.BTC),
        FinanceExpenseEntry(name = "\u6210\u957f\u6295\u5165", bucket = FinanceExpenseBucket.LEARNING)
    )
    NativeOptimizerBridge.financeDefaultTemplateKindCodes(0)
        ?.takeIf { it.size == fallback.size }
        ?.map { code -> FinanceExpenseBucket.fromNativeCode(code) ?: FinanceExpenseBucket.OTHER }
        ?.let { buckets ->
            return fallback.mapIndexed { index, entry -> entry.copy(bucket = buckets[index]) }
        }
    return fallback
}

fun defaultFinanceIncomeEntries(): List<FinanceIncomeEntry> {
    NativeOptimizerBridge.defaultFinanceIncomeEntriesJson()
        ?.let { entriesJson ->
            runCatching {
                financeBackupDecodeJson.decodeFromString<List<FinanceIncomeEntry>>(entriesJson)
            }.getOrNull()
        }
        ?.takeIf { it.isNotEmpty() }
        ?.let { return it }
    val fallback = listOf(
        FinanceIncomeEntry(name = "工资", kind = FinanceIncomeKind.ACTIVE),
        FinanceIncomeEntry(name = "副业收入", kind = FinanceIncomeKind.ACTIVE),
        FinanceIncomeEntry(name = "分红 / 利息", kind = FinanceIncomeKind.ASSET),
        FinanceIncomeEntry(name = "其他收入", kind = FinanceIncomeKind.OTHER)
    )
    NativeOptimizerBridge.financeDefaultTemplateKindCodes(1)
        ?.takeIf { it.size == fallback.size }
        ?.map { code -> FinanceIncomeKind.fromNativeCode(code) ?: FinanceIncomeKind.ACTIVE }
        ?.let { kinds ->
            return fallback.mapIndexed { index, entry -> entry.copy(kind = kinds[index]) }
        }
    return fallback
}

fun defaultFinanceAssetEntries(): List<FinanceNamedAmountEntry> {
    NativeOptimizerBridge.defaultFinanceAssetEntriesJson()
        ?.let { entriesJson ->
            runCatching {
                financeBackupDecodeJson.decodeFromString<List<FinanceNamedAmountEntry>>(entriesJson)
            }.getOrNull()
        }
        ?.takeIf { it.isNotEmpty() }
        ?.let { return it }
    val fallback = listOf(
        FinanceNamedAmountEntry(name = "现金与活期存款", kind = FinanceNamedAmountKind.CASH_RESERVE),
        FinanceNamedAmountEntry(name = "股票 基金 加密资产", kind = FinanceNamedAmountKind.PRODUCTIVE_ASSET),
        FinanceNamedAmountEntry(name = "可出租房产净值", kind = FinanceNamedAmountKind.PRODUCTIVE_ASSET),
        FinanceNamedAmountEntry(name = "其他资产", kind = FinanceNamedAmountKind.OTHER_ASSET)
    )
    NativeOptimizerBridge.financeDefaultTemplateKindCodes(2)
        ?.takeIf { it.size == fallback.size }
        ?.map { code -> FinanceNamedAmountKind.fromNativeCode(code) ?: FinanceNamedAmountKind.OTHER_ASSET }
        ?.let { kinds ->
            return fallback.mapIndexed { index, entry -> entry.copy(kind = kinds[index]) }
        }
    return fallback
}

fun defaultFinanceLiabilityEntries(): List<FinanceNamedAmountEntry> {
    NativeOptimizerBridge.defaultFinanceLiabilityEntriesJson()
        ?.let { entriesJson ->
            runCatching {
                financeBackupDecodeJson.decodeFromString<List<FinanceNamedAmountEntry>>(entriesJson)
            }.getOrNull()
        }
        ?.takeIf { it.isNotEmpty() }
        ?.let { return it }
    val fallback = listOf(
        FinanceNamedAmountEntry(name = "房贷 / 租流负债", kind = FinanceNamedAmountKind.LIABILITY_BALANCE),
        FinanceNamedAmountEntry(name = "信用卡欠款", kind = FinanceNamedAmountKind.LIABILITY_BALANCE),
        FinanceNamedAmountEntry(name = "消费贷款 / 借呗花呗", kind = FinanceNamedAmountKind.LIABILITY_BALANCE),
        FinanceNamedAmountEntry(name = "个人债务", kind = FinanceNamedAmountKind.OTHER_LIABILITY)
    )
    NativeOptimizerBridge.financeDefaultTemplateKindCodes(3)
        ?.takeIf { it.size == fallback.size }
        ?.map { code -> FinanceNamedAmountKind.fromNativeCode(code) ?: FinanceNamedAmountKind.OTHER_LIABILITY }
        ?.let { kinds ->
            return fallback.mapIndexed { index, entry -> entry.copy(kind = kinds[index]) }
        }
    return fallback
}

fun financeAssetKinds(): List<FinanceNamedAmountKind> {
    NativeOptimizerBridge.financeAssetKindCodes()
        ?.asIterable()
        ?.mapNotNull { code -> FinanceNamedAmountKind.fromNativeCode(code) }
        ?.takeIf { it.isNotEmpty() }
        ?.let { return it }
    return listOf(
        FinanceNamedAmountKind.CASH_RESERVE,
        FinanceNamedAmountKind.PRODUCTIVE_ASSET,
        FinanceNamedAmountKind.OTHER_ASSET
    )
}

fun financeLiabilityKinds(): List<FinanceNamedAmountKind> {
    NativeOptimizerBridge.financeLiabilityKindCodes()
        ?.asIterable()
        ?.mapNotNull { code -> FinanceNamedAmountKind.fromNativeCode(code) }
        ?.takeIf { it.isNotEmpty() }
        ?.let { return it }
    return listOf(
        FinanceNamedAmountKind.LIABILITY_BALANCE,
        FinanceNamedAmountKind.OTHER_LIABILITY
    )
}

fun FinanceProfile.recentIncomeTemplates(limit: Int = 4): List<FinanceIncomeEntry> {
    nativeRecentIncomeTemplates(limit)?.let { return it }

    return dailyLedgers.entries
        .asSequence()
        .sortedByDescending { (key, _) -> key }
        .flatMap { (_, ledger) -> ledger.visibleIncomes().asSequence() }
        .filter { it.name.isNotBlank() }
        .distinctBy { it.kind to it.name.lowercase(Locale.ROOT) }
        .take(limit)
        .map(FinanceIncomeEntry::asNewTemplate)
        .toList()
}

fun FinanceProfile.recentExpenseTemplates(limit: Int = 5): List<FinanceExpenseEntry> {
    nativeRecentExpenseTemplates(limit)?.let { return it }

    return dailyLedgers.entries
        .asSequence()
        .sortedByDescending { (key, _) -> key }
        .flatMap { (_, ledger) -> ledger.visibleExpenses().asSequence() }
        .filter { it.name.isNotBlank() }
        .distinctBy { it.bucket to it.name.lowercase(Locale.ROOT) }
        .take(limit)
        .map(FinanceExpenseEntry::asNewTemplate)
        .toList()
}

private fun FinanceProfile.nativeRecentIncomeTemplates(limit: Int): List<FinanceIncomeEntry>? {
    if (limit <= 0 || dailyLedgers.isEmpty()) {
        return null
    }
    val entries = mutableListOf<FinanceIncomeEntry>()
    val dayCodes = mutableListOf<Int>()
    dailyLedgers.entries
        .forEach { (key, ledger) ->
            val dayCode = key.toFinanceDayCodeOrNull() ?: return@forEach
            ledger.visibleIncomes().forEach { entry ->
                entries += entry
                dayCodes += dayCode
            }
        }
    if (entries.isEmpty()) {
        return emptyList()
    }
    return NativeOptimizerBridge.recentFinanceTemplateIndices(
        dayCodes = dayCodes.toIntArray(),
        kindCodes = IntArray(entries.size) { index -> entries[index].kind.nativeCode },
        names = Array(entries.size) { index -> entries[index].name },
        limit = limit
    )?.let { indices ->
        buildList {
            indices.forEach { index ->
                entries.getOrNull(index)?.asNewTemplate()?.let(::add)
            }
        }
    }
}

private fun FinanceProfile.nativeRecentExpenseTemplates(limit: Int): List<FinanceExpenseEntry>? {
    if (limit <= 0 || dailyLedgers.isEmpty()) {
        return null
    }
    val entries = mutableListOf<FinanceExpenseEntry>()
    val dayCodes = mutableListOf<Int>()
    dailyLedgers.entries
        .forEach { (key, ledger) ->
            val dayCode = key.toFinanceDayCodeOrNull() ?: return@forEach
            ledger.visibleExpenses().forEach { entry ->
                entries += entry
                dayCodes += dayCode
            }
        }
    if (entries.isEmpty()) {
        return emptyList()
    }
    return NativeOptimizerBridge.recentFinanceTemplateIndices(
        dayCodes = dayCodes.toIntArray(),
        kindCodes = IntArray(entries.size) { index -> entries[index].bucket.nativeCode },
        names = Array(entries.size) { index -> entries[index].name },
        limit = limit
    )?.let { indices ->
        buildList {
            indices.forEach { index ->
                entries.getOrNull(index)?.asNewTemplate()?.let(::add)
            }
        }
    }
}

fun FinanceProfile.previousRecordedDayLedger(beforeDayKey: String): FinanceDayLedger? {
    val previousKey = previousRecordedDayKey(beforeDayKey) ?: return null
    return dailyLedgers[previousKey]
}

fun FinanceProfile.previousRecordedMonthSnapshot(beforeMonthKey: String): FinanceMonthSnapshot? {
    val previousKey = previousRecordedMonthKey(beforeMonthKey) ?: return null
    return monthlySnapshots[previousKey]
}

fun FinanceSettings.configFor(bucket: FinanceExpenseBucket): FinanceExpenseCategoryConfig {
    runCatching {
        financeBackupJson.encodeToString<FinanceSettings>(this)
    }.getOrNull()
        ?.let { settingsJson ->
            NativeOptimizerBridge.financeSettingsConfigForJson(
                settingsJson = settingsJson,
                bucketCode = bucket.nativeCode
            )
        }
        ?.let { configJson ->
            runCatching {
                financeBackupDecodeJson.decodeFromString<FinanceExpenseCategoryConfig>(configJson)
            }.getOrNull()
        }?.let { return it }
    return sanitized().expenseCategories.firstOrNull { it.bucket == bucket }
        ?: NativeOptimizerBridge.defaultFinanceExpenseCategoryConfigJson(bucket.nativeCode)
            ?.let { configJson ->
                runCatching {
                    financeBackupDecodeJson.decodeFromString<FinanceExpenseCategoryConfig>(configJson)
                }.getOrNull()
            }
        ?: FinanceExpenseCategoryConfig(
            bucket = bucket,
            label = bucket.label,
            targetShareOfIncome = bucket.targetShareOfIncome
        )
}

fun FinanceSettings.labelFor(bucket: FinanceExpenseBucket): String = configFor(bucket).label

fun FinanceSettings.targetFor(bucket: FinanceExpenseBucket): Float? = configFor(bucket).targetShareOfIncome

fun FinanceSettings.minimumTargetTotal(): Float {
    return listOf(
        FinanceExpenseBucket.BTC,
        FinanceExpenseBucket.LEARNING,
        FinanceExpenseBucket.OTHER
    ).sumOf { bucket -> (targetFor(bucket) ?: 0f).toDouble() }.toFloat()
}

fun FinanceSettings.targetOvercommit(): Float = (minimumTargetTotal() - 1f).coerceAtLeast(0f)

private fun FinanceExpenseBucket.targetConstraintPrefix(): String = when (this) {
    FinanceExpenseBucket.DEBT,
    FinanceExpenseBucket.FOOD,
    FinanceExpenseBucket.LIVING -> "≤"
    FinanceExpenseBucket.BTC,
    FinanceExpenseBucket.LEARNING -> "≥"
    FinanceExpenseBucket.OTHER -> "≈"
}

fun FinanceExpenseBucket.targetConstraintLabel(): String = when (this) {
    FinanceExpenseBucket.DEBT,
    FinanceExpenseBucket.FOOD,
    FinanceExpenseBucket.LIVING -> "占收入上限 %"
    FinanceExpenseBucket.BTC,
    FinanceExpenseBucket.LEARNING -> "占收入下限 %"
    FinanceExpenseBucket.OTHER -> "占收入目标 %"
}

fun FinanceSettings.targetSummary(): String {
    val targetBuckets = FinanceExpenseBucket.values()
    NativeOptimizerBridge.financeSettingsTargetSummary(
        bucketCodes = IntArray(targetBuckets.size) { index ->
            targetBuckets[index].nativeCode
        },
        labels = Array(targetBuckets.size) { index ->
            labelFor(targetBuckets[index])
        },
        targetShares = FloatArray(targetBuckets.size) { index ->
            targetFor(targetBuckets[index]) ?: Float.NaN
        }
    )?.let { return it }
    return targetBuckets
        .mapNotNull { bucket ->
            val target = targetFor(bucket) ?: return@mapNotNull null
            "${labelFor(bucket)} ${bucket.targetConstraintPrefix()}${formatModelRatioPercent(target)}"
        }
        .joinToString(" / ")
}

fun FinanceSettings.sanitized(): FinanceSettings {
    return copy(
        expenseCategories = expenseCategories.map(FinanceExpenseCategoryConfig::sanitized)
    )
}

fun FinanceProfile.toAndroidRiskProfileJson(): String? = toNativeFinanceProfileJson()

private fun FinanceProfile.toNativeFinanceProfileJson(): String? {
    return runCatching { financeBackupJson.encodeToString(this) }.getOrNull()
}

internal fun InputStream.readFinanceBackupUtf8Limited(): String {
    val output = ByteArrayOutputStream()
    val buffer = ByteArray(DEFAULT_BUFFER_SIZE)
    var total = 0L
    while (true) {
        val count = read(buffer)
        if (count < 0) break
        if (count == 0) continue
        total += count.toLong()
        if (total > MAX_FINANCE_BACKUP_BYTES.toLong()) {
            throw FinanceBackupImportException(
                FinanceBackupImportFailure.FILE_TOO_LARGE,
                "Finance backup exceeds the byte limit."
            )
        }
        output.write(buffer, 0, count)
    }
    return output.toString(Charsets.UTF_8.name())
}

private fun validateFinanceBackupRawComplexity(raw: String) {
    if (raw.length > MAX_FINANCE_BACKUP_BYTES) {
        throw FinanceBackupImportException(
            FinanceBackupImportFailure.FILE_TOO_LARGE,
            "Finance backup exceeds the character limit."
        )
    }
    var inString = false
    var escaped = false
    var depth = 0
    var containers = 0
    raw.forEach { character ->
        if (inString) {
            when {
                escaped -> escaped = false
                character == '\\' -> escaped = true
                character == '"' -> inString = false
            }
        } else {
            when (character) {
                '"' -> inString = true
                '{', '[' -> {
                    depth += 1
                    containers += 1
                    if (depth > MAX_FINANCE_BACKUP_JSON_DEPTH || containers > MAX_FINANCE_BACKUP_JSON_CONTAINERS) {
                        throw FinanceBackupImportException(
                            FinanceBackupImportFailure.CONTENT_TOO_COMPLEX,
                            "Finance backup JSON is too complex."
                        )
                    }
                }
                '}', ']' -> {
                    depth -= 1
                    if (depth < 0) {
                        throw FinanceBackupImportException(
                            FinanceBackupImportFailure.INVALID_FORMAT,
                            "Finance backup JSON is malformed."
                        )
                    }
                }
            }
        }
    }
    if (inString || depth != 0) {
        throw FinanceBackupImportException(
            FinanceBackupImportFailure.INVALID_FORMAT,
            "Finance backup JSON is incomplete."
        )
    }
}

private fun FinanceProfile.validateFinanceBackupImportShape(): FinanceProfile {
    requireValidFinancePrecision()
    if (
        dailyLedgers.size > MAX_FINANCE_BACKUP_DAY_LEDGERS ||
        monthlySnapshots.size > MAX_FINANCE_BACKUP_MONTH_SNAPSHOTS ||
        settings.expenseCategories.size > MAX_FINANCE_BACKUP_CATEGORY_CONFIGS
    ) {
        throw FinanceBackupImportException(
            FinanceBackupImportFailure.TOO_MANY_RECORDS,
            "Finance backup contains too many periods or categories."
        )
    }
    var rowCount = 0L
    dailyLedgers.values.forEach { ledger ->
        rowCount += ledger.incomes.size.toLong() + ledger.expenses.size.toLong()
        if (rowCount > MAX_FINANCE_BACKUP_ROWS) {
            throw FinanceBackupImportException(
                FinanceBackupImportFailure.TOO_MANY_RECORDS,
                "Finance backup contains too many rows."
            )
        }
    }
    monthlySnapshots.values.forEach { snapshot ->
        rowCount += snapshot.assets.size.toLong() + snapshot.liabilities.size.toLong()
        if (rowCount > MAX_FINANCE_BACKUP_ROWS) {
            throw FinanceBackupImportException(
                FinanceBackupImportFailure.TOO_MANY_RECORDS,
                "Finance backup contains too many rows."
            )
        }
    }
    return this
}

fun encodeFinanceBackup(
    profile: FinanceProfile,
    appVersionName: String,
    exportedAtEpochMillis: Long = System.currentTimeMillis()
): String {
    profile.toNativeFinanceProfileJson()
        ?.let { profileJson ->
            NativeOptimizerBridge.encodeFinanceBackupJson(
                profileJson = profileJson,
                appVersionName = appVersionName,
                exportedAtEpochMillis = exportedAtEpochMillis
            )
        }?.let { return it }
    return financeBackupJson.encodeToString(
        FinanceBackupPayload(
            exportedAtEpochMillis = exportedAtEpochMillis,
            appVersionName = appVersionName,
            financeProfile = profile.sanitized()
        )
    )
}

fun decodeFinanceBackup(raw: String): FinanceProfile {
    validateFinanceBackupRawComplexity(raw)
    val rootElement = financeBackupDecodeJson.parseToJsonElement(raw)
    val root = rootElement.jsonObject
    require("calculationMoneyUnit" !in root) { "Calculation money view cannot be imported" }
    root["financeProfile"]?.let { candidate ->
        require("calculationMoneyUnit" !in candidate.jsonObject) { "Calculation money view cannot be imported" }
    }
    val looksLikeBackupPayload = "financeProfile" in root || "schemaVersion" in root || "appVersionName" in root
    val decoded = if (looksLikeBackupPayload) {
        require("financeProfile" in root) {
            "Finance backup payload is missing financeProfile."
        }
        val payload = financeBackupDecodeJson.decodeFromJsonElement<FinanceBackupPayload>(rootElement)
        require(payload.schemaVersion in 1..FINANCE_BACKUP_SCHEMA_VERSION) {
            "Unsupported finance backup schema version: ${payload.schemaVersion}"
        }
        payload.financeProfile
    } else {
        financeBackupDecodeJson.decodeFromJsonElement<FinanceProfile>(rootElement)
    }
    return decoded.validateFinanceBackupImportShape().sanitized()
}

private fun FinanceProfile.reportAggregateForPeriod(
    period: FinanceReportPeriod,
    referenceDate: LocalDate
): FinanceLedgerAggregate {
    val detailed = aggregateForPeriod(period, referenceDate)
    return if (detailedCashflowIsAuthoritative(detailed, period, referenceDate)) {
        detailed
    } else {
        legacyCashflowAggregate(period)
    }
}

fun FinanceProfile.usesDetailedCashflowForPeriod(
    period: FinanceReportPeriod,
    referenceDate: LocalDate
): Boolean {
    val detailed = aggregateForPeriod(period, referenceDate)
    return detailedCashflowIsAuthoritative(detailed, period, referenceDate)
}

private fun detailedCashflowIsAuthoritative(
    detailed: FinanceLedgerAggregate,
    period: FinanceReportPeriod,
    referenceDate: LocalDate
): Boolean {
    val hasFinancialValue = detailed.incomeTotal > 0L || detailed.expenseTotal > 0L
    val expectedDays = expectedRecordedDays(period, referenceDate).coerceAtLeast(1)
    return hasFinancialValue || detailed.daysWithEntries * 5 >= expectedDays * 3
}

private fun FinanceProfile.legacyCashflowAggregate(
    period: FinanceReportPeriod
): FinanceLedgerAggregate {
    return FinanceLedgerAggregate(
        activeIncomeTotal = period.displayAmountFromMonthly(preciseLegacyAmount("activeIncomeMonthly", activeIncomeMonthly).coerceAtLeast(0L)),
        assetIncomeTotal = period.displayAmountFromMonthly(preciseLegacyAmount("assetIncomeMonthly", assetIncomeMonthly).coerceAtLeast(0L)),
        bucketTotals = FinanceBucketTotals(
            debt = period.displayAmountFromMonthly(preciseLegacyAmount("liabilityPaymentMonthly", liabilityPaymentMonthly).coerceAtLeast(0L)),
            living = period.displayAmountFromMonthly(preciseLegacyAmount("livingExpenseMonthly", livingExpenseMonthly).coerceAtLeast(0L))
        ),
        daysWithEntries = 0
    )
}

private fun FinanceProfile.aggregateForPeriod(
    period: FinanceReportPeriod,
    referenceDate: LocalDate
): FinanceLedgerAggregate {
    nativeAggregateFinanceLedgers(period, referenceDate)?.let { return it }

    return when (period) {
        FinanceReportPeriod.DAY -> dayLedgerOrDefault(referenceDate.toString()).toAggregate()
        FinanceReportPeriod.MONTH -> aggregateMonthLedger(
            YearMonth.from(referenceDate).toString(),
            referenceDate
        )
        FinanceReportPeriod.QUARTER -> aggregateQuarterLedger(
            year = referenceDate.year,
            quarter = ((referenceDate.monthValue - 1) / 3) + 1,
            referenceDate = referenceDate
        )
        FinanceReportPeriod.YEAR -> aggregateYearLedger(referenceDate.year, referenceDate)
    }
}

private fun FinanceProfile.nativeAggregateFinanceLedgers(
    period: FinanceReportPeriod,
    referenceDate: LocalDate
): FinanceLedgerAggregate? {
    if (dailyLedgers.isEmpty()) {
        return FinanceLedgerAggregate()
    }
    toNativeFinanceProfileJson()
        ?.let { profileJson ->
            NativeOptimizerBridge.aggregateFinanceProfileLedgers(
                profileJson = profileJson,
                period = period,
                referenceYear = referenceDate.year,
                referenceMonth = referenceDate.monthValue,
                referenceDay = referenceDate.dayOfMonth
            )
        }
        ?.let { return it }

    val ledgerDayCodes = mutableListOf<Int>()
    val ledgerNoteFlags = mutableListOf<Int>()
    val incomeDayCodes = mutableListOf<Int>()
    val incomeKindCodes = mutableListOf<Int>()
    val incomeAmounts = mutableListOf<Long>()
    val expenseDayCodes = mutableListOf<Int>()
    val expenseBucketCodes = mutableListOf<Int>()
    val expenseAmounts = mutableListOf<Long>()

    dailyLedgers.forEach { (key, ledger) ->
        val dayCode = key.toFinanceDayCodeOrNull() ?: return@forEach
        ledgerDayCodes += dayCode
        // The compatibility flag carries explicit zero-transaction-day
        // confirmation. Ordinary notes never inflate record coverage.
        ledgerNoteFlags += if (ledger.confirmedAtEpochMillis > 0L) 1 else 0
        ledger.visibleIncomes().forEach { entry ->
            incomeDayCodes += dayCode
            incomeKindCodes += entry.kind.nativeCode
            incomeAmounts += entry.preciseAmount()
        }
        ledger.visibleExpenses().forEach { entry ->
            expenseDayCodes += dayCode
            expenseBucketCodes += entry.bucket.nativeCode
            expenseAmounts += entry.preciseAmount()
        }
    }

    return NativeOptimizerBridge.aggregateFinanceLedgers(
        period = period,
        referenceYear = referenceDate.year,
        referenceMonth = referenceDate.monthValue,
        referenceDay = referenceDate.dayOfMonth,
        ledgerDayCodes = ledgerDayCodes.toIntArray(),
        ledgerNoteFlags = ledgerNoteFlags.toIntArray(),
        incomeDayCodes = incomeDayCodes.toIntArray(),
        incomeKindCodes = incomeKindCodes.toIntArray(),
        incomeAmounts = incomeAmounts.toLongArray(),
        expenseDayCodes = expenseDayCodes.toIntArray(),
        expenseBucketCodes = expenseBucketCodes.toIntArray(),
        expenseAmounts = expenseAmounts.toLongArray()
    )
}

private fun String.toFinanceDayCodeOrNull(): Int? {
    if (!isValidFinanceDayKey(this)) {
        return null
    }
    val parsed = runCatching { LocalDate.parse(this) }.getOrNull() ?: return null
    return parsed.toFinanceDayCode()
}

private fun LocalDate.toFinanceDayCode(): Int {
    return (year * 10_000) + (monthValue * 100) + dayOfMonth
}

private fun MutableList<Int>.toIntArray(): IntArray {
    return IntArray(size) { index -> this[index] }
}

private fun MutableList<Long>.toLongArray(): LongArray {
    return LongArray(size) { index -> this[index] }
}

private fun previousReferenceDate(period: FinanceReportPeriod, referenceDate: LocalDate): LocalDate {
    return when (period) {
        FinanceReportPeriod.DAY -> referenceDate.minusDays(1)
        FinanceReportPeriod.MONTH -> referenceDate.minusMonths(1)
        FinanceReportPeriod.QUARTER -> referenceDate.minusMonths(3)
        FinanceReportPeriod.YEAR -> referenceDate.minusYears(1)
    }
}

private fun expectedRecordedDays(period: FinanceReportPeriod, referenceDate: LocalDate): Int {
    return when (period) {
        FinanceReportPeriod.DAY -> 1
        FinanceReportPeriod.MONTH -> referenceDate.dayOfMonth
        FinanceReportPeriod.QUARTER -> {
            val quarterStartMonth = ((referenceDate.monthValue - 1) / 3) * 3 + 1
            val quarterStartDate = LocalDate.of(referenceDate.year, quarterStartMonth, 1)
            (referenceDate.toEpochDay() - quarterStartDate.toEpochDay() + 1L).toInt()
        }
        FinanceReportPeriod.YEAR -> referenceDate.dayOfYear
    }
}

private fun trendSamplesAreComparable(
    currentRecordedDays: Int,
    currentExpectedDays: Int,
    previousRecordedDays: Int,
    previousExpectedDays: Int
): Boolean {
    if (
        currentRecordedDays <= 0 || previousRecordedDays <= 0 ||
        currentExpectedDays <= 0 || previousExpectedDays <= 0
    ) return false
    val currentCoverage = (currentRecordedDays.toFloat() / currentExpectedDays.toFloat()).coerceIn(0f, 1f)
    val previousCoverage = (previousRecordedDays.toFloat() / previousExpectedDays.toFloat()).coerceIn(0f, 1f)
    return currentCoverage >= 0.60f && previousCoverage >= 0.60f &&
        kotlin.math.abs(currentCoverage - previousCoverage) <= 0.20f
}

fun FinanceReportSnapshot.defensiveCoverageMonths(referenceDate: LocalDate): Float? {
    val coverage = defensiveCoveragePeriods ?: return null
    if (!coverage.isFinite()) {
        return coverage
    }
    val normalizedCoverage = coverage.coerceAtLeast(0f)
    if (!defensiveCoverageUsesElapsedPeriod) {
        return period.coverageToMonths(normalizedCoverage)
    }
    val elapsedDays = expectedRecordedDays(period, referenceDate).coerceAtLeast(1)
    return normalizedCoverage * elapsedDays.toFloat() / (365.2425f / 12f)
}

private fun FinanceProfile.aggregateLedgers(predicate: (String) -> Boolean): FinanceLedgerAggregate {
    var activeIncomeTotal = 0L
    var assetIncomeTotal = 0L
    var otherIncomeTotal = 0L
    var bucketTotals = FinanceBucketTotals()
    var daysWithEntries = 0
    dailyLedgers.entries
        .asSequence()
        .filter { (key, _) -> predicate(key) }
        .forEach { (_, ledger) ->
            val aggregate = ledger.toAggregate()
            activeIncomeTotal = saturatedFinanceAdd(activeIncomeTotal, aggregate.activeIncomeTotal)
            assetIncomeTotal = saturatedFinanceAdd(assetIncomeTotal, aggregate.assetIncomeTotal)
            otherIncomeTotal = saturatedFinanceAdd(otherIncomeTotal, aggregate.otherIncomeTotal)
            bucketTotals += aggregate.bucketTotals
            daysWithEntries += aggregate.daysWithEntries
        }
    return FinanceLedgerAggregate(
        activeIncomeTotal = activeIncomeTotal,
        assetIncomeTotal = assetIncomeTotal,
        otherIncomeTotal = otherIncomeTotal,
        bucketTotals = bucketTotals,
        daysWithEntries = daysWithEntries
    )
}

private fun FinanceDayLedger.hasEntries(): Boolean {
    return incomes.isNotEmpty() || expenses.isNotEmpty() || note.isNotBlank() ||
        confirmedAtEpochMillis > 0L
}

private fun FinanceDayLedger.hasVisibleEntries(): Boolean {
    return visibleIncomes().isNotEmpty() || visibleExpenses().isNotEmpty() || note.isNotBlank() ||
        confirmedAtEpochMillis > 0L
}

private fun FinanceDayLedger.hasVisibleFinancialEntries(): Boolean {
    return visibleIncomes().any { it.preciseAmount() > 0L } || visibleExpenses().any { it.preciseAmount() > 0L }
}

private fun FinanceDayLedger.hasRecordedFinanceDay(): Boolean {
    return hasVisibleFinancialEntries() || confirmedAtEpochMillis > 0L
}

private fun FinanceMonthSnapshot.hasEntries(): Boolean {
    return assets.isNotEmpty() || liabilities.isNotEmpty() || note.isNotBlank() ||
        confirmedAtEpochMillis > 0L
}

private fun FinanceMonthSnapshot.hasVisibleEntries(): Boolean {
    return visibleAssets().isNotEmpty() || visibleLiabilities().isNotEmpty() || note.isNotBlank() ||
        confirmedAtEpochMillis > 0L
}

private fun FinanceMonthSnapshot.hasVisibleFinancialEntries(): Boolean {
    return visibleAssets().any { it.preciseAmount() > 0L } ||
        visibleLiabilities().any { it.preciseAmount() > 0L } ||
        confirmedAtEpochMillis > 0L
}

private fun FinanceMonthSnapshot?.orEmptyMonthSnapshot(): FinanceMonthSnapshot = this ?: FinanceMonthSnapshot()

private fun FinanceIncomeEntry.sanitized(): FinanceIncomeEntry {
    return copy(
        name = name,
        kind = kind,
        amount = amount.sanitizedFinanceAmount(),
        note = note
    )
}

private fun FinanceExpenseEntry.sanitized(): FinanceExpenseEntry {
    return copy(
        name = name,
        bucket = bucket,
        amount = amount.sanitizedFinanceAmount(),
        note = note
    )
}

private fun FinanceNamedAmountEntry.sanitizedAsset(): FinanceNamedAmountEntry {
    return copy(
        name = name,
        kind = kind,
        amount = amount.sanitizedFinanceAmount()
    )
}

private fun FinanceNamedAmountEntry.sanitizedLiability(): FinanceNamedAmountEntry {
    return copy(
        name = name,
        kind = kind,
        amount = amount.sanitizedFinanceAmount()
    )
}

private fun FinanceExpenseCategoryConfig.sanitized(): FinanceExpenseCategoryConfig {
    return copy(
        label = label,
        targetShareOfIncome = targetShareOfIncome?.coerceIn(0f, 1f)
    )
}

private fun FinanceDayLedger.sanitized(): FinanceDayLedger {
    return copy(
        incomes = incomes
            .map(FinanceIncomeEntry::sanitized),
        expenses = expenses
            .map(FinanceExpenseEntry::sanitized),
        note = note,
        confirmedAtEpochMillis = confirmedAtEpochMillis.coerceAtLeast(0L)
    )
}

private fun FinanceMonthSnapshot.sanitized(): FinanceMonthSnapshot {
    return copy(
        assets = assets
            .map(FinanceNamedAmountEntry::sanitizedAsset),
        liabilities = liabilities
            .map(FinanceNamedAmountEntry::sanitizedLiability),
        note = note,
        confirmedAtEpochMillis = confirmedAtEpochMillis.coerceAtLeast(0L)
    )
}

private fun sanitizeFinanceDayLedgers(values: Map<String, FinanceDayLedger>): Map<String, FinanceDayLedger> {
    return values.entries
        .asSequence()
        .map { (key, value) -> key to value.sanitized() }
        .sortedByDescending { (key, _) -> key }
        .associate { it }
}

private fun sanitizeFinanceMonthSnapshots(values: Map<String, FinanceMonthSnapshot>): Map<String, FinanceMonthSnapshot> {
    return values.entries
        .asSequence()
        .map { (key, value) -> key to value.sanitized() }
        .sortedByDescending { (key, _) -> key }
        .associate { it }
}

private fun fallbackFinanceLedgerHintCode(
    period: FinanceReportPeriod,
    aggregate: FinanceLedgerAggregate,
    yearNetWorthSummary: FinanceYearNetWorthSummary,
    settings: FinanceSettings
): Int {
    return when (period) {
        FinanceReportPeriod.DAY,
        FinanceReportPeriod.MONTH -> {
            if (aggregate.incomeTotal <= 0L || aggregate.expenseTotal <= 0L) {
                FINANCE_LEDGER_HINT_NEED_DATA
            } else {
                val primaryTargets = FinanceExpenseBucket.primaryBuckets.mapNotNull { bucket ->
                    val target = settings.targetFor(bucket) ?: return@mapNotNull null
                    bucket to target
                }
                val debtRatio = aggregate.shareOfIncome(FinanceExpenseBucket.DEBT)
                val foodRatio = aggregate.shareOfIncome(FinanceExpenseBucket.FOOD)
                val btcRatio = aggregate.shareOfIncome(FinanceExpenseBucket.BTC)
                val learningRatio = aggregate.shareOfIncome(FinanceExpenseBucket.LEARNING)
                val nearCount = primaryTargets.count { (bucket, target) ->
                    isTargetConstraintHealthy(bucket, aggregate.shareOfIncome(bucket), target)
                }
                val debtTarget = settings.targetFor(FinanceExpenseBucket.DEBT) ?: 0.30f
                val foodTarget = settings.targetFor(FinanceExpenseBucket.FOOD) ?: 0.20f
                val btcTarget = settings.targetFor(FinanceExpenseBucket.BTC) ?: 0.10f
                val learningTarget = settings.targetFor(FinanceExpenseBucket.LEARNING) ?: 0.10f
                when {
                    debtRatio > (debtTarget + 0.10f).coerceAtMost(0.60f) -> FINANCE_LEDGER_HINT_DEBT_HIGH
                    foodRatio > (foodTarget + 0.10f).coerceAtMost(0.60f) -> FINANCE_LEDGER_HINT_FOOD_HIGH
                    btcRatio < btcTarget * 0.5f -> FINANCE_LEDGER_HINT_BTC_LOW
                    learningRatio < learningTarget * 0.5f -> FINANCE_LEDGER_HINT_LEARNING_LOW
                    nearCount >= 3 -> FINANCE_LEDGER_HINT_STRUCTURE_GOOD
                    else -> FINANCE_LEDGER_HINT_TRIM_EXPENSE
                }
            }
        }

        FinanceReportPeriod.QUARTER -> when {
            aggregate.incomeTotal <= 0L || aggregate.expenseTotal <= 0L -> FINANCE_LEDGER_HINT_NEED_DATA
            aggregate.netCashflow > 0L &&
                aggregate.shareOfIncome(FinanceExpenseBucket.DEBT) <= (settings.targetFor(FinanceExpenseBucket.DEBT) ?: 0.30f) &&
                aggregate.shareOfIncome(FinanceExpenseBucket.LEARNING) >= (settings.targetFor(FinanceExpenseBucket.LEARNING) ?: 0.08f) * 0.8f ->
                FINANCE_LEDGER_HINT_QUARTER_GOOD
            aggregate.shareOfIncome(FinanceExpenseBucket.DEBT) > ((settings.targetFor(FinanceExpenseBucket.DEBT) ?: 0.30f) + 0.10f) ->
                FINANCE_LEDGER_HINT_QUARTER_DEBT_HIGH
            else -> FINANCE_LEDGER_HINT_QUARTER_MIXED
        }

        FinanceReportPeriod.YEAR -> when {
            aggregate.incomeTotal <= 0L && aggregate.expenseTotal <= 0L -> FINANCE_LEDGER_HINT_NEED_DATA
            !yearNetWorthSummary.hasComparison -> FINANCE_LEDGER_HINT_NEED_DATA
            yearNetWorthSummary.delta > 0L && aggregate.netCashflow > 0L -> FINANCE_LEDGER_HINT_YEAR_UP
            yearNetWorthSummary.delta >= 0L && aggregate.netCashflow < 0L -> FINANCE_LEDGER_HINT_YEAR_CASHFLOW_WEAK
            yearNetWorthSummary.delta < 0L -> FINANCE_LEDGER_HINT_YEAR_DOWN
            else -> FINANCE_LEDGER_HINT_YEAR_TARGET
        }
    }
}

private fun isTargetConstraintHealthy(
    bucket: FinanceExpenseBucket,
    actual: Float,
    target: Float
): Boolean {
    return when (bucket) {
        FinanceExpenseBucket.DEBT,
        FinanceExpenseBucket.FOOD,
        FinanceExpenseBucket.LIVING -> actual <= target
        FinanceExpenseBucket.BTC,
        FinanceExpenseBucket.LEARNING -> actual >= target
        FinanceExpenseBucket.OTHER -> kotlin.math.abs(actual - target) <= target * 0.15f
    }
}

private fun isProblematicTargetDrift(bucket: FinanceExpenseBucket, drift: Float): Boolean {
    return when (bucket) {
        FinanceExpenseBucket.DEBT,
        FinanceExpenseBucket.FOOD,
        FinanceExpenseBucket.LIVING -> drift > 0.08f
        FinanceExpenseBucket.BTC,
        FinanceExpenseBucket.LEARNING -> drift < -0.08f
        FinanceExpenseBucket.OTHER -> kotlin.math.abs(drift) > 0.08f
    }
}

private fun isTargetDisciplineViolation(bucket: FinanceExpenseBucket, drift: Float): Boolean {
    return when (bucket) {
        FinanceExpenseBucket.DEBT,
        FinanceExpenseBucket.FOOD,
        FinanceExpenseBucket.LIVING -> drift > 0f
        FinanceExpenseBucket.BTC,
        FinanceExpenseBucket.LEARNING -> drift < 0f
        FinanceExpenseBucket.OTHER -> drift != 0f
    }
}

private fun saturatedFinanceAdd(left: Long, right: Long): Long {
    val safeLeft = left.coerceAtLeast(0L)
    val safeRight = right.coerceAtLeast(0L)
    if (safeRight == 0L) {
        return safeLeft
    }
    return if (Long.MAX_VALUE - safeLeft < safeRight) Long.MAX_VALUE else safeLeft + safeRight
}

private fun saturatedFinanceSum(vararg values: Long): Long {
    return values.fold(0L) { acc, value -> saturatedFinanceAdd(acc, value) }
}

private fun Long.sanitizedFinanceAmount(): Long = coerceAtLeast(0L)

private fun scaleUnsignedAmount(amount: Long, factor: Double): Long {
    return (amount.toDouble() * factor).roundToLong().coerceAtLeast(0L)
}

private fun scaleSignedAmount(amount: Long, factor: Double): Long {
    return (amount.toDouble() * factor).roundToLong()
}

private fun safeRatio(numerator: Long, denominator: Long): Float {
    if (numerator <= 0L || denominator <= 0L) {
        return 0f
    }
    return numerator.toFloat() / denominator.toFloat()
}

private fun positiveNumeratorRatio(numerator: Long, denominator: Long): Float {
    return when {
        numerator <= 0L -> 0f
        denominator <= 0L -> 1f
        else -> numerator.toFloat() / denominator.toFloat()
    }
}

private fun formatModelRatioPercent(value: Float): String {
    return String.format(Locale.ROOT, "%.0f%%", value * 100f)
}

"####,
    },
    KotlinSource {
        path: "com/ofairyo/gridtimer/data/MicroBreaks.kt",
        contents: r####"package com.ofairyo.gridtimer.data

import com.ofairyo.gridtimer.core.NativeOptimizerBridge
import com.ofairyo.gridtimer.core.NativeMicroBreakResolution
import kotlinx.serialization.Serializable
import java.util.UUID

internal const val MICRO_BREAK_FOCUS_MIN_MILLIS = 3L * 60L * 1_000L
internal const val MICRO_BREAK_FOCUS_MAX_MILLIS = 5L * 60L * 1_000L
internal const val MICRO_BREAK_FOCUS_STEP_MILLIS = 15_000L
internal const val MICRO_BREAK_REST_MILLIS = 15_000L
internal const val MICRO_BREAK_ALERT_FRESHNESS_MILLIS = 3_000L
internal const val MICRO_BREAK_ALARM_ALERT_FRESHNESS_MILLIS = 120_000L
private const val NATIVE_MICRO_BREAK_TRANSITION_BREAK_STARTED = 0
private const val NATIVE_MICRO_BREAK_TRANSITION_FOCUS_RESUMED = 1

@Serializable
enum class MicroBreakPhase {
    FOCUS,
    BREAK
}

internal enum class MicroBreakTransitionType {
    BREAK_STARTED,
    FOCUS_RESUMED
}

internal data class MicroBreakTransition(
    val type: MicroBreakTransitionType,
    val slotId: Int,
    val slotTitle: String,
    val occurredAtEpochMillis: Long
)

internal data class TimerSlotMicroBreakResolution(
    val slot: TimerSlot,
    val sessions: List<TimerSession>,
    val transitions: List<MicroBreakTransition>
)

internal data class AppDataMicroBreakResolution(
    val data: AppData,
    val transitions: List<MicroBreakTransition>
)

internal data class TimerSlotPauseResolution(
    val slot: TimerSlot,
    val session: TimerSession?
)

internal fun focusTargetMillisForSlot(slotId: Int, cycleIndex: Int): Long {
    return NativeOptimizerBridge.computeMicroBreakTargetMillis(slotId, cycleIndex)
        .coerceIn(MICRO_BREAK_FOCUS_MIN_MILLIS, MICRO_BREAK_FOCUS_MAX_MILLIS)
}

internal fun TimerSlot.isOnMicroBreak(): Boolean = microBreakPhase == MicroBreakPhase.BREAK

internal fun TimerSlot.currentPhaseTargetMillis(): Long {
    return if (microBreakPhase == MicroBreakPhase.FOCUS) {
        focusTargetMillisForSlot(id, microBreakCycleIndex)
    } else {
        MICRO_BREAK_REST_MILLIS
    }
}

internal fun TimerSlot.currentPhaseProgressMillis(now: Long): Long {
    val activeElapsed = safeElapsedSince(runningSinceEpochMillis, now)
    return (microBreakPhaseProgressMillis + activeElapsed).coerceIn(0L, currentPhaseTargetMillis())
}

internal fun TimerSlot.currentPhaseRemainingMillis(now: Long): Long {
    return (currentPhaseTargetMillis() - currentPhaseProgressMillis(now)).coerceAtLeast(0L)
}

internal fun TimerSlot.sanitizedMicroBreakState(now: Long = System.currentTimeMillis()): TimerSlot {
    val safeCycleIndex = microBreakCycleIndex.coerceAtLeast(0)
    val safePhase = microBreakPhase
    val phaseTarget = if (safePhase == MicroBreakPhase.FOCUS) {
        focusTargetMillisForSlot(id, safeCycleIndex)
    } else {
        MICRO_BREAK_REST_MILLIS
    }
    return copy(
        activeRunId = runningSinceEpochMillis?.let { runningSince ->
            activeRunId.ifBlank { deterministicTimerRunId(id, runningSince) }
        }.orEmpty(),
        microBreakPhase = safePhase,
        microBreakCycleIndex = safeCycleIndex,
        microBreakPhaseProgressMillis = sanitizeTrackedDuration(microBreakPhaseProgressMillis).coerceIn(0L, phaseTarget),
        updatedAt = updatedAt.coerceAtLeast(0L)
    )
}

private fun NativeMicroBreakResolution.toTimerSlotMicroBreakResolution(
    normalized: TimerSlot,
    slotTitle: String
): TimerSlotMicroBreakResolution? {
    val firstFocusCycle = normalized.microBreakCycleIndex +
        if (normalized.microBreakPhase == MicroBreakPhase.BREAK) 1 else 0
    val sessions = sessions.mapIndexed { index, session ->
        TimerSession(
            id = timerFocusSessionId(normalized.activeRunId, firstFocusCycle + index),
            slotId = normalized.id,
            slotTitle = slotTitle,
            categoryId = normalized.categoryId,
            startedAtEpochMillis = session.startedAtEpochMillis,
            endedAtEpochMillis = session.endedAtEpochMillis,
            durationMillis = session.durationMillis
        )
    }
    val transitions = transitions.map { transition ->
        MicroBreakTransition(
            type = transition.typeCode.toMicroBreakTransitionType() ?: return null,
            slotId = normalized.id,
            slotTitle = slotTitle,
            occurredAtEpochMillis = transition.occurredAtEpochMillis
        )
    }
    return TimerSlotMicroBreakResolution(
        slot = normalized.copy(
            accumulatedMillis = accumulatedMillis,
            runningSinceEpochMillis = runningSinceEpochMillis,
            activeRunId = normalized.activeRunId,
            microBreakPhase = microBreakPhase,
            microBreakCycleIndex = microBreakCycleIndex,
            microBreakPhaseProgressMillis = microBreakPhaseProgressMillis,
            updatedAt = updatedAt
        ),
        sessions = sessions,
        transitions = transitions
    )
}

private fun Int.toMicroBreakTransitionType(): MicroBreakTransitionType? {
    return when (this) {
        NATIVE_MICRO_BREAK_TRANSITION_BREAK_STARTED -> MicroBreakTransitionType.BREAK_STARTED
        NATIVE_MICRO_BREAK_TRANSITION_FOCUS_RESUMED -> MicroBreakTransitionType.FOCUS_RESUMED
        else -> null
    }
}

internal fun TimerSlot.resumeMicroBreak(now: Long): TimerSlot {
    return sanitizedMicroBreakState(now).copy(
        runningSinceEpochMillis = now,
        activeRunId = deterministicTimerRunId(id, now),
        updatedAt = now
    )
}

internal fun TimerSlot.clearMicroBreakTracking(updatedAt: Long): TimerSlot {
    return copy(
        runningSinceEpochMillis = null,
        activeRunId = "",
        microBreakPhase = MicroBreakPhase.FOCUS,
        microBreakCycleIndex = 0,
        microBreakPhaseProgressMillis = 0L,
        updatedAt = updatedAt
    )
}

internal fun TimerSlot.pauseMicroBreak(now: Long): TimerSlotPauseResolution {
    val normalized = sanitizedMicroBreakState(now)
    val runningSince = normalized.runningSinceEpochMillis ?: return TimerSlotPauseResolution(
        slot = normalized,
        session = null
    )
    NativeOptimizerBridge.pauseMicroBreak(
        now = now,
        slotId = normalized.id,
        accumulatedMillis = normalized.accumulatedMillis,
        runningSinceEpochMillis = runningSince,
        phase = normalized.microBreakPhase,
        cycleIndex = normalized.microBreakCycleIndex,
        phaseProgressMillis = normalized.microBreakPhaseProgressMillis,
        updatedAt = normalized.updatedAt
    )?.let { values ->
        val phase = when (values[2].toInt()) {
            0 -> MicroBreakPhase.FOCUS
            1 -> MicroBreakPhase.BREAK
            else -> null
        }
        if (phase != null) {
            val session = if (values[6] == 1L) {
                TimerSession(
                    id = timerFocusSessionId(normalized.activeRunId, normalized.microBreakCycleIndex),
                    slotId = normalized.id,
                    slotTitle = normalized.title.ifBlank { "浠诲姟 ${normalized.id.toString().padStart(2, '0')}" },
                    categoryId = normalized.categoryId,
                    startedAtEpochMillis = values[7],
                    endedAtEpochMillis = values[8],
                    durationMillis = values[9]
                )
            } else {
                null
            }
            return TimerSlotPauseResolution(
                slot = normalized.copy(
                    accumulatedMillis = values[0],
                    runningSinceEpochMillis = values[1].takeIf { it >= 0L },
                    activeRunId = if (values[1] >= 0L) normalized.activeRunId else "",
                    microBreakPhase = phase,
                    microBreakCycleIndex = values[3].toInt().coerceAtLeast(0),
                    microBreakPhaseProgressMillis = values[4].coerceAtLeast(0L),
                    updatedAt = values[5]
                ),
                session = session
            )
        }
    }
    val elapsed = safeElapsedSince(runningSince, now)
    return if (normalized.microBreakPhase == MicroBreakPhase.FOCUS) {
        val duration = elapsed.coerceAtLeast(0L)
        val session = if (duration > 0L) {
            TimerSession(
                id = timerFocusSessionId(normalized.activeRunId, normalized.microBreakCycleIndex),
                slotId = normalized.id,
                slotTitle = normalized.title.ifBlank { "任务 ${normalized.id.toString().padStart(2, '0')}" },
                categoryId = normalized.categoryId,
                startedAtEpochMillis = runningSince,
                endedAtEpochMillis = now,
                durationMillis = duration
            )
        } else {
            null
        }
        TimerSlotPauseResolution(
            slot = normalized.copy(
                accumulatedMillis = saturatedDurationAdd(normalized.accumulatedMillis, duration),
                runningSinceEpochMillis = null,
                activeRunId = "",
                microBreakPhaseProgressMillis = (normalized.microBreakPhaseProgressMillis + duration)
                    .coerceIn(0L, normalized.currentPhaseTargetMillis()),
                updatedAt = now
            ),
            session = session
        )
    } else {
        TimerSlotPauseResolution(
            slot = normalized.copy(
                runningSinceEpochMillis = null,
                activeRunId = "",
                microBreakPhaseProgressMillis = (normalized.microBreakPhaseProgressMillis + elapsed)
                    .coerceIn(0L, MICRO_BREAK_REST_MILLIS),
                updatedAt = now
            ),
            session = null
        )
    }
}

internal fun AppData.resolveMicroBreaks(now: Long = System.currentTimeMillis()): AppDataMicroBreakResolution {
    if (slots.isEmpty()) {
        return AppDataMicroBreakResolution(data = this, transitions = emptyList())
    }

    val resolvedSlots = ArrayList<TimerSlot>(slots.size)
    val generatedSessions = mutableListOf<TimerSession>()
    val transitions = mutableListOf<MicroBreakTransition>()

    slots.forEach { slot ->
        val resolution = slot.resolveMicroBreak(now)
        resolvedSlots += resolution.slot
        generatedSessions += resolution.sessions
        transitions += resolution.transitions
    }

    if (generatedSessions.isEmpty() && resolvedSlots == slots) {
        return AppDataMicroBreakResolution(data = this, transitions = emptyList())
    }

    return AppDataMicroBreakResolution(
        data = copy(
            slots = resolvedSlots,
            sessions = generatedSessions.sortedByDescending(TimerSession::endedAtEpochMillis) + sessions
        ),
        transitions = transitions.sortedBy(MicroBreakTransition::occurredAtEpochMillis)
    )
}

internal fun TimerSlot.resolveMicroBreak(now: Long): TimerSlotMicroBreakResolution {
    val normalized = sanitizedMicroBreakState(now)
    val runningSince = normalized.runningSinceEpochMillis ?: return TimerSlotMicroBreakResolution(
        slot = normalized,
        sessions = emptyList(),
        transitions = emptyList()
    )

    val safeNow = now.coerceAtLeast(runningSince)
    val slotTitle = normalized.title.ifBlank { "任务 ${normalized.id.toString().padStart(2, '0')}" }
    NativeOptimizerBridge.resolveMicroBreak(
        now = safeNow,
        slotId = normalized.id,
        accumulatedMillis = normalized.accumulatedMillis,
        runningSinceEpochMillis = runningSince,
        phase = normalized.microBreakPhase,
        cycleIndex = normalized.microBreakCycleIndex,
        phaseProgressMillis = normalized.microBreakPhaseProgressMillis,
        updatedAt = normalized.updatedAt
    )?.toTimerSlotMicroBreakResolution(
        normalized = normalized,
        slotTitle = slotTitle
    )?.let { return it }

    val sessions = mutableListOf<TimerSession>()
    val transitions = mutableListOf<MicroBreakTransition>()

    var phase = normalized.microBreakPhase
    var cycleIndex = normalized.microBreakCycleIndex.coerceAtLeast(0)
    var phaseProgress = normalized.microBreakPhaseProgressMillis.coerceAtLeast(0L)
    var accumulatedMillis = sanitizeTrackedDuration(normalized.accumulatedMillis)
    var activeSegmentStart = runningSince
    var remainingElapsed = (safeNow - runningSince).coerceAtLeast(0L)
    var latestTransitionAt: Long? = null

    while (true) {
        val phaseTarget = if (phase == MicroBreakPhase.FOCUS) {
            focusTargetMillisForSlot(normalized.id, cycleIndex)
        } else {
            MICRO_BREAK_REST_MILLIS
        }
        phaseProgress = phaseProgress.coerceIn(0L, phaseTarget)
        val remainingInPhase = (phaseTarget - phaseProgress).coerceAtLeast(0L)

        if (remainingInPhase == 0L) {
            if (phase == MicroBreakPhase.FOCUS) {
                phase = MicroBreakPhase.BREAK
                phaseProgress = 0L
                transitions += MicroBreakTransition(
                    type = MicroBreakTransitionType.BREAK_STARTED,
                    slotId = normalized.id,
                    slotTitle = slotTitle,
                    occurredAtEpochMillis = activeSegmentStart
                )
                latestTransitionAt = activeSegmentStart
            } else {
                phase = MicroBreakPhase.FOCUS
                phaseProgress = 0L
                cycleIndex += 1
                transitions += MicroBreakTransition(
                    type = MicroBreakTransitionType.FOCUS_RESUMED,
                    slotId = normalized.id,
                    slotTitle = slotTitle,
                    occurredAtEpochMillis = activeSegmentStart
                )
                latestTransitionAt = activeSegmentStart
            }
            continue
        }

        if (remainingElapsed < remainingInPhase) {
            break
        }

        val transitionAt = activeSegmentStart + remainingInPhase
        if (phase == MicroBreakPhase.FOCUS) {
            accumulatedMillis = saturatedDurationAdd(accumulatedMillis, remainingInPhase)
            if (remainingInPhase > 0L) {
                sessions += TimerSession(
                    id = timerFocusSessionId(normalized.activeRunId, cycleIndex),
                    slotId = normalized.id,
                    slotTitle = slotTitle,
                    categoryId = normalized.categoryId,
                    startedAtEpochMillis = activeSegmentStart,
                    endedAtEpochMillis = transitionAt,
                    durationMillis = remainingInPhase
                )
            }
            phase = MicroBreakPhase.BREAK
            transitions += MicroBreakTransition(
                type = MicroBreakTransitionType.BREAK_STARTED,
                slotId = normalized.id,
                slotTitle = slotTitle,
                occurredAtEpochMillis = transitionAt
            )
        } else {
            phase = MicroBreakPhase.FOCUS
            cycleIndex += 1
            transitions += MicroBreakTransition(
                type = MicroBreakTransitionType.FOCUS_RESUMED,
                slotId = normalized.id,
                slotTitle = slotTitle,
                occurredAtEpochMillis = transitionAt
            )
        }

        latestTransitionAt = transitionAt
        phaseProgress = 0L
        activeSegmentStart = transitionAt
        remainingElapsed -= remainingInPhase
    }

    return TimerSlotMicroBreakResolution(
        slot = normalized.copy(
            accumulatedMillis = accumulatedMillis,
            runningSinceEpochMillis = activeSegmentStart,
            activeRunId = normalized.activeRunId,
            microBreakPhase = phase,
            microBreakCycleIndex = cycleIndex,
            microBreakPhaseProgressMillis = phaseProgress,
            updatedAt = latestTransitionAt?.coerceAtLeast(normalized.updatedAt) ?: normalized.updatedAt
        ),
        sessions = sessions,
        transitions = transitions
    )
}
"####,
    },
    KotlinSource {
        path: "com/ofairyo/gridtimer/data/Models.kt",
        contents: r####"package com.ofairyo.gridtimer.data

import android.util.Base64
import kotlinx.serialization.Serializable
import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.EncodeDefault
import kotlinx.serialization.decodeFromString
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import com.ofairyo.gridtimer.core.NativeOptimizerBridge
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.security.MessageDigest
import java.util.UUID

const val APP_DATA_SCHEMA_VERSION = 15
const val DEFAULT_SLOT_COUNT = 14
val DEFAULT_SLOT_ID_RANGE: IntRange = 1..DEFAULT_SLOT_COUNT
val DEFAULT_SLOT_ORDER: List<Int> = DEFAULT_SLOT_ID_RANGE.toList()
private const val MAX_NOTE_TITLE_LENGTH = 64
private const val MAX_NOTE_CONTENT_LENGTH = 20_000
private const val NOTE_HEADING_PREFIX = "# "
private const val NOTE_LIST_PREFIX = "- "
private const val NOTE_QUOTE_PREFIX = "> "
private const val NOTE_TODO_PREFIX = "- [ ] "
private const val NOTE_DONE_PREFIX = "- [x] "
private const val LEGACY_NOTE_CENTER_PREFIX = "【居中】"
private val NOTE_ORDERED_LIST_REGEX = Regex("^\\d+\\.\\s+")
private val NOTE_CENTER_BRACKET_REGEX = Regex("^\\[(.+)]$")
private val NOTE_ATTACHMENT_SHA256_REGEX = Regex("^[0-9a-f]{64}$")
const val TOMBSTONE_ENTITY_SESSION = "session"
const val TOMBSTONE_ENTITY_ARCHIVED_TASK = "archivedTask"
const val TOMBSTONE_ENTITY_NOTE = "note"
const val TOMBSTONE_ENTITY_NOTE_FOLDER = "noteFolder"
const val TOMBSTONE_ENTITY_NOTE_ATTACHMENT = "noteAttachment"
const val TOMBSTONE_ENTITY_NOTE_MEDIA = "noteMedia"
const val TOMBSTONE_ENTITY_FINANCE_DAY_LEDGER = "financeDayLedger"
const val TOMBSTONE_ENTITY_FINANCE_MONTH_SNAPSHOT = "financeMonthSnapshot"
private const val DEFAULT_CATEGORY_WORK_ID = "category-work"
private const val DEFAULT_CATEGORY_STUDY_ID = "category-study"
private const val DEFAULT_CATEGORY_SPORT_ID = "category-sport"
private const val DEFAULT_CATEGORY_LIFE_ID = "category-life"

@OptIn(ExperimentalSerializationApi::class)
private val appDataSanitizeJson = Json {
    prettyPrint = false
    ignoreUnknownKeys = true
    encodeDefaults = false
    coerceInputValues = true
    explicitNulls = false
}

@Serializable
enum class ThemeMode {
    SYSTEM,
    LIGHT,
    DARK,
    OLED
}

val ThemeMode.nativeCode: Int
    get() = when (this) {
        ThemeMode.SYSTEM -> 0
        ThemeMode.LIGHT -> 1
        ThemeMode.DARK -> 2
        ThemeMode.OLED -> 3
    }

enum class HomeFocusKind {
    RUNNING,
    RESUME,
    START_FRESH
}

data class HomeFocusSuggestion(
    val slotId: Int,
    val kind: HomeFocusKind
)

const val AUTO_SYNC_SERVER_URL = "auto://sync"
const val BOOTSTRAP_PUBLIC_SYNC_SERVER_URL = __GRIDTIMER_BOOTSTRAP_PUBLIC_SYNC_SERVER_URL_LITERAL__
const val DEFAULT_SYNC_SERVER_URL = AUTO_SYNC_SERVER_URL
const val DEFAULT_AI_BASE_URL = "https://api.openai.com/v1"
const val DEFAULT_AI_MODEL = "gpt-5.2"

internal fun accountNamespaceIdentifier(
    serverInstanceId: String,
    userId: String
): String {
    val digest = MessageDigest.getInstance("SHA-256")
    digest.update("gridtimer-account-namespace-v1\u0000".toByteArray(Charsets.UTF_8))
    fun updateLengthPrefixed(value: String) {
        val bytes = value.toByteArray(Charsets.UTF_8)
        val encodedLength = ByteBuffer.allocate(java.lang.Long.BYTES)
            .order(ByteOrder.LITTLE_ENDIAN)
            .putLong(bytes.size.toLong())
            .array()
        digest.update(encodedLength)
        digest.update(bytes)
    }
    updateLengthPrefixed(serverInstanceId)
    updateLengthPrefixed(userId)
    return digest.digest().joinToString(separator = "") { byte ->
        "%02x".format(byte.toInt() and 0xff)
    }
}

internal fun accountWorkspaceStorageKey(
    serverInstanceId: String,
    accountNamespace: String,
    userId: String
): String {
    val identity = "$serverInstanceId\u0000$accountNamespace\u0000$userId"
    val digest = MessageDigest.getInstance("SHA-256")
        .digest(identity.toByteArray(Charsets.UTF_8))
        .joinToString(separator = "") { byte -> "%02x".format(byte.toInt() and 0xff) }
    return "account_${digest.take(32)}"
}

@Serializable
data class SyncAccountSession(
    val serverUrl: String = DEFAULT_SYNC_SERVER_URL,
    val lastResolvedServerUrl: String = "",
    val email: String = "",
    val userId: String = "",
    val serverInstanceId: String = "",
    val accountNamespace: String = "",
    val token: String = "",
    val tokenId: String = "",
    val deviceName: String = "",
    val lastSyncAtEpochMillis: Long = 0L,
    val lastAutomaticSyncAttemptAtEpochMillis: Long = 0L,
    val lastMessage: String = "未登录",
    val aiApiKey: String = "",
    val aiBaseUrl: String = DEFAULT_AI_BASE_URL,
    val aiModel: String = DEFAULT_AI_MODEL,
    val aiLastMessage: String = "",
    val syncing: Boolean = false,
    val lastAccountSnapshotDecodeFailed: Boolean = false,
    val acknowledgedGeneration: Long = 0L,
    val restoreReceipt: String = "",
    val workspaceId: String = "",
    val workspaceProof: String = "",
    val workspaceStorageKey: String = ""
) {
    val loggedIn: Boolean
        get() = token.isNotBlank() && email.isNotBlank()
}

@Serializable
data class SyncNetworkResult(
    val ok: Boolean = false,
    val message: String = "",
    val userId: String = "",
    val serverInstanceId: String = "",
    val accountNamespace: String = "",
    val token: String = "",
    val tokenId: String = "",
    val appDataJson: String? = null,
    val serverUpdatedAtEpochMillis: Long = 0L,
    val clientUpdatedAtEpochMillis: Long = 0L,
    val mode: String = "",
    val syncProtocolVersion: Int = 0,
    val serverBuildId: String = "",
    val resolvedServerUrl: String = "",
    val publicServerUrl: String = "",
    val publicAccessMessage: String = "",
    val currentGeneration: Long = 0L,
    val restoreRequired: Boolean = false,
    val baselineMergeRequired: Boolean = false,
    val restoreReceipt: String = "",
    val snapshotHistoryUsageBytes: Long = 0L,
    val snapshotHistoryProjectedBytes: Long = 0L,
    val snapshotHistoryLimitBytes: Long = 0L,
    val snapshotHistoryWarning: String = "",
    val syncPayloadUsageBytes: Long = 0L,
    val syncPayloadLimitBytes: Long = 0L,
    val syncPayloadWarning: String = "",
    val appDataCurrentBytes: Long = 0L,
    val appDataProjectedBytes: Long = 0L,
    val appDataLimitBytes: Long = 0L,
    val retryable: Boolean = false,
    val currentCommitted: Boolean = false,
    val workspaceId: String = "",
    val workspaceProof: String = "",
    val workspaceIdentityRebound: Boolean = false
)

internal data class AuthenticatedAccountBinding(
    val userId: String,
    val tokenId: String,
    val serverInstanceId: String,
    val accountNamespace: String
)

@Serializable
enum class NoteSortMode {
    UPDATED_DESC,
    CREATED_DESC,
    CREATED_ASC,
    TITLE_ASC
}

@Serializable
enum class NoteAttachmentKind {
    IMAGE, FILE, AUDIO, VIDEO
}

@Serializable
enum class NoteEntryKind {
    STICKY,
    DOCUMENT
}

@Serializable
data class Category(
    val id: String = UUID.randomUUID().toString(),
    val name: String = "",
    val accentSeed: String = "red",
    val updatedAtEpochMillis: Long = 0L
)

@Serializable
data class TimerSlot(
    val id: Int = 0,
    val title: String = "",
    val categoryId: String? = null,
    val note: String = "",
    val accumulatedMillis: Long = 0L,
    val runningSinceEpochMillis: Long? = null,
    val activeRunId: String = "",
    val microBreakPhase: MicroBreakPhase = MicroBreakPhase.FOCUS,
    val microBreakCycleIndex: Int = 0,
    val microBreakPhaseProgressMillis: Long = 0L,
    val updatedAt: Long = 0L,
    val titleUpdatedAtEpochMillis: Long = 0L,
    val categoryUpdatedAtEpochMillis: Long = 0L,
    val noteUpdatedAtEpochMillis: Long = 0L,
    val accumulatedUpdatedAtEpochMillis: Long = 0L,
    val runningUpdatedAtEpochMillis: Long = 0L,
    val microBreakUpdatedAtEpochMillis: Long = 0L
)

internal fun deterministicTimerRunId(slotId: Int, runningSinceEpochMillis: Long): String {
    val material = "gridtimer-run-v1\u0000$slotId\u0000$runningSinceEpochMillis"
    val digest = MessageDigest.getInstance("SHA-256")
        .digest(material.toByteArray(Charsets.UTF_8))
        .joinToString(separator = "") { byte -> "%02x".format(byte.toInt() and 0xff) }
    return "run-${digest.take(32)}"
}

internal fun timerFocusSessionId(activeRunId: String, cycleIndex: Int): String {
    return "$activeRunId-focus-${cycleIndex.coerceAtLeast(0)}"
}

@Serializable
data class TimerSession(
    val id: String = UUID.randomUUID().toString(),
    val slotId: Int = 0,
    val slotTitle: String = "",
    val categoryId: String? = null,
    val startedAtEpochMillis: Long = 0L,
    val endedAtEpochMillis: Long = 0L,
    val durationMillis: Long = 0L,
    val updatedAtEpochMillis: Long = 0L
)

@Serializable
data class ArchivedTask(
    val id: String = UUID.randomUUID().toString(),
    val originalSlotId: Int = 0,
    val title: String = "",
    val categoryId: String? = null,
    val note: String = "",
    val accumulatedMillis: Long = 0L,
    val archivedAtEpochMillis: Long = 0L,
    val updatedAtEpochMillis: Long = 0L
)

@Serializable
data class NoteFolder(
    val id: String = UUID.randomUUID().toString(),
    val name: String = "",
    val createdAtEpochMillis: Long = 0L,
    val updatedAtEpochMillis: Long = 0L
)

@Serializable
data class NoteAttachment(
    val id: String = UUID.randomUUID().toString(),
    val kind: NoteAttachmentKind = NoteAttachmentKind.IMAGE,
    val fileName: String = "",
    val displayName: String = "",
    val mimeType: String = "image/jpeg",
    val width: Int = 0,
    val height: Int = 0,
    val sizeBytes: Long = 0L,
    val sha256: String = "",
    val createdAtEpochMillis: Long = 0L,
    val updatedAtEpochMillis: Long = 0L
)

@OptIn(ExperimentalSerializationApi::class)
@Serializable
data class NoteEncryptionEnvelope(
    @EncodeDefault(EncodeDefault.Mode.ALWAYS)
    val formatVersion: Int = 1,
    val keyId: String = "",
    val protectionRevision: Long = 0L,
    @EncodeDefault(EncodeDefault.Mode.ALWAYS)
    val cipherSuite: String = "AES-256-GCM",
    @EncodeDefault(EncodeDefault.Mode.ALWAYS)
    val kdf: String = "Argon2id",
    val memoryKiB: Int = 0,
    val iterations: Int = 0,
    val parallelism: Int = 0,
    val saltBase64: String = "",
    val keyNonceBase64: String = "",
    val wrappedKeyBase64: String = "",
    val contentNonceBase64: String = "",
    val ciphertextBase64: String = ""
)

@Serializable
data class NoteEntry(
    val id: String = UUID.randomUUID().toString(),
    val title: String = "",
    val content: String = "",
    val kind: NoteEntryKind = NoteEntryKind.STICKY,
    val document: NoteDocument = NoteDocument(),
    val accentSeed: String = "amber",
    val pinned: Boolean = false,
    val folderId: String? = null,
    val attachments: List<NoteAttachment> = emptyList(),
    val revisions: List<NoteRevisionSnapshot> = emptyList(),
    val versions: List<NoteVersionSnapshot> = emptyList(),
    val latestVersionId: String = "",
    val protectionStateRevision: Long = 0L,
    val encryption: NoteEncryptionEnvelope? = null,
    @kotlinx.serialization.Transient
    val encryptionUnlocked: Boolean = false,
    val createdAtEpochMillis: Long = 0L,
    val updatedAtEpochMillis: Long = 0L,
    val deletedAtEpochMillis: Long? = null
)

@Serializable
data class NotePreferences(
    val sortMode: NoteSortMode = NoteSortMode.UPDATED_DESC,
    val selectedFolderId: String? = null
)

@Serializable
data class DataTombstone(
    val entityType: String = "",
    val entityId: String = "",
    val deletedAtEpochMillis: Long = 0L
)

@Serializable
data class SyncConflictRecord(
    val id: String = UUID.randomUUID().toString(),
    val entityType: String = "",
    val entityId: String = "",
    val losingRevisionEpochMillis: Long = 0L,
    val capturedAtEpochMillis: Long = 0L,
    val payload: JsonElement = JsonNull
)

@Serializable
data class AppData(
    val schemaVersion: Int = APP_DATA_SCHEMA_VERSION,
    val categories: List<Category> = emptyList(),
    val slots: List<TimerSlot> = emptyList(),
    val slotOrder: List<Int> = DEFAULT_SLOT_ORDER,
    val slotOrderUpdatedAtEpochMillis: Long = 0L,
    val sessions: List<TimerSession> = emptyList(),
    val archivedTasks: List<ArchivedTask> = emptyList(),
    val noteFolders: List<NoteFolder> = emptyList(),
    val notes: List<NoteEntry> = emptyList(),
    val notePreferences: NotePreferences = NotePreferences(),
    val notePreferencesUpdatedAtEpochMillis: Long = 0L,
    val financeProfile: FinanceProfile = FinanceProfile(),
    val financeProfileUpdatedAtEpochMillis: Long = 0L,
    val financeDayLedgerRevisions: Map<String, Long> = emptyMap(),
    val financeMonthSnapshotRevisions: Map<String, Long> = emptyMap(),
    val themeMode: ThemeMode = ThemeMode.SYSTEM,
    val oledThemeEnabled: Boolean = false,
    val themeModeUpdatedAtEpochMillis: Long = 0L,
    val tombstones: List<DataTombstone> = emptyList(),
    val syncConflictHistory: List<SyncConflictRecord> = emptyList()
) {
    val resolvedThemeMode: ThemeMode
        get() = if (oledThemeEnabled || themeMode == ThemeMode.OLED) ThemeMode.OLED else themeMode

    companion object {
        fun default(): AppData {
            val categories = listOf(
                Category(id = DEFAULT_CATEGORY_WORK_ID, name = "工作", accentSeed = "red"),
                Category(id = DEFAULT_CATEGORY_STUDY_ID, name = "学习", accentSeed = "blue"),
                Category(id = DEFAULT_CATEGORY_SPORT_ID, name = "运动", accentSeed = "green"),
                Category(id = DEFAULT_CATEGORY_LIFE_ID, name = "生活", accentSeed = "amber")
            )
            val slots = DEFAULT_SLOT_ID_RANGE.map { slotId ->
                TimerSlot(id = slotId, updatedAt = 0L)
            }
            return AppData(
                schemaVersion = APP_DATA_SCHEMA_VERSION,
                categories = categories,
                slots = slots,
                slotOrder = DEFAULT_SLOT_ORDER,
                slotOrderUpdatedAtEpochMillis = 0L,
                sessions = emptyList(),
                archivedTasks = emptyList(),
                noteFolders = emptyList(),
                notes = emptyList(),
                notePreferences = NotePreferences(),
                notePreferencesUpdatedAtEpochMillis = 0L,
                financeProfile = FinanceProfile(),
                financeProfileUpdatedAtEpochMillis = 0L,
                financeDayLedgerRevisions = emptyMap(),
                financeMonthSnapshotRevisions = emptyMap(),
                themeMode = ThemeMode.SYSTEM,
                oledThemeEnabled = false,
                themeModeUpdatedAtEpochMillis = 0L,
                tombstones = emptyList(),
                syncConflictHistory = emptyList()
            )
        }
    }
}

fun normalizeSlotOrder(slotOrder: List<Int>): List<Int> {
    NativeOptimizerBridge.normalizeSlotOrder(
        slotIds = slotOrder.toIntArray(),
        minSlotId = DEFAULT_SLOT_ID_RANGE.first,
        maxSlotId = DEFAULT_SLOT_ID_RANGE.last
    )?.let { return it.toList() }
    val seen = linkedSetOf<Int>()
    val normalized = mutableListOf<Int>()
    slotOrder.forEach { slotId ->
        if (slotId in DEFAULT_SLOT_ID_RANGE && seen.add(slotId)) {
            normalized += slotId
        }
    }
    DEFAULT_SLOT_ID_RANGE.forEach { slotId ->
        if (seen.add(slotId)) {
            normalized += slotId
        }
    }
    return normalized
}

fun AppData.orderedSlots(slotOrderOverride: List<Int> = slotOrder): List<TimerSlot> {
    val slotsById = slots
        .groupBy(TimerSlot::id)
        .mapValues { (_, matching) -> matching.maxByOrNull(TimerSlot::updatedAt)!! }
    return normalizeSlotOrder(slotOrderOverride).mapNotNull(slotsById::get)
}

data class NoteChecklistStats(
    val total: Int,
    val completed: Int
) {
    val remaining: Int
        get() = (total - completed).coerceAtLeast(0)
}

internal data class NoteTrashEmptyResult(
    val appData: AppData,
    val attachmentsToDelete: List<NoteAttachment>
)

private fun deterministicLatestNote(notes: List<NoteEntry>): NoteEntry {
    return checkNotNull(
        notes.maxWithOrNull(
            compareBy<NoteEntry> { it.updatedAtEpochMillis }
                .thenBy { it.createdAtEpochMillis }
                .thenBy { appDataSanitizeJson.encodeToString(it) }
        )
    )
}

private fun mergeSanitizedDuplicateNoteGroup(notes: List<NoteEntry>, now: Long): NoteEntry {
    check(notes.isNotEmpty())
    val validated = notes.map { note ->
        note to checkNotNull(note.validatedProtectionStateRevisionOrNull()) {
            "Duplicate note group contains invalid protection metadata."
        }
    }
    val highestRevision = validated.maxOf { (_, revision) -> revision }
    val highest = validated
        .filter { (_, revision) -> revision == highestRevision }
        .map { (note, _) -> note }
    val encrypted = highest.filter { it.encryption != null }
    if (encrypted.isNotEmpty()) {
        val generation = checkNotNull(encrypted.first().encryption)
        check(encrypted.all { candidate ->
            sameNoteEncryptionGeneration(generation, checkNotNull(candidate.encryption))
        }) { "Duplicate encrypted note group contains a same-generation key fork." }
        return deterministicLatestNote(encrypted)
    }
    val winner = deterministicLatestNote(highest)
    val attachments = highest
        .flatMap(NoteEntry::attachments)
        .groupBy(NoteAttachment::id)
        .mapNotNull { (_, matching) ->
            matching.maxWithOrNull(
                compareBy<NoteAttachment> { it.updatedAtEpochMillis }
                    .thenBy { it.createdAtEpochMillis }
                    .thenBy { appDataSanitizeJson.encodeToString(it) }
            )
        }
    val revisions = highest
        .flatMap(NoteEntry::revisions)
        .groupBy(NoteRevisionSnapshot::id)
        .mapNotNull { (_, matching) ->
            matching.maxWithOrNull(
                compareBy<NoteRevisionSnapshot> { it.updatedAtEpochMillis }
                    .thenBy { it.capturedAtEpochMillis }
                    .thenBy { appDataSanitizeJson.encodeToString(it) }
            )
        }
        .sortedByDescending(NoteRevisionSnapshot::capturedAtEpochMillis)
    val versions = highest
        .flatMap(NoteEntry::versions)
        .groupBy(NoteVersionSnapshot::id)
        .mapNotNull { (_, matching) ->
            matching.maxWithOrNull(
                compareBy<NoteVersionSnapshot> { it.updatedAtEpochMillis }
                    .thenBy { it.createdAtEpochMillis }
                    .thenBy { appDataSanitizeJson.encodeToString(it) }
            )
        }
    return winner.copy(
        attachments = attachments,
        revisions = revisions,
        versions = versions
    ).repairVersionStack(now)
}

fun AppData.sanitized(now: Long = System.currentTimeMillis()): AppData {
    // A newer writer may have introduced fields and invariants this build does not
    // understand. Returning the decoded view unchanged is only a second line of
    // defence; TimerRepository also preflights the raw JSON before decoding and
    // keeps that raw snapshot read-only.
    if (schemaVersion > APP_DATA_SCHEMA_VERSION) {
        return this
    }
    NativeOptimizerBridge.sanitizeAppDataJson(
        appDataJson = appDataSanitizeJson.encodeToString<AppData>(this),
        now = now
    )?.let { sanitizedJson ->
        runCatching {
            appDataSanitizeJson.decodeFromString<AppData>(sanitizedJson)
        }.getOrNull()
    }?.let { return it }

    val normalizedTombstones = tombstones.map { tombstone ->
            tombstone.copy(
                deletedAtEpochMillis = sanitizeTimestamp(tombstone.deletedAtEpochMillis, now)
            )
        }
    // Unknown tombstone types must survive upgrades, and blank legacy identifiers
    // cannot safely be coalesced because they may represent different old records.
    val repairedTombstones = (
        normalizedTombstones.filter { it.entityType.isBlank() || it.entityId.isBlank() } +
            normalizedTombstones
                .filter { it.entityType.isNotBlank() && it.entityId.isNotBlank() }
                .groupBy { tombstone -> tombstone.entityType to tombstone.entityId }
                .mapNotNull { (_, matching) ->
                    matching.maxByOrNull(DataTombstone::deletedAtEpochMillis)
                }
        )
        .sortedByDescending(DataTombstone::deletedAtEpochMillis)
    val tombstoneRevisionByEntity = repairedTombstones.associate { tombstone ->
        (tombstone.entityType to tombstone.entityId) to tombstone.deletedAtEpochMillis
    }
    fun survivesTombstone(entityType: String, entityId: String, revision: Long): Boolean {
        val deletedAt = tombstoneRevisionByEntity[entityType to entityId] ?: return true
        return revision > deletedAt
    }
    val normalizedCategories = if (categories.isEmpty()) {
        AppData.default().categories
    } else {
        categories.map { category ->
            category.copy(
                updatedAtEpochMillis = sanitizeTimestamp(category.updatedAtEpochMillis, now)
            )
        }
    }
    val repairedCategories = normalizedCategories.filter { it.id.isBlank() } +
        normalizedCategories
            .filter { it.id.isNotBlank() }
            .groupBy(Category::id)
            .mapNotNull { (_, matching) -> matching.maxByOrNull(Category::updatedAtEpochMillis) }
    val normalizedNoteFolders = noteFolders
        .map { folder ->
            val createdAt = sanitizeTimestamp(folder.createdAtEpochMillis, now)
            val updatedAt = sanitizeTimestamp(
                folder.updatedAtEpochMillis.takeIf { it > 0L } ?: createdAt,
                now
            )
            folder.copy(
                name = folder.name,
                createdAtEpochMillis = createdAt,
                updatedAtEpochMillis = updatedAt
            )
        }
    val repairedNoteFolders = (
        normalizedNoteFolders.filter { it.id.isBlank() } +
            normalizedNoteFolders
                .filter { it.id.isNotBlank() }
                .groupBy(NoteFolder::id)
                .mapNotNull { (_, matching) -> matching.maxByOrNull(NoteFolder::updatedAtEpochMillis) }
        )
        .filter { folder ->
            survivesTombstone(
                TOMBSTONE_ENTITY_NOTE_FOLDER,
                folder.id,
                folder.updatedAtEpochMillis
            )
        }
        .sortedByDescending(NoteFolder::updatedAtEpochMillis)
    val existingById = slots
        .filter { slot -> slot.id in DEFAULT_SLOT_ID_RANGE }
        .groupBy(TimerSlot::id)
        .mapValues { (_, matching) -> matching.maxByOrNull(TimerSlot::updatedAt)!! }
    val repairedSlots = DEFAULT_SLOT_ID_RANGE.map { slotId ->
        existingById[slotId]?.let { slot ->
            val aggregateRevision = sanitizeTimestamp(slot.updatedAt, now)
            slot.copy(
                title = slot.title,
                categoryId = slot.categoryId,
                note = slot.note,
                accumulatedMillis = sanitizeTrackedDuration(slot.accumulatedMillis),
                runningSinceEpochMillis = slot.runningSinceEpochMillis?.let { sanitizeRunningTimestamp(it, now) },
                updatedAt = aggregateRevision,
                titleUpdatedAtEpochMillis = sanitizeTimestamp(
                    slot.titleUpdatedAtEpochMillis.takeIf { it > 0L } ?: aggregateRevision,
                    now
                ),
                categoryUpdatedAtEpochMillis = sanitizeTimestamp(
                    slot.categoryUpdatedAtEpochMillis.takeIf { it > 0L } ?: aggregateRevision,
                    now
                ),
                noteUpdatedAtEpochMillis = sanitizeTimestamp(
                    slot.noteUpdatedAtEpochMillis.takeIf { it > 0L } ?: aggregateRevision,
                    now
                ),
                accumulatedUpdatedAtEpochMillis = sanitizeTimestamp(
                    slot.accumulatedUpdatedAtEpochMillis.takeIf { it > 0L } ?: aggregateRevision,
                    now
                ),
                runningUpdatedAtEpochMillis = sanitizeTimestamp(
                    slot.runningUpdatedAtEpochMillis.takeIf { it > 0L } ?: aggregateRevision,
                    now
                ),
                microBreakUpdatedAtEpochMillis = sanitizeTimestamp(
                    slot.microBreakUpdatedAtEpochMillis.takeIf { it > 0L } ?: aggregateRevision,
                    now
                )
            ).sanitizedMicroBreakState(now)
        } ?: TimerSlot(id = slotId, updatedAt = 0L)
    } + slots
        .filterNot { slot -> slot.id in DEFAULT_SLOT_ID_RANGE }
        .groupBy(TimerSlot::id)
        .mapNotNull { (_, matching) -> matching.maxByOrNull(TimerSlot::updatedAt) }
        .map { slot ->
            val aggregateRevision = sanitizeTimestamp(slot.updatedAt, now)
            slot.copy(
                title = slot.title,
                note = slot.note,
                accumulatedMillis = sanitizeTrackedDuration(slot.accumulatedMillis),
                runningSinceEpochMillis = slot.runningSinceEpochMillis?.let { sanitizeRunningTimestamp(it, now) },
                updatedAt = aggregateRevision,
                titleUpdatedAtEpochMillis = sanitizeTimestamp(
                    slot.titleUpdatedAtEpochMillis.takeIf { it > 0L } ?: aggregateRevision,
                    now
                ),
                categoryUpdatedAtEpochMillis = sanitizeTimestamp(
                    slot.categoryUpdatedAtEpochMillis.takeIf { it > 0L } ?: aggregateRevision,
                    now
                ),
                noteUpdatedAtEpochMillis = sanitizeTimestamp(
                    slot.noteUpdatedAtEpochMillis.takeIf { it > 0L } ?: aggregateRevision,
                    now
                ),
                accumulatedUpdatedAtEpochMillis = sanitizeTimestamp(
                    slot.accumulatedUpdatedAtEpochMillis.takeIf { it > 0L } ?: aggregateRevision,
                    now
                ),
                runningUpdatedAtEpochMillis = sanitizeTimestamp(
                    slot.runningUpdatedAtEpochMillis.takeIf { it > 0L } ?: aggregateRevision,
                    now
                ),
                microBreakUpdatedAtEpochMillis = sanitizeTimestamp(
                    slot.microBreakUpdatedAtEpochMillis.takeIf { it > 0L } ?: aggregateRevision,
                    now
                )
            ).sanitizedMicroBreakState(now)
        }
    val repairedSlotOrder = normalizeSlotOrder(slotOrder)
    val normalizedSessions = sessions
        .map { session ->
            session.copy(
                slotTitle = session.slotTitle,
                categoryId = session.categoryId,
                startedAtEpochMillis = sanitizeTimestamp(session.startedAtEpochMillis, now),
                endedAtEpochMillis = sanitizeTimestamp(session.endedAtEpochMillis, now),
                durationMillis = sanitizeTrackedDuration(session.durationMillis),
                updatedAtEpochMillis = sanitizeTimestamp(
                    session.updatedAtEpochMillis.takeIf { it > 0L }
                        ?: maxOf(session.startedAtEpochMillis, session.endedAtEpochMillis),
                    now
                )
            )
        }
    val repairedSessions = (
        normalizedSessions.filter { it.id.isBlank() } +
            normalizedSessions
                .filter { it.id.isNotBlank() }
                .groupBy(TimerSession::id)
                .mapNotNull { (_, matching) ->
                    matching.maxByOrNull(TimerSession::updatedAtEpochMillis)
                }
        )
        .filter { session ->
            survivesTombstone(
                TOMBSTONE_ENTITY_SESSION,
                session.id,
                session.updatedAtEpochMillis
            )
        }
        .sortedByDescending(TimerSession::endedAtEpochMillis)
    val normalizedArchivedTasks = archivedTasks
        .map { archivedTask ->
            archivedTask.copy(
                title = archivedTask.title,
                categoryId = archivedTask.categoryId,
                note = archivedTask.note,
                accumulatedMillis = sanitizeTrackedDuration(archivedTask.accumulatedMillis),
                archivedAtEpochMillis = sanitizeTimestamp(archivedTask.archivedAtEpochMillis, now),
                updatedAtEpochMillis = sanitizeTimestamp(
                    archivedTask.updatedAtEpochMillis.takeIf { it > 0L }
                        ?: archivedTask.archivedAtEpochMillis,
                    now
                )
            )
        }
    val repairedArchivedTasks = (
        normalizedArchivedTasks.filter { it.id.isBlank() } +
            normalizedArchivedTasks
                .filter { it.id.isNotBlank() }
                .groupBy(ArchivedTask::id)
                .mapNotNull { (_, matching) -> matching.maxByOrNull(ArchivedTask::updatedAtEpochMillis) }
        )
        .filter { archivedTask ->
            survivesTombstone(
                TOMBSTONE_ENTITY_ARCHIVED_TASK,
                archivedTask.id,
                archivedTask.updatedAtEpochMillis
            )
        }
        .sortedByDescending(ArchivedTask::archivedAtEpochMillis)
    val normalizedNotes = notes
        .map { note ->
            val createdAt = sanitizeTimestamp(note.createdAtEpochMillis, now)
            val deletedAt = note.deletedAtEpochMillis?.let { sanitizeTimestamp(it, now) }
            val updatedAt = sanitizeTimestamp(
                maxOf(note.updatedAtEpochMillis, deletedAt ?: 0L),
                now
            )
            val sanitizedAttachments = sanitizeNoteAttachments(note.attachments, now)
                .filter { attachment ->
                    survivesTombstone(
                        TOMBSTONE_ENTITY_NOTE_ATTACHMENT,
                        attachment.id,
                        attachment.revisionEpochMillis()
                    ) && survivesTombstone(
                        TOMBSTONE_ENTITY_NOTE_MEDIA,
                        attachment.id,
                        attachment.revisionEpochMillis()
                    )
                }
            val encrypted = note.encryption != null
            val protectionRevision = checkNotNull(note.validatedProtectionStateRevisionOrNull()) {
                "Note protection metadata is invalid."
            }
            val persistedAttachments = if (encrypted) emptyList() else sanitizedAttachments
            val validAttachmentIds = persistedAttachments
                .mapNotNullTo(linkedSetOf()) { it.id.takeIf(String::isNotBlank) }
            note.copy(
                title = if (encrypted) "" else note.title,
                content = if (encrypted) "" else note.content,
                document = if (encrypted) {
                    NoteDocument()
                } else {
                    note.document.sanitized(validAttachmentIds = validAttachmentIds, now = now)
                },
                accentSeed = note.accentSeed,
                folderId = note.folderId,
                attachments = persistedAttachments,
                revisions = if (encrypted) {
                    emptyList()
                } else {
                    note.revisions
                        .map {
                            it.sanitized(
                                currentAttachments = persistedAttachments,
                                legacyKind = note.kind.takeIf { schemaVersion < 12 },
                                now = now
                            )
                        }
                        .groupBy(NoteRevisionSnapshot::id)
                        .mapNotNull { (_, matching) ->
                            matching.maxByOrNull(NoteRevisionSnapshot::updatedAtEpochMillis)
                        }
                        .sortedByDescending(NoteRevisionSnapshot::capturedAtEpochMillis)
                },
                versions = if (encrypted) {
                    emptyList()
                } else {
                    note.versions
                        .map { version ->
                            version.sanitized(
                                currentAttachments = persistedAttachments,
                                ownerNoteId = note.id,
                                now = now
                            )
                        }
                },
                latestVersionId = if (encrypted) "" else note.latestVersionId,
                protectionStateRevision = protectionRevision,
                createdAtEpochMillis = createdAt,
                updatedAtEpochMillis = updatedAt,
                deletedAtEpochMillis = deletedAt
            ).let { normalized ->
                if (encrypted) normalized else normalized.repairVersionStack(now)
            }
        }
    val repairedNotes = (
        normalizedNotes.filter { it.id.isBlank() } +
            normalizedNotes
                .filter { it.id.isNotBlank() }
                .groupBy(NoteEntry::id)
                .mapNotNull { (_, matching) ->
                    mergeSanitizedDuplicateNoteGroup(matching, now)
                }
        )
        .filter { note ->
            survivesTombstone(
                TOMBSTONE_ENTITY_NOTE,
                note.id,
                note.updatedAtEpochMillis
            )
        }
        .sortedWith(
            compareBy<NoteEntry> { it.deletedAtEpochMillis != null }
                .thenByDescending(NoteEntry::pinned)
                .thenByDescending(NoteEntry::updatedAtEpochMillis)
                .thenByDescending(NoteEntry::createdAtEpochMillis)
        )
    val repairedNotePreferences = notePreferences
    val repairedFinanceProfileUpdatedAt = sanitizeTimestamp(financeProfileUpdatedAtEpochMillis, now)
    val sanitizedFinanceProfile = financeProfile.sanitized()
    val repairedFinanceDayLedgerRevisions = sanitizedFinanceProfile.dailyLedgers.keys
        .mapNotNull { dayKey ->
            val revision = sanitizeTimestamp(
                financeDayLedgerRevisions[dayKey] ?: repairedFinanceProfileUpdatedAt,
                now
            )
            dayKey.takeIf {
                survivesTombstone(TOMBSTONE_ENTITY_FINANCE_DAY_LEDGER, dayKey, revision)
            }?.let { it to revision }
        }
        .toMap(linkedMapOf())
    val repairedFinanceMonthSnapshotRevisions = sanitizedFinanceProfile.monthlySnapshots.keys
        .mapNotNull { monthKey ->
            val revision = sanitizeTimestamp(
                financeMonthSnapshotRevisions[monthKey] ?: repairedFinanceProfileUpdatedAt,
                now
            )
            monthKey.takeIf {
                survivesTombstone(TOMBSTONE_ENTITY_FINANCE_MONTH_SNAPSHOT, monthKey, revision)
            }?.let { it to revision }
        }
        .toMap(linkedMapOf())
    val repairedFinanceProfile = sanitizedFinanceProfile.copy(
        dailyLedgers = sanitizedFinanceProfile.dailyLedgers.filterKeys(repairedFinanceDayLedgerRevisions::containsKey),
        monthlySnapshots = sanitizedFinanceProfile.monthlySnapshots.filterKeys(
            repairedFinanceMonthSnapshotRevisions::containsKey
        )
    )
    val repairedSyncConflictHistory = syncConflictHistory.map { conflict ->
        conflict.copy(
            losingRevisionEpochMillis = sanitizeTimestamp(conflict.losingRevisionEpochMillis, now),
            capturedAtEpochMillis = sanitizeTimestamp(conflict.capturedAtEpochMillis, now)
        )
    }
    return copy(
        schemaVersion = APP_DATA_SCHEMA_VERSION,
        categories = repairedCategories,
        slots = repairedSlots,
        slotOrder = repairedSlotOrder,
        slotOrderUpdatedAtEpochMillis = sanitizeTimestamp(slotOrderUpdatedAtEpochMillis, now),
        sessions = repairedSessions,
        archivedTasks = repairedArchivedTasks,
        noteFolders = repairedNoteFolders,
        notes = repairedNotes,
        notePreferences = repairedNotePreferences,
        notePreferencesUpdatedAtEpochMillis = sanitizeTimestamp(notePreferencesUpdatedAtEpochMillis, now),
        financeProfile = repairedFinanceProfile,
        financeProfileUpdatedAtEpochMillis = repairedFinanceProfileUpdatedAt,
        financeDayLedgerRevisions = repairedFinanceDayLedgerRevisions,
        financeMonthSnapshotRevisions = repairedFinanceMonthSnapshotRevisions,
        themeMode = if (themeMode == ThemeMode.OLED) ThemeMode.DARK else themeMode,
        oledThemeEnabled = oledThemeEnabled || themeMode == ThemeMode.OLED,
        themeModeUpdatedAtEpochMillis = sanitizeTimestamp(themeModeUpdatedAtEpochMillis, now),
        tombstones = repairedTombstones,
        syncConflictHistory = repairedSyncConflictHistory
    )
}

fun TimerSlot.isBlankSlate(): Boolean {
    NativeOptimizerBridge.isTimerSlotBlankSlate(
        title = title,
        hasCategory = categoryId != null,
        note = note,
        accumulatedMillis = accumulatedMillis,
        runningSinceEpochMillis = runningSinceEpochMillis,
        phase = microBreakPhase,
        cycleIndex = microBreakCycleIndex,
        phaseProgressMillis = microBreakPhaseProgressMillis
    )?.let { return it }

    return title.isBlank() &&
        categoryId == null &&
        note.isBlank() &&
        accumulatedMillis == 0L &&
        runningSinceEpochMillis == null &&
        microBreakPhase == MicroBreakPhase.FOCUS &&
        microBreakCycleIndex == 0 &&
        microBreakPhaseProgressMillis == 0L
}

fun TimerSlot.canArchiveTask(): Boolean = !isBlankSlate()

fun TimerSlot.canReceiveArchivedTask(): Boolean = isBlankSlate()

fun ArchivedTask.displayTitle(): String {
    NativeOptimizerBridge.archivedTaskDisplayTitle(title, originalSlotId)?.let { return it }
    return title.ifBlank { "任务 ${originalSlotId.toString().padStart(2, '0')}" }
}

fun NoteEntry.plainContent(preserveStructure: Boolean = true): String {
    if (isEncryptionLocked()) return ""
    return presentationDocument().plainText(preserveStructure = preserveStructure)
}

fun NoteEntry.displayTitle(): String {
    if (isEncryptionLocked()) {
        return if (kind == NoteEntryKind.DOCUMENT) "已加密笔记" else "已加密便签"
    }
    return smartisanDigest().title
}

fun NoteEntry.previewBody(): String {
    if (isEncryptionLocked()) return "点按后输入密码解锁"
    return smartisanDigest().preview
}

fun NoteEntry.isBlankDraft(): Boolean {
    if (encryption != null) return false
    NativeOptimizerBridge.isNoteBlankDraftJson(
        noteJson = appDataSanitizeJson.encodeToString<NoteEntry>(this),
        now = System.currentTimeMillis()
    )?.let { return it }
    return title.isBlank() && resolvedDocument().isBlank() && attachments.isEmpty()
}

fun NoteEntry.isDeleted(): Boolean = deletedAtEpochMillis != null

fun NoteEntry.isEncrypted(): Boolean = encryption != null

fun NoteEntry.isEncryptionLocked(): Boolean = encryption != null && !encryptionUnlocked

internal class NoteProtectionStateConflictException(message: String) : IllegalStateException(message)

internal class NativeNoteUpsertContractException(message: String) : IllegalStateException(message)

internal fun NoteEntry.validatedProtectionStateRevisionOrNull(): Long? {
    if (protectionStateRevision < 0L) return null
    val envelope = encryption ?: return protectionStateRevision
    if (envelope.protectionRevision <= 0L) return null
    val effective = if (protectionStateRevision == 0L) envelope.protectionRevision else protectionStateRevision
    return effective.takeIf { it == envelope.protectionRevision }
}

internal fun NoteEntry.effectiveProtectionStateRevision(): Long {
    return validatedProtectionStateRevisionOrNull()
        ?: throw NoteProtectionStateConflictException(
            "Note protection state revision does not match its encryption envelope."
        )
}

internal fun sameNoteEncryptionGeneration(
    left: NoteEncryptionEnvelope,
    right: NoteEncryptionEnvelope
): Boolean {
    return left.formatVersion == right.formatVersion &&
        left.keyId == right.keyId &&
        left.protectionRevision == right.protectionRevision &&
        left.cipherSuite == right.cipherSuite &&
        left.kdf == right.kdf &&
        left.memoryKiB == right.memoryKiB &&
        left.iterations == right.iterations &&
        left.parallelism == right.parallelism &&
        left.saltBase64 == right.saltBase64 &&
        left.keyNonceBase64 == right.keyNonceBase64 &&
        left.wrappedKeyBase64 == right.wrappedKeyBase64
}

internal fun validateNoteProtectionTransition(existing: NoteEntry?, incoming: NoteEntry): Long {
    val incomingRevision = incoming.validatedProtectionStateRevisionOrNull()
        ?: throw NoteProtectionStateConflictException("Incoming note protection metadata is invalid.")
    if (existing == null) return incomingRevision
    val existingRevision = existing.validatedProtectionStateRevisionOrNull()
        ?: throw NoteProtectionStateConflictException("Stored note protection metadata is invalid.")
    if (incomingRevision < existingRevision) {
        throw NoteProtectionStateConflictException("Note protection state cannot move backwards.")
    }
    val isNextRevision = existingRevision < Long.MAX_VALUE &&
        incomingRevision == existingRevision + 1L
    when (val existingEnvelope = existing.encryption) {
        null -> when (incoming.encryption) {
            null -> if (incomingRevision != existingRevision) {
                throw NoteProtectionStateConflictException(
                    "Plaintext edits cannot change protection history."
                )
            }
            else -> if (!isNextRevision) {
                throw NoteProtectionStateConflictException(
                    "Enabling protection must advance exactly one generation."
                )
            }
        }
        else -> when (val incomingEnvelope = incoming.encryption) {
            null -> if (!isNextRevision) {
                throw NoteProtectionStateConflictException(
                    "Disabling protection must advance exactly one generation."
                )
            }
            else -> if (incomingRevision == existingRevision) {
                if (!sameNoteEncryptionGeneration(existingEnvelope, incomingEnvelope)) {
                    throw NoteProtectionStateConflictException(
                        "An encrypted note cannot fork its key generation."
                    )
                }
            } else if (!isNextRevision || existingEnvelope.keyId == incomingEnvelope.keyId) {
                throw NoteProtectionStateConflictException(
                    "Changing an encrypted note password must rotate exactly one key generation."
                )
            }
        }
    }
    return incomingRevision
}

internal fun NoteEntry.hasAeadCiphertextRecoveryEnvelope(): Boolean {
    val envelope = encryption ?: return false
    val effectiveRevision = validatedProtectionStateRevisionOrNull() ?: return false
    return !encryptionUnlocked &&
        title.isEmpty() && content.isEmpty() && document == NoteDocument() &&
        attachments.isEmpty() && revisions.isEmpty() && versions.isEmpty() &&
        latestVersionId.isEmpty() &&
        envelope.formatVersion == 1 && envelope.cipherSuite == "AES-256-GCM" &&
        envelope.kdf == "Argon2id" && envelope.protectionRevision > 0L &&
        effectiveRevision == envelope.protectionRevision &&
        envelope.memoryKiB > 0 && envelope.iterations > 0 && envelope.parallelism > 0 &&
        hasDecodedSize(
            envelope.keyId,
            exactBytes = 16,
            flags = Base64.URL_SAFE or Base64.NO_PADDING or Base64.NO_WRAP
        ) &&
        hasDecodedSize(envelope.saltBase64, exactBytes = 16) &&
        hasDecodedSize(envelope.keyNonceBase64, exactBytes = 12) &&
        hasDecodedSize(envelope.wrappedKeyBase64, exactBytes = 48) &&
        hasDecodedSize(envelope.contentNonceBase64, exactBytes = 12) &&
        hasDecodedSize(envelope.ciphertextBase64, minimumBytes = 16)
}

private fun hasDecodedSize(
    value: String,
    exactBytes: Int? = null,
    minimumBytes: Int = 0,
    flags: Int = Base64.NO_WRAP
): Boolean {
    val size = runCatching { Base64.decode(value, flags).size }.getOrNull() ?: return false
    return size >= minimumBytes && (exactBytes == null || size == exactBytes)
}

fun NoteEntry.isStickyNote(): Boolean = kind == NoteEntryKind.STICKY

fun NoteEntry.isNotebookDocument(): Boolean = kind == NoteEntryKind.DOCUMENT

fun NoteEntry.attachmentCount(kind: NoteAttachmentKind? = null): Int {
    if (isEncryptionLocked()) return 0
    NativeOptimizerBridge.countNoteAttachments(
        attachmentKindCodes = IntArray(attachments.size) { index -> attachments[index].kind.ordinal },
        targetKindCode = kind?.ordinal ?: -1
    )?.let { return it }
    return attachments.count { attachment -> kind == null || attachment.kind == kind }
}

fun NoteEntry.checklistStats(): NoteChecklistStats? {
    return resolvedDocument().checklistStats()
}

fun AppData.activeNotes(): List<NoteEntry> {
    NativeOptimizerBridge.noteVisibilityIndices(
        appDataJson = appDataSanitizeJson.encodeToString<AppData>(this),
        deleted = false
    )?.let { indices ->
        return indices.asIterable().mapNotNull(notes::getOrNull)
    }
    return notes.filterNot(NoteEntry::isDeleted)
}

fun AppData.trashedNotes(): List<NoteEntry> {
    NativeOptimizerBridge.noteVisibilityIndices(
        appDataJson = appDataSanitizeJson.encodeToString<AppData>(this),
        deleted = true
    )?.let { indices ->
        return indices.asIterable().mapNotNull(notes::getOrNull)
    }
    return notes.filter(NoteEntry::isDeleted)
}

fun AppData.activeStickyNotes(): List<NoteEntry> = activeNotes().filter(NoteEntry::isStickyNote)

fun AppData.activeNotebookDocuments(): List<NoteEntry> = activeNotes().filter(NoteEntry::isNotebookDocument)

fun AppData.trashedNotebookDocuments(): List<NoteEntry> =
    trashedNotes().filter(NoteEntry::isNotebookDocument)

internal fun AppData.allNoteAttachments(): List<NoteAttachment> = notes.flatMap { note ->
    note.attachments +
        note.revisions.flatMap(NoteRevisionSnapshot::attachments) +
        note.versions.flatMap(NoteVersionSnapshot::attachments)
}

internal fun AppData.withTombstonesAdded(newTombstones: List<DataTombstone>): AppData {
    if (newTombstones.isEmpty()) {
        return this
    }
    val newestByEntity = (tombstones + newTombstones)
        .groupBy { tombstone -> tombstone.entityType to tombstone.entityId }
        .mapNotNull { (_, matching) -> matching.maxByOrNull(DataTombstone::deletedAtEpochMillis) }
        .sortedByDescending(DataTombstone::deletedAtEpochMillis)
    return copy(tombstones = newestByEntity)
}

internal fun AppData.withEmptyNoteTrash(now: Long = System.currentTimeMillis()): NoteTrashEmptyResult {
    val trashedNotes = notes.filter(NoteEntry::isDeleted)
    val removedAttachments = trashedNotes.flatMap { note ->
        note.attachments +
            note.revisions.flatMap(NoteRevisionSnapshot::attachments) +
            note.versions.flatMap(NoteVersionSnapshot::attachments)
    }
    val remainingNotes = notes.filterNot(NoteEntry::isDeleted)
    val remainingAttachmentIds = remainingNotes
        .flatMap { note ->
            note.attachments +
                note.revisions.flatMap(NoteRevisionSnapshot::attachments) +
                note.versions.flatMap(NoteVersionSnapshot::attachments)
        }
        .mapTo(linkedSetOf(), NoteAttachment::id)
    val mediaTombstones = removedAttachments
        .asSequence()
        .map(NoteAttachment::id)
        .filter(String::isNotBlank)
        .filterNot(remainingAttachmentIds::contains)
        .distinct()
        .map { attachmentId ->
            DataTombstone(TOMBSTONE_ENTITY_NOTE_MEDIA, attachmentId, now)
        }
        .toList()
    return NoteTrashEmptyResult(
        appData = copy(notes = remainingNotes).withTombstonesAdded(
            trashedNotes.map { note ->
                DataTombstone(
                    entityType = TOMBSTONE_ENTITY_NOTE,
                    entityId = note.id,
                    deletedAtEpochMillis = now
                )
            } + mediaTombstones
        ),
        attachmentsToDelete = removedAttachments
    )
}

fun AppData.findNoteFolder(folderId: String?): NoteFolder? {
    return noteFolders.firstOrNull { it.id == folderId }
}

fun AppData.sortedActiveNotes(folderId: String? = null): List<NoteEntry> {
    val filtered = activeNotes().filter { note ->
        folderId == null || note.folderId == folderId
    }
    NativeOptimizerBridge.sortNoteIndices(
        sortModeCode = notePreferences.sortMode.ordinal,
        pinnedFlags = BooleanArray(filtered.size) { index -> filtered[index].pinned },
        createdAtEpochMillis = LongArray(filtered.size) { index -> filtered[index].createdAtEpochMillis },
        updatedAtEpochMillis = LongArray(filtered.size) { index -> filtered[index].updatedAtEpochMillis },
        titles = Array(filtered.size) { index -> filtered[index].displayTitle() }
    )?.let { sortedIndices ->
        return sortedIndices.map(filtered::get)
    }
    return filtered.sortedWith(noteComparator(notePreferences.sortMode))
}

fun AppData.sortedActiveStickyNotes(folderId: String? = null): List<NoteEntry> =
    sortedActiveNotes(folderId).filter(NoteEntry::isStickyNote)

fun AppData.sortedActiveNotebookDocuments(folderId: String? = null): List<NoteEntry> =
    sortedActiveNotes(folderId).filter(NoteEntry::isNotebookDocument)

fun AppData.sortedTrashedNotes(): List<NoteEntry> {
    val trashed = trashedNotes()
    NativeOptimizerBridge.sortTrashedNoteIndices(
        deletedAtEpochMillis = LongArray(trashed.size) { index -> trashed[index].deletedAtEpochMillis ?: Long.MIN_VALUE },
        updatedAtEpochMillis = LongArray(trashed.size) { index -> trashed[index].updatedAtEpochMillis }
    )?.let { sortedIndices ->
        return sortedIndices.map(trashed::get)
    }
    return trashed.sortedWith(
        compareByDescending<NoteEntry> { it.deletedAtEpochMillis ?: Long.MIN_VALUE }
            .thenByDescending(NoteEntry::updatedAtEpochMillis)
    )
}

fun AppData.sortedTrashedNotebookDocuments(): List<NoteEntry> =
    sortedTrashedNotes().filter(NoteEntry::isNotebookDocument)

fun AppData.noteFolderCounts(): Map<String, Int> {
    NativeOptimizerBridge.noteFolderCounts(
        appDataJson = appDataSanitizeJson.encodeToString<AppData>(this)
    )?.let { return it }
    return activeNotes()
        .mapNotNull(NoteEntry::folderId)
        .groupingBy { it }
        .eachCount()
}

fun AppData.restoreTargetSlotId(archivedTask: ArchivedTask): Int? {
    NativeOptimizerBridge.restoreTargetSlotId(
        originalSlotId = archivedTask.originalSlotId,
        slotIds = IntArray(slots.size) { index -> slots[index].id },
        blankFlags = BooleanArray(slots.size) { index -> slots[index].canReceiveArchivedTask() }
    )?.let { return it }

    return slots.firstOrNull { slot ->
        slot.id == archivedTask.originalSlotId && slot.canReceiveArchivedTask()
    }?.id ?: slots.firstOrNull(TimerSlot::canReceiveArchivedTask)?.id
}

fun AppData.withDeletedSession(sessionId: String): AppData {
    val deletedAt = System.currentTimeMillis()
    NativeOptimizerBridge.deleteSessionAppDataJson(
        appDataJson = appDataSanitizeJson.encodeToString<AppData>(this),
        sessionId = sessionId,
        now = deletedAt
    )?.let { updatedJson ->
        runCatching {
            appDataSanitizeJson.decodeFromString<AppData>(updatedJson)
        }.getOrNull()
    }?.let { return it }
    return copy(sessions = sessions.filterNot { it.id == sessionId }).withTombstonesAdded(
        listOf(DataTombstone(TOMBSTONE_ENTITY_SESSION, sessionId, deletedAt))
    )
}

fun AppData.notebookDocumentFolderCounts(): Map<String, Int> {
    return activeNotebookDocuments()
        .mapNotNull(NoteEntry::folderId)
        .groupingBy { it }
        .eachCount()
}

fun AppData.withDeletedArchivedTask(archivedTaskId: String): AppData {
    val deletedAt = System.currentTimeMillis()
    NativeOptimizerBridge.deleteArchivedTaskAppDataJson(
        appDataJson = appDataSanitizeJson.encodeToString<AppData>(this),
        archivedTaskId = archivedTaskId,
        now = deletedAt
    )?.let { updatedJson ->
        runCatching {
            appDataSanitizeJson.decodeFromString<AppData>(updatedJson)
        }.getOrNull()
    }?.let { return it }
    return copy(archivedTasks = archivedTasks.filterNot { it.id == archivedTaskId }).withTombstonesAdded(
        listOf(DataTombstone(TOMBSTONE_ENTITY_ARCHIVED_TASK, archivedTaskId, deletedAt))
    )
}

fun AppData.homeFocusSuggestion(): HomeFocusSuggestion {
    NativeOptimizerBridge.homeFocusSuggestion(
        slotIds = IntArray(slots.size) { index -> slots[index].id },
        blankFlags = IntArray(slots.size) { index -> if (slots[index].isBlankSlate()) 1 else 0 },
        runningSinceEpochMillis = LongArray(slots.size) { index -> slots[index].runningSinceEpochMillis ?: -1L },
        updatedAtEpochMillis = LongArray(slots.size) { index -> slots[index].updatedAt }
    )?.let { return it }

    val runningSlot = slots
        .filter { it.runningSinceEpochMillis != null }
        .maxByOrNull { it.runningSinceEpochMillis ?: Long.MIN_VALUE }
    if (runningSlot != null) {
        return HomeFocusSuggestion(
            slotId = runningSlot.id,
            kind = HomeFocusKind.RUNNING
        )
    }

    val resumableSlot = slots
        .filterNot(TimerSlot::isBlankSlate)
        .maxByOrNull(TimerSlot::updatedAt)
    if (resumableSlot != null) {
        return HomeFocusSuggestion(
            slotId = resumableSlot.id,
            kind = HomeFocusKind.RESUME
        )
    }

    val emptySlotId = slots.minByOrNull(TimerSlot::id)?.id ?: 1
    return HomeFocusSuggestion(
        slotId = emptySlotId,
        kind = HomeFocusKind.START_FRESH
    )
}

internal fun TimerSlot.safeElapsedMillis(now: Long): Long {
    NativeOptimizerBridge.safeElapsedMillis(
        accumulatedMillis = accumulatedMillis,
        runningSinceEpochMillis = runningSinceEpochMillis,
        phase = microBreakPhase,
        now = now
    )?.let { return it }

    val baseDuration = sanitizeTrackedDuration(accumulatedMillis)
    val runningDuration = if (microBreakPhase == MicroBreakPhase.FOCUS) {
        safeElapsedSince(runningSinceEpochMillis, now)
    } else {
        0L
    }
    return saturatedDurationAdd(baseDuration, runningDuration)
}

private fun NoteAttachment.sanitized(now: Long): NoteAttachment {
    val sanitizedCreatedAt = sanitizeTimestamp(createdAtEpochMillis, now)
    return copy(
        // fileName is a durable reference to an existing blob. Rewriting it here
        // without atomically renaming the file makes valid media disappear.
        fileName = fileName,
        displayName = displayName,
        mimeType = mimeType,
        width = width.coerceAtLeast(0),
        height = height.coerceAtLeast(0),
        sizeBytes = sizeBytes.coerceAtLeast(0L),
        sha256 = sha256,
        createdAtEpochMillis = sanitizedCreatedAt,
        updatedAtEpochMillis = sanitizeTimestamp(
            updatedAtEpochMillis.takeIf { it > 0L } ?: sanitizedCreatedAt,
            now
        )
    )
}

internal fun NoteAttachment.revisionEpochMillis(): Long =
    updatedAtEpochMillis.takeIf { it > 0L } ?: createdAtEpochMillis.coerceAtLeast(0L)

internal fun sanitizeNoteAttachments(
    attachments: List<NoteAttachment>,
    now: Long
): List<NoteAttachment> {
    val normalized = attachments.map { it.sanitized(now) }
    return normalized.filter { it.id.isBlank() } +
        normalized
            .filter { it.id.isNotBlank() }
            .groupBy(NoteAttachment::id)
            .mapNotNull { (_, matching) -> matching.maxByOrNull(NoteAttachment::revisionEpochMillis) }
}

private fun noteComparator(sortMode: NoteSortMode): Comparator<NoteEntry> {
    val base = when (sortMode) {
        NoteSortMode.CREATED_DESC -> compareByDescending<NoteEntry>(NoteEntry::createdAtEpochMillis)
            .thenByDescending(NoteEntry::updatedAtEpochMillis)
        NoteSortMode.CREATED_ASC -> Comparator<NoteEntry> { left, right ->
            compareValuesBy(left, right, NoteEntry::createdAtEpochMillis)
                .takeIf { it != 0 }
                ?: String.CASE_INSENSITIVE_ORDER.compare(left.displayTitle(), right.displayTitle())
        }
        NoteSortMode.TITLE_ASC -> Comparator<NoteEntry> { left, right ->
            String.CASE_INSENSITIVE_ORDER.compare(left.displayTitle(), right.displayTitle())
                .takeIf { it != 0 }
                ?: compareValuesBy(left, right, NoteEntry::updatedAtEpochMillis)
        }
        NoteSortMode.UPDATED_DESC -> compareByDescending<NoteEntry>(NoteEntry::updatedAtEpochMillis)
            .thenByDescending(NoteEntry::createdAtEpochMillis)
    }
    return Comparator { left, right ->
        compareValuesBy(right, left, NoteEntry::pinned)
            .takeIf { it != 0 }
            ?: base.compare(left, right)
    }
}

private fun sanitizeTimestamp(value: Long, now: Long): Long = value.coerceAtLeast(0L)

private fun sanitizeRunningTimestamp(value: Long, now: Long): Long? = value.coerceAtLeast(0L)

internal fun sanitizeTrackedDuration(value: Long): Long = value.coerceAtLeast(0L)

internal fun saturatedDurationAdd(left: Long, right: Long): Long {
    val safeLeft = left.coerceAtLeast(0L)
    val safeRight = right.coerceAtLeast(0L)
    return if (safeLeft > Long.MAX_VALUE - safeRight) Long.MAX_VALUE else safeLeft + safeRight
}

private val accentSeeds = setOf("red", "blue", "green", "amber", "teal")
private val legacyGarbledCategoryNames = mapOf(
    "宸ヤ綔" to "工作",
    "瀛︿範" to "学习",
    "杩愬姩" to "运动",
    "鐢熸椿" to "生活"
)

private fun String.normalizedCategoryName(): String {
    val trimmed = trim()
    return legacyGarbledCategoryNames[trimmed] ?: trimmed.ifBlank { "未分类" }
}

internal fun safeElapsedSince(startedAtEpochMillis: Long?, now: Long): Long {
    if (startedAtEpochMillis == null) {
        return 0L
    }
    if (startedAtEpochMillis < 0L || startedAtEpochMillis > now) {
        return 0L
    }
    return now - startedAtEpochMillis
}

private fun NoteEntry.smartisanDigest(): com.ofairyo.gridtimer.core.SmartNoteDigest {
    if (isEncryptionLocked()) {
        return com.ofairyo.gridtimer.core.SmartNoteDigest(
            title = if (kind == NoteEntryKind.DOCUMENT) "已加密笔记" else "已加密便签",
            preview = "点按后输入密码解锁"
        )
    }
    val resolvedDocument = resolvedDocument()
    val plainContent = if (resolvedDocument.blocks.isNotEmpty() && resolvedDocument.blocks.all { it.type == NoteBlockType.IMAGE }) {
        ""
    } else {
        resolvedDocument.plainText(preserveStructure = true)
    }
    return NativeOptimizerBridge.deriveSmartNoteDigest(
        title = title.trim().take(MAX_NOTE_TITLE_LENGTH),
        content = plainContent.take(MAX_NOTE_CONTENT_LENGTH),
        attachmentCount = attachmentCount()
    )
}

internal fun String.toDisplayNoteLine(preserveStructure: Boolean): String {
    NativeOptimizerBridge.displayNoteLine(this, preserveStructure)?.let { return it }

    val trimmed = trim()
    if (trimmed.isEmpty()) {
        return ""
    }
    val plainBold = trimmed
        .replace("**", "")
        .replace("__", "")
    val centeredPayload = when {
        plainBold.startsWith(LEGACY_NOTE_CENTER_PREFIX) -> plainBold.removePrefix(LEGACY_NOTE_CENTER_PREFIX).trimStart()
        NOTE_CENTER_BRACKET_REGEX.matches(plainBold) -> NOTE_CENTER_BRACKET_REGEX.matchEntire(plainBold)?.groupValues?.get(1)?.trim()
        else -> null
    }
    if (!centeredPayload.isNullOrBlank()) {
        return centeredPayload
    }
    return when {
        plainBold.startsWith(NOTE_TODO_PREFIX) -> {
            val payload = plainBold.removePrefix(NOTE_TODO_PREFIX).trimStart()
            if (preserveStructure) "☐ $payload" else payload
        }
        plainBold.startsWith(NOTE_DONE_PREFIX, ignoreCase = true) -> {
            val payload = plainBold.substring(NOTE_DONE_PREFIX.length).trimStart()
            if (preserveStructure) "☑ $payload" else payload
        }
        plainBold.startsWith(NOTE_HEADING_PREFIX) -> plainBold.removePrefix(NOTE_HEADING_PREFIX).trimStart()
        plainBold.startsWith(NOTE_QUOTE_PREFIX) -> {
            val payload = plainBold.removePrefix(NOTE_QUOTE_PREFIX).trimStart()
            if (preserveStructure) "“$payload”" else payload
        }
        plainBold.startsWith(NOTE_LIST_PREFIX) -> {
            val payload = plainBold.removePrefix(NOTE_LIST_PREFIX).trimStart()
     …62152 tokens truncated…                                    folderId = folderId
                                        )
                                    ),
                                    chooserTitle = "分享笔记"
                                )
                            }
                        )
                        PhysicalButton(
                            label = "分享长图",
                            icon = Icons.Rounded.Collections,
                            accent = editorAccent,
                            filled = true,
                            modifier = Modifier.weight(1f),
                            onClick = {
                                scope.launch {
                                    isRenderingLongImage = true
                                    exportNoteAsImage(
                                        context = context,
                                        workspaceKey = workspaceKey,
                                        note = latestNote.copy(
                                            title = titleText,
                                            content = contentFieldValue.text,
                                            accentSeed = accentSeed,
                                            pinned = pinned,
                                            folderId = folderId
                                        ),
                                        folder = folders.firstOrNull { it.id == folderId },
                                        shareAfterExport = true
                                    )
                                    isRenderingLongImage = false
                                }
                            }
                        )
                    }
                    PhysicalButton(
                        label = "移入回收站",
                        icon = Icons.Rounded.DeleteForever,
                        accent = MaterialTheme.colorScheme.primary,
                        filled = false,
                        onClick = onRequestDelete
                    )
                }
            }

            item {
                Spacer(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(16.dp)
                        .navigationBarsPadding()
                )
            }
        }

        if (isRenderingLongImage) {
            Surface(
                modifier = Modifier
                    .align(Alignment.Center)
                    .clip(RoundedCornerShape(24.dp)),
                color = MaterialTheme.colorScheme.surface
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 18.dp, vertical = 14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    CircularProgressIndicator(modifier = Modifier.size(20.dp), strokeWidth = 2.5.dp)
                    Text(text = "正在生成长图…", style = MaterialTheme.typography.bodyMedium)
                }
            }
        }

    }
}

@Composable
private fun EditableAttachmentCard(
    attachment: NoteAttachment,
    onOpen: () -> Unit,
    onDelete: () -> Unit
) {
    SmartisanCardSurface(
        modifier = Modifier.width(148.dp),
        accent = accentFor("teal"),
        shape = RoundedCornerShape(24.dp),
        containerColor = MaterialTheme.colorScheme.surface,
        shadowElevation = 4.dp
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            NoteThumbnailBox(
                attachment = attachment,
                width = 124.dp,
                height = 108.dp,
                onClick = onOpen
            )
            Text(
                text = attachment.displayName.ifBlank { "图片" },
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.SemiBold)
            )
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                PhysicalButton(
                    label = "预览",
                    icon = Icons.Rounded.Collections,
                    accent = accentFor("teal"),
                    filled = false,
                    modifier = Modifier.weight(1f),
                    onClick = onOpen
                )
                PhysicalButton(
                    label = "删掉",
                    icon = Icons.Rounded.DeleteForever,
                    accent = MaterialTheme.colorScheme.primary,
                    filled = false,
                    modifier = Modifier.weight(1f),
                    onClick = onDelete
                )
            }
        }
    }
}

@Composable
private fun NoteEditorActionToolbar(
    accent: Color,
    canUndo: Boolean,
    canRedo: Boolean,
    onUndo: () -> Unit,
    onRedo: () -> Unit,
    onToggleChecklistCompletion: () -> Unit,
    onToggleOrderedList: () -> Unit
) {
    SmartisanCardSurface(
        accent = accent,
        shape = RoundedCornerShape(28.dp),
        containerColor = MaterialTheme.colorScheme.surface,
        shadowElevation = 10.dp,
        borderColor = accent.copy(alpha = 0.14f)
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 8.dp, vertical = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            ToolbarPill(
                text = "撤销",
                icon = Icons.AutoMirrored.Rounded.Undo,
                enabled = canUndo,
                accent = accent,
                modifier = Modifier.weight(1f),
                onClick = onUndo
            )
            ToolbarPill(
                text = "重做",
                icon = Icons.AutoMirrored.Rounded.Redo,
                enabled = canRedo,
                accent = accent,
                modifier = Modifier.weight(1f),
                onClick = onRedo
            )
            ToolbarPill(
                text = "待办",
                icon = Icons.Rounded.CheckBox,
                enabled = true,
                accent = accentFor("green"),
                modifier = Modifier.weight(1f),
                onClick = onToggleChecklistCompletion
            )
            ToolbarPill(
                text = "编号",
                icon = Icons.Rounded.Title,
                enabled = true,
                accent = accentFor("blue"),
                modifier = Modifier.weight(1f),
                onClick = onToggleOrderedList
            )
        }
    }
}

@Composable
private fun ToolbarPill(
    text: String,
    icon: ImageVector,
    enabled: Boolean,
    accent: Color,
    modifier: Modifier = Modifier,
    onClick: () -> Unit
) {
    Surface(
        modifier = modifier
            .clip(RoundedCornerShape(18.dp))
            .clickable(enabled = enabled, onClick = onClick),
        color = if (enabled) accent.copy(alpha = 0.10f) else MaterialTheme.colorScheme.surfaceVariant,
        shape = RoundedCornerShape(18.dp)
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 10.dp, vertical = 12.dp),
            horizontalArrangement = Arrangement.Center,
            verticalAlignment = Alignment.CenterVertically
        ) {
            androidx.compose.material3.Icon(
                imageVector = icon,
                contentDescription = null,
                tint = if (enabled) accent else MaterialTheme.colorScheme.onSurface.copy(alpha = 0.32f)
            )
            Spacer(modifier = Modifier.width(6.dp))
            Text(
                text = text,
                style = MaterialTheme.typography.labelMedium.copy(
                    color = if (enabled) accent else MaterialTheme.colorScheme.onSurface.copy(alpha = 0.32f),
                    fontWeight = FontWeight.SemiBold
                )
            )
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun NoteFolderManagerDialog(
    folders: List<NoteFolder>,
    folderCounts: Map<String, Int>,
    onDismiss: () -> Unit,
    onCreateFolder: (String) -> Unit,
    onRenameFolder: (String, String) -> Unit,
    onDeleteFolder: (String) -> Unit
) {
    var newFolderName by rememberSaveable { mutableStateOf("") }
    val renameDrafts = remember(folders) {
        folders.associate { it.id to mutableStateOf(it.name) }
    }

    Dialog(onDismissRequest = onDismiss) {
        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .padding(20.dp),
            shape = RoundedCornerShape(32.dp),
            color = MaterialTheme.colorScheme.background
        ) {
            LazyColumn(
                modifier = Modifier.padding(20.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp)
            ) {
            item {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Column(
                        modifier = Modifier.weight(1f),
                        verticalArrangement = Arrangement.spacedBy(4.dp)
                    ) {
                        Text(
                            text = "管理文件夹",
                            style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.SemiBold)
                        )
                        Text(
                            text = "这里只整理笔记，不会影响计时器分类。",
                            style = MaterialTheme.typography.bodySmall.copy(
                                color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.62f)
                            )
                        )
                    }
                    CapsuleAction(text = "关闭", icon = Icons.Rounded.Close, onClick = onDismiss)
                }
            }
            item {
                SectionCard(title = "新建文件夹") {
                    SmartisanTextField(
                        value = newFolderName,
                        onValueChange = { newFolderName = it },
                        label = "名称",
                        hint = "例如灵感箱、项目复盘",
                        maxLength = 18,
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth()
                    )
                    Spacer(modifier = Modifier.height(12.dp))
                    PhysicalButton(
                        label = "添加文件夹",
                        icon = Icons.Rounded.Add,
                        accent = notesAccentColor,
                        filled = false,
                        onClick = {
                            val safeName = newFolderName.trim()
                            if (safeName.isNotBlank()) {
                                onCreateFolder(safeName)
                                newFolderName = ""
                            }
                        }
                    )
                }
            }
            items(folders, key = NoteFolder::id) { folder ->
                val draft = renameDrafts.getValue(folder.id)
                SmartisanCardSurface(
                    accent = accentFor("blue"),
                    shape = RoundedCornerShape(24.dp),
                    containerColor = MaterialTheme.colorScheme.surface,
                    shadowElevation = 4.dp
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        SmartisanTextField(
                            value = draft.value,
                            onValueChange = { draft.value = it },
                            label = "文件夹名称",
                            maxLength = 18,
                            singleLine = true,
                            modifier = Modifier.fillMaxWidth()
                        )
                        MiniChromeBadge(
                            label = "笔记 ${folderCounts[folder.id] ?: 0}",
                            accent = accentFor("blue")
                        )
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(12.dp)
                        ) {
                            PhysicalButton(
                                label = "保存名称",
                                icon = Icons.Rounded.Folder,
                                accent = accentFor("green"),
                                filled = false,
                                modifier = Modifier.weight(1f),
                                onClick = { onRenameFolder(folder.id, draft.value) }
                            )
                            PhysicalButton(
                                label = "删除文件夹",
                                icon = Icons.Rounded.FolderDelete,
                                accent = MaterialTheme.colorScheme.primary,
                                filled = false,
                                modifier = Modifier.weight(1f),
                                onClick = { onDeleteFolder(folder.id) }
                            )
                        }
                    }
                }
            }
            }
        }
    }
}

@Composable
private fun NoteDeleteDialog(
    target: DeleteTarget,
    onDismiss: () -> Unit,
    onConfirm: () -> Unit
) {
    Dialog(onDismissRequest = onDismiss) {
        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .padding(20.dp),
            shape = RoundedCornerShape(28.dp),
            color = MaterialTheme.colorScheme.background
        ) {
            Column(
                modifier = Modifier.padding(20.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp)
            ) {
            Text(
                text = when (target) {
                    is DeleteTarget.TrashNote -> "移入回收站"
                    is DeleteTarget.PermanentNote -> "彻底删除"
                    is DeleteTarget.EmptyTrash -> "清空回收站"
                },
                style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.SemiBold)
            )
            Text(
                text = when (target) {
                    is DeleteTarget.TrashNote -> "这篇笔记会先进入回收站，你之后还能恢复。"
                    is DeleteTarget.PermanentNote -> "这篇笔记和它的本地图片会被立即删除，无法撤回。"
                    is DeleteTarget.EmptyTrash -> "回收站里的文档和图片会一起清空，便签回收站不会被动到。"
                },
                style = MaterialTheme.typography.bodySmall.copy(
                    color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.66f)
                )
            )
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                PhysicalButton(
                    label = "取消",
                    icon = Icons.Rounded.Close,
                    accent = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.72f),
                    filled = false,
                    modifier = Modifier.weight(1f),
                    onClick = onDismiss
                )
                PhysicalButton(
                    label = "确认",
                    icon = Icons.Rounded.DeleteForever,
                    accent = MaterialTheme.colorScheme.primary,
                    filled = true,
                    modifier = Modifier.weight(1f),
                    onClick = onConfirm
                )
            }
            }
        }
    }
}

private fun noteSortOptions(): List<SortOption> {
    return listOf(
        SortOption(NoteSortMode.UPDATED_DESC, "最近更新"),
        SortOption(NoteSortMode.CREATED_DESC, "最新创建"),
        SortOption(NoteSortMode.CREATED_ASC, "最早创建"),
        SortOption(NoteSortMode.TITLE_ASC, "标题排序")
    )
}

private fun noteMatchesQuery(
    query: String,
    note: NoteEntry,
    folder: NoteFolder?
): Boolean {
    if (note.isEncryptionLocked()) return query.isBlank()
    return historySearchMatches(
        query = query,
        note.displayTitle(),
        note.previewBody(),
        note.searchableText(),
        folder?.name.orEmpty()
    )
}

internal fun NoteEntry.matchesQuickFilter(filter: NoteQuickFilter): Boolean {
    if (isEncryptionLocked()) return filter == NoteQuickFilter.ALL
    NativeOptimizerBridge.matchesNoteQuickFilter(
        filterCode = filter.ordinal,
        pinned = pinned,
        todoRemaining = checklistStats()?.remaining ?: 0,
        imageAttachmentCount = attachmentCount(NoteAttachmentKind.IMAGE),
        hasFolder = folderId != null
    )?.let { return it }
    return when (filter) {
        NoteQuickFilter.ALL -> true
        NoteQuickFilter.PINNED -> pinned
        NoteQuickFilter.TODO -> (checklistStats()?.remaining ?: 0) > 0
        NoteQuickFilter.IMAGE -> attachmentCount(NoteAttachmentKind.IMAGE) > 0
        NoteQuickFilter.UNFILED -> folderId == null
    }
}

private data class NoteQuickFilterOption(
    val filter: NoteQuickFilter,
    val label: String,
    val accent: Color
)

@Composable
private fun noteQuickFilterOptions(): List<NoteQuickFilterOption> {
    return listOf(
        NoteQuickFilterOption(NoteQuickFilter.ALL, "全部", notesAccentColor),
        NoteQuickFilterOption(NoteQuickFilter.PINNED, "置顶", accentFor("amber")),
        NoteQuickFilterOption(NoteQuickFilter.TODO, "任务块", accentFor("green")),
        NoteQuickFilterOption(NoteQuickFilter.IMAGE, "图片", accentFor("teal")),
        NoteQuickFilterOption(NoteQuickFilter.UNFILED, "未入库", accentFor("blue"))
    )
}

@Composable
private fun stickyNoteQuickFilterOptions(): List<NoteQuickFilterOption> {
    return listOf(
        NoteQuickFilterOption(NoteQuickFilter.ALL, "全部", notesAccentColor),
        NoteQuickFilterOption(NoteQuickFilter.PINNED, "置顶", accentFor("amber")),
        NoteQuickFilterOption(NoteQuickFilter.TODO, "待办", accentFor("green")),
        NoteQuickFilterOption(NoteQuickFilter.IMAGE, "图文", accentFor("teal")),
        NoteQuickFilterOption(NoteQuickFilter.UNFILED, "未归档", accentFor("blue"))
    )
}

private fun AppData.stickyNoteFolderCounts(): Map<String, Int> {
    return activeStickyNotes()
        .mapNotNull(NoteEntry::folderId)
        .groupingBy { it }
        .eachCount()
}

internal fun buildNoteCollectionSections(notes: List<NoteEntry>, now: Long): List<NoteCollectionSection> {
    if (notes.isEmpty()) return emptyList()
    val pinnedNotes = notes.filter(NoteEntry::pinned)
    val regularNotes = notes.filterNot(NoteEntry::pinned)
    val zoneId = ZoneId.systemDefault()
    val today = Instant.ofEpochMilli(now).atZone(zoneId).toLocalDate()
    val updatedEpochDays = LongArray(notes.size) { index ->
        Instant.ofEpochMilli(notes[index].updatedAtEpochMillis).atZone(zoneId).toLocalDate().toEpochDay()
    }
    val pinnedFlags = BooleanArray(notes.size) { index -> notes[index].pinned }

    NativeOptimizerBridge.buildNoteCollectionSections(
        updatedEpochDays = updatedEpochDays,
        pinnedFlags = pinnedFlags
    )?.let { nativeSections ->
        return nativeSections.mapNotNull { nativeSection ->
            val sectionNotes = nativeSection.noteIndices.asIterable().mapNotNull { noteIndex ->
                notes.getOrNull(noteIndex)
            }
            if (sectionNotes.isEmpty()) {
                null
            } else {
                val label = if (nativeSection.kindCode == 0) {
                    "\u7f6e\u9876"
                } else {
                    noteSectionLabel(
                        date = LocalDate.ofEpochDay(nativeSection.epochDay),
                        today = today
                    )
                }
                NoteCollectionSection(
                    key = if (nativeSection.kindCode == 0) "pinned" else "day-${nativeSection.epochDay}",
                    label = label,
                    notes = sectionNotes
                )
            }
        }
    }

    return buildList {
        if (pinnedNotes.isNotEmpty()) {
            add(NoteCollectionSection(key = "pinned", label = "置顶", notes = pinnedNotes))
        }
        regularNotes
            .groupBy { note -> Instant.ofEpochMilli(note.updatedAtEpochMillis).atZone(zoneId).toLocalDate() }
            .toList()
            .sortedByDescending { it.first }
            .forEach { (date, grouped) ->
                add(
                    NoteCollectionSection(
                        key = "day-${date.toEpochDay()}",
                        label = noteSectionLabel(date = date, today = today),
                        notes = grouped
                    )
                )
            }
    }
}

private fun noteSectionLabel(date: LocalDate, today: LocalDate): String {
    return when (date) {
        today -> "今天"
        today.minusDays(1) -> "昨天"
        else -> "${date.monthValue}月${date.dayOfMonth}日"
    }
}

private fun buildKnowledgeSourceCandidates(
    appData: AppData,
    question: String,
    selectedFolderId: String?,
    searchScope: KnowledgeSearchScope,
    priorityNoteId: String?
): List<KnowledgeSourceCandidate> {
    val documents = appData.activeNotebookDocuments()
        .filter { note ->
            searchScope == KnowledgeSearchScope.ALL ||
                selectedFolderId == null ||
                note.folderId == selectedFolderId ||
                note.id == priorityNoteId
        }
    if (documents.isEmpty()) {
        return emptyList()
    }
    val foldersById = appData.noteFolders.associateBy(NoteFolder::id)
    val titles = documents.map { it.displayTitle() }.toTypedArray()
    val bodies = documents.map { it.searchableText().take(12_000) }.toTypedArray()
    val folderNames = documents
        .map { note -> foldersById[note.folderId]?.name.orEmpty() }
        .toTypedArray()
    val rankedNotes = NativeOptimizerBridge.rankKnowledgeSources(
        query = question,
        titles = titles,
        bodies = bodies,
        folders = folderNames
    ).asIterable().mapNotNull { index -> documents.getOrNull(index) }
    val priorityNote = priorityNoteId?.let { id -> documents.firstOrNull { it.id == id } }
    val orderedNotes = mutableListOf<NoteEntry>()
    priorityNote?.let(orderedNotes::add)
    rankedNotes.forEach { note ->
        if (orderedNotes.none { existing -> existing.id == note.id }) {
            orderedNotes.add(note)
        }
    }
    val finalNotes = orderedNotes.ifEmpty { documents }

    return finalNotes
        .take(5)
        .mapNotNull { note ->
            val excerpt = buildKnowledgeExcerpt(note, question)
            if (excerpt.isBlank()) {
                null
            } else {
                KnowledgeSourceCandidate(
                    note = note,
                    folderName = foldersById[note.folderId]?.name.orEmpty(),
                    excerpt = excerpt
                )
            }
        }
}

private fun buildKnowledgeExcerpt(note: NoteEntry, question: String): String {
    val source = note.plainContent()
        .ifBlank { note.searchableText() }
        .replace("\r\n", "\n")
        .replace(Regex("\n{3,}"), "\n\n")
        .trim()
    if (source.isBlank()) {
        return note.previewBody().trim()
    }
    val keywords = knowledgeQueryKeywords(question)
    val hitIndex = keywords
        .asSequence()
        .map { source.indexOf(it, ignoreCase = true) }
        .firstOrNull { it >= 0 }
        ?: 0
    val start = (hitIndex - 160).coerceAtLeast(0)
    val end = (hitIndex + 520).coerceAtMost(source.length)
    val prefix = if (start > 0) "..." else ""
    val suffix = if (end < source.length) "..." else ""
    return "$prefix${source.substring(start, end).trim()}$suffix".take(760)
}

private fun knowledgeQueryKeywords(question: String): List<String> {
    val compact = question.trim()
    val words = compact
        .split(Regex("\\s+|，|。|、|？|\\?|！|!|：|:|；|;|（|）|\\(|\\)"))
        .map(String::trim)
        .filter { it.length >= 2 }
    val cjkPairs = compact
        .filter { it in '\u4e00'..'\u9fff' && it !in setOf('的', '了', '是', '在', '和', '吗', '这', '那') }
        .windowed(2)
    return (words + cjkPairs).distinct()
}

private fun buildKnowledgeAnswerNote(
    question: String,
    answer: String,
    sources: List<KnowledgeSourceCandidate>,
    now: Long = System.currentTimeMillis()
): NoteEntry {
    val safeQuestion = question.trim().ifBlank { "知识库问答" }
    val sourceText = sources.take(5).mapIndexed { index, source ->
        val folder = source.folderName.takeIf(String::isNotBlank)?.let { " / $it" }.orEmpty()
        "[${index + 1}] ${source.note.displayTitle()}$folder\n${source.excerpt}"
    }.joinToString("\n\n")
    val body = buildString {
        append("## 问题\n")
        append(safeQuestion)
        append("\n\n## 回答\n")
        append(answer.trim())
        if (sourceText.isNotBlank()) {
            append("\n\n## 来源\n")
            append(sourceText)
        }
    }
    val document = NoteDocument(
        markdownEnabled = true,
        blocks = listOf(NoteBlock(type = NoteBlockType.TEXT, text = body))
    )
    return NoteEntry(
        title = "AI问答：$safeQuestion",
        content = body,
        kind = NoteEntryKind.DOCUMENT,
        document = document,
        accentSeed = "blue",
        folderId = sources.firstOrNull()?.note?.folderId,
        createdAtEpochMillis = now,
        updatedAtEpochMillis = now
    )
}

internal fun buildPresetNote(
    preset: NoteDraftPreset,
    folderId: String? = null,
    now: Long = System.currentTimeMillis()
): NoteEntry {
    val (title, body, accentSeed, markdownEnabled) = when (preset) {
        NoteDraftPreset.BLANK -> NotePresetContent("", "", "amber", false)
        NoteDraftPreset.CHECKLIST -> NotePresetContent(
            title = "项目页面",
            body = "## 目标\n\n## 资料\n- \n\n## 进展\n- \n\n## 任务块\n- [ ] ",
            accentSeed = "green",
            markdownEnabled = true
        )
        NoteDraftPreset.MEETING -> NotePresetContent(
            title = "会议页面",
            body = "## 议题\n\n## 决议\n- \n\n## 关键信息\n- \n\n## 后续动作\n- [ ] ",
            accentSeed = "blue",
            markdownEnabled = true
        )
        NoteDraftPreset.REVIEW -> NotePresetContent(
            title = "复盘页面",
            body = "## 事实\n- \n\n## 判断\n- \n\n## 改进\n- \n\n## 下一步\n- [ ] ",
            accentSeed = "red",
            markdownEnabled = true
        )
    }
    val document = if (body.isBlank()) {
        NoteDocument()
    } else {
        NoteDocument(
            markdownEnabled = markdownEnabled,
            blocks = listOf(
                NoteBlock(
                    type = com.ofairyo.gridtimer.data.NoteBlockType.TEXT,
                    text = body
                )
            )
        )
    }
    return NoteEntry(
        title = title,
        content = body,
        kind = NoteEntryKind.DOCUMENT,
        document = document,
        accentSeed = accentSeed,
        folderId = folderId,
        createdAtEpochMillis = now,
        updatedAtEpochMillis = now
    )
}

internal fun buildStickyPresetNote(
    preset: NoteDraftPreset,
    folderId: String? = null,
    now: Long = System.currentTimeMillis()
): NoteEntry {
    val (title, body, accentSeed, markdownEnabled) = when (preset) {
        NoteDraftPreset.BLANK -> NotePresetContent("", "", "amber", false)
        NoteDraftPreset.CHECKLIST -> NotePresetContent(
            title = "待办清单",
            body = "- [ ] 第一件事\n- [ ] 第二件事\n- [ ] 第三件事",
            accentSeed = "green",
            markdownEnabled = true
        )
        NoteDraftPreset.MEETING -> NotePresetContent(
            title = "会议纪要",
            body = "## 结论\n\n## 关键信息\n- \n\n## 待办\n- [ ] ",
            accentSeed = "blue",
            markdownEnabled = true
        )
        NoteDraftPreset.REVIEW -> NotePresetContent(
            title = "今日复盘",
            body = "## 做对了什么\n- \n\n## 要修什么\n- \n\n## 下一步\n- [ ] ",
            accentSeed = "red",
            markdownEnabled = true
        )
    }
    val document = if (body.isBlank()) {
        NoteDocument()
    } else {
        NoteDocument(
            markdownEnabled = markdownEnabled,
            blocks = listOf(
                NoteBlock(
                    type = com.ofairyo.gridtimer.data.NoteBlockType.TEXT,
                    text = body
                )
            )
        )
    }
    return NoteEntry(
        title = title,
        content = body,
        kind = NoteEntryKind.STICKY,
        document = document,
        accentSeed = accentSeed,
        folderId = folderId,
        createdAtEpochMillis = now,
        updatedAtEpochMillis = now
    )
}

private data class NotePresetContent(
    val title: String,
    val body: String,
    val accentSeed: String,
    val markdownEnabled: Boolean
)

internal data class TextMutation(
    val text: String,
    val selectionStart: Int,
    val selectionEnd: Int
)
"####,
    },
    KotlinSource {
        path: "com/ofairyo/gridtimer/ui/SmartisanNoteUi.kt",
        contents: r####"package com.ofairyo.gridtimer.ui

import android.Manifest
import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import android.os.Build
import android.os.SystemClock
import android.view.WindowManager
import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.automirrored.rounded.Redo
import androidx.compose.material.icons.automirrored.rounded.Undo
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.CheckBox
import androidx.compose.material.icons.rounded.Collections
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.DeleteForever
import androidx.compose.material.icons.rounded.History
import androidx.compose.material.icons.rounded.Image
import androidx.compose.material.icons.rounded.Link
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material.icons.rounded.LockOpen
import androidx.compose.material.icons.rounded.MoreHoriz
import androidx.compose.material.icons.rounded.PushPin
import androidx.compose.material.icons.rounded.RestoreFromTrash
import androidx.compose.material.icons.rounded.Save
import androidx.compose.material.icons.rounded.Share
import androidx.compose.material.icons.rounded.TextFields
import androidx.compose.material.icons.rounded.Title
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLifecycleOwner
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.core.content.ContextCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import com.ofairyo.gridtimer.core.NativeOptimizerBridge
import com.ofairyo.gridtimer.core.NoteTextAction
import com.ofairyo.gridtimer.data.AppData
import com.ofairyo.gridtimer.data.DEFAULT_AI_BASE_URL
import com.ofairyo.gridtimer.data.DEFAULT_AI_MODEL
import com.ofairyo.gridtimer.data.NoteAttachment
import com.ofairyo.gridtimer.data.NoteBlock
import com.ofairyo.gridtimer.data.NoteBlockType
import com.ofairyo.gridtimer.data.NoteDocument
import com.ofairyo.gridtimer.data.NoteDraftJournalCheckpoint
import com.ofairyo.gridtimer.data.NoteEntry
import com.ofairyo.gridtimer.data.NoteFolder
import com.ofairyo.gridtimer.data.NoteMediaTranscriptionLanguages
import com.ofairyo.gridtimer.data.NoteMediaTranscriptionResult
import com.ofairyo.gridtimer.data.NoteRevisionSnapshot
import com.ofairyo.gridtimer.data.NoteVersionSnapshot
import com.ofairyo.gridtimer.data.checklistStats
import com.ofairyo.gridtimer.data.displayTitle
import com.ofairyo.gridtimer.data.documentImageAttachments
import com.ofairyo.gridtimer.data.findNoteFolder
import com.ofairyo.gridtimer.data.isBlankDraft
import com.ofairyo.gridtimer.data.isEncrypted
import com.ofairyo.gridtimer.data.isEncryptionLocked
import com.ofairyo.gridtimer.data.plainContent
import com.ofairyo.gridtimer.data.plainText
import com.ofairyo.gridtimer.data.previewBody
import com.ofairyo.gridtimer.data.productVersions
import com.ofairyo.gridtimer.data.repairVersionStack
import com.ofairyo.gridtimer.data.removeRichTextAttachmentReference
import com.ofairyo.gridtimer.data.resolvedDocument
import com.ofairyo.gridtimer.data.richTextAttachmentIds
import com.ofairyo.gridtimer.data.searchableText
import com.ofairyo.gridtimer.data.suggestedNoteTitle
import com.ofairyo.gridtimer.data.toNoteBlockText
import com.ofairyo.gridtimer.data.toStorageContent
import com.ofairyo.gridtimer.data.toNoteEntry
import com.ofairyo.gridtimer.data.withoutLeadingMeaningfulTextLine
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.util.UUID

private data class NoteDaySection(
    val key: String,
    val label: String,
    val notes: List<NoteEntry>
)

private data class SmartisanNoteDraft(
    val title: String,
    val plainBody: String,
    val richBodyHtml: String,
    val richTextEnabled: Boolean
)

private const val SMARTISAN_NOTE_EDIT_HISTORY_LIMIT = 60

internal data class SmartisanNoteEditSnapshot(
    val title: String,
    val plainBody: String,
    val richBodyHtml: String,
    val richPlainBody: String,
    val richTextEnabled: Boolean,
    val accentSeed: String,
    val folderId: String?,
    val pinned: Boolean
)

internal class SmartisanNoteEditHistorySession {
    val undoStack = mutableStateListOf<SmartisanNoteEditSnapshot>()
    val redoStack = mutableStateListOf<SmartisanNoteEditSnapshot>()
    var currentSnapshot: SmartisanNoteEditSnapshot? = null
}

internal class SmartisanNoteEditHistoryViewModel : androidx.lifecycle.ViewModel() {
    private val sessions = mutableMapOf<String, SmartisanNoteEditHistorySession>()

    internal fun session(editorSessionId: String): SmartisanNoteEditHistorySession =
        sessions.getOrPut(editorSessionId) { SmartisanNoteEditHistorySession() }

    internal fun discard(editorSessionId: String) {
        sessions.remove(editorSessionId)
    }
}

internal enum class SmartisanNoteExitAction {
    SaveAndFlush,
    DeleteBlankDraft,
    Noop
}

@OptIn(ExperimentalFoundationApi::class, ExperimentalLayoutApi::class)
@Composable
internal fun SmartisanNoteCollectionContent(
    appData: AppData,
    query: String,
    trashMode: Boolean,
    activeNotes: List<NoteEntry>,
    trashedNotes: List<NoteEntry>,
    now: Long,
    onQueryChange: (String) -> Unit,
    onCreateNote: () -> Unit,
    onToggleTrash: () -> Unit,
    onOpenNote: (NoteEntry) -> Unit,
    onTogglePinned: (NoteEntry) -> Unit,
    onRestoreNote: (NoteEntry) -> Unit,
    onDeleteTrashedNote: (NoteEntry) -> Unit,
    onEmptyTrash: () -> Unit
) {
    val sections = remember(activeNotes, now) { buildNoteSections(activeNotes, now) }

    LazyColumn(
        modifier = Modifier
            .fillMaxWidth()
            .windowInsetsPadding(WindowInsets.statusBars.only(WindowInsetsSides.Top))
            .padding(horizontal = 16.dp),
        contentPadding = PaddingValues(bottom = 28.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp)
    ) {
        item {
            Box(
                modifier = Modifier
                    .padding(top = 10.dp)
                    .size(width = 44.dp, height = 5.dp)
                    .clip(RoundedCornerShape(999.dp))
                    .background(MaterialTheme.colorScheme.outline.copy(alpha = 0.22f))
            )
        }
        item {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.Top
            ) {
                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    Text(
                        text = if (trashMode) "回收站" else "便签",
                        style = MaterialTheme.typography.headlineSmall.copy(fontWeight = FontWeight.Bold)
                    )
                    Text(
                        text = if (trashMode) "可恢复或清空。" else "记录在这里。",
                        style = MaterialTheme.typography.bodyMedium.copy(
                            color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.66f)
                        )
                    )
                }
                Spacer(modifier = Modifier.width(12.dp))
                CapsuleAction(
                    text = if (trashMode) "返回便签" else "回收站",
                    icon = if (trashMode) Icons.AutoMirrored.Rounded.ArrowBack else Icons.Rounded.RestoreFromTrash,
                    onClick = onToggleTrash,
                    accent = if (trashMode) accentFor("blue") else MaterialTheme.colorScheme.primary
                )
            }
        }
        if (!trashMode) {
            item {
                PhysicalButton(
                    label = "新建便签",
                    icon = Icons.Rounded.Add,
                    accent = notesAccentColor,
                    filled = true,
                    modifier = Modifier.fillMaxWidth(),
                    onClick = onCreateNote
                )
            }
        }
        item {
            SmartisanTextField(
                value = query,
                onValueChange = onQueryChange,
                label = if (trashMode) "搜索回收站" else "搜索便签",
                hint = "标题、正文都能搜",
                maxLength = 64,
                singleLine = true,
                modifier = Modifier.fillMaxWidth()
            )
        }
        item {
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                if (!trashMode) {
                    MiniChromeBadge(label = "便签 ${activeNotes.size}", accent = notesAccentColor)
                    if (appData.noteFolders.isNotEmpty()) {
                        MiniChromeBadge(label = "文件夹 ${appData.noteFolders.size}", accent = accentFor("blue"))
                    }
                } else {
                    MiniChromeBadge(label = "待处理 ${trashedNotes.size}", accent = MaterialTheme.colorScheme.primary)
                }
            }
        }
        if (!trashMode && activeNotes.isEmpty()) {
            item {
                NoteListEmptyCard(
                    title = if (query.isBlank()) "还没有便签" else "没有找到匹配内容",
                    description = if (query.isBlank()) "先写下一件最怕忘记的事。" else "换个词再试，或者直接新建一张。"
                )
            }
        }
        if (trashMode && trashedNotes.isEmpty()) {
            item {
                NoteListEmptyCard(
                    title = if (query.isBlank()) "回收站空空如也" else "回收站里没有匹配内容",
                    description = if (query.isBlank()) "误删的便签会先放在这里。" else "试试别的关键词，或者清空搜索。"
                )
            }
        }
        if (!trashMode) {
            sections.forEach { section ->
                item(key = "section-${section.key}") {
                    Text(
                        text = section.label,
                        style = MaterialTheme.typography.labelLarge.copy(
                            fontWeight = FontWeight.SemiBold,
                            color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.56f)
                        )
                    )
                }
                items(section.notes, key = NoteEntry::id) { note ->
                    SmartisanNoteCard(
                        note = note,
                        folder = appData.findNoteFolder(note.folderId),
                        now = now,
                        onOpen = { onOpenNote(note) },
                        onTogglePinned = { onTogglePinned(note) }
                    )
                }
            }
        } else {
            item {
                PhysicalButton(
                    label = "清空回收站",
                    icon = Icons.Rounded.DeleteForever,
                    accent = MaterialTheme.colorScheme.primary,
                    filled = false,
                    enabled = trashedNotes.isNotEmpty(),
                    onClick = onEmptyTrash
                )
            }
            items(trashedNotes, key = NoteEntry::id) { note ->
                SmartisanTrashCard(
                    note = note,
                    folder = appData.findNoteFolder(note.folderId),
                    now = now,
                    onRestore = { onRestoreNote(note) },
                    onDeletePermanently = { onDeleteTrashedNote(note) }
                )
            }
        }
        item {
            Spacer(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(16.dp)
                    .navigationBarsPadding()
            )
        }
    }
}

@OptIn(ExperimentalFoundationApi::class, ExperimentalLayoutApi::class)
@Composable
internal fun SmartisanNoteEditorContent(
    note: NoteEntry,
    folders: List<NoteFolder>,
    highlightQuery: String?,
    viewModel: TimerViewModel,
    onBack: () -> Unit,
    onRequestDelete: () -> Unit,
    onRequestPreviewAttachment: (versionId: String?, attachmentId: String) -> Unit,
    bottomContentPadding: Dp = 176.dp,
    showSheetHandle: Boolean = true
) {
    val context = androidx.compose.ui.platform.LocalContext.current
    val workspaceKey = LocalNoteMediaWorkspaceKey.current
    val density = LocalDensity.current
    val scope = rememberCoroutineScope()
    val lifecycleOwner = LocalLifecycleOwner.current
    val syncSession by viewModel.syncSession.collectAsState()
    val latestNote by rememberUpdatedState(note)
    val initialVersionedNote = remember(note.id) { note.repairVersionStack() }
    var editorBaseNote by remember(note.id) { mutableStateOf(initialVersionedNote) }
    val initialSelectedVersionId = remember(note.id) {
        initialVersionedNote.versionIdForSearchQuery(highlightQuery.orEmpty())
    }
    var selectedVersionId by remember(note.id, initialSelectedVersionId) {
        mutableStateOf(initialSelectedVersionId)
    }
    var versionCreationBusy by remember(note.id) { mutableStateOf(false) }
    EncryptedNoteSecureWindowEffect(note.encryption != null)
    val editorWorkspaceKey = remember(note.id) { viewModel.currentWorkspaceKey() }
    val editorSessionId = rememberSaveable(note.id) { UUID.randomUUID().toString() }
    val editHistoryViewModel: SmartisanNoteEditHistoryViewModel =
        androidx.lifecycle.viewmodel.compose.viewModel()
    val editHistory = remember(editorSessionId) {
        editHistoryViewModel.session(editorSessionId)
    }
    var nextJournalSequence by rememberSaveable(note.id) { mutableStateOf(0L) }
    var latestJournalCheckpoint by remember(note.id) {
        mutableStateOf<NoteDraftJournalCheckpoint?>(null)
    }
    var journalWriteFailed by remember(note.id) { mutableStateOf(false) }
    val initialDraft = remember(note.id) { initialVersionedNote.toSmartisanDraft() }
    val blankDraftDeletionEligibleAtEntry = remember(note.id) { note.isBlankDraft() }
    val titleTextState = if (note.encryption != null) {
        remember(note.id) { mutableStateOf(initialDraft.title) }
    } else {
        rememberSaveable(note.id) { mutableStateOf(initialDraft.title) }
    }
    var titleText by titleTextState
    val bodyFieldState = if (note.encryption != null) {
        remember(note.id) {
            mutableStateOf(TextFieldValue(initialDraft.plainBody, TextRange(initialDraft.plainBody.length)))
        }
    } else {
        rememberSaveable(note.id, stateSaver = TextFieldValue.Saver) {
            mutableStateOf(TextFieldValue(initialDraft.plainBody, TextRange(initialDraft.plainBody.length)))
        }
    }
    var bodyFieldValue by bodyFieldState
    val richBodyHtmlState = if (note.encryption != null) {
        remember(note.id) { mutableStateOf(initialDraft.richBodyHtml) }
    } else {
        rememberSaveable(note.id) { mutableStateOf(initialDraft.richBodyHtml) }
    }
    var richBodyHtml by richBodyHtmlState
    val richPlainBodyState = if (note.encryption != null) {
        remember(note.id) { mutableStateOf(initialDraft.plainBody) }
    } else {
        rememberSaveable(note.id) { mutableStateOf(initialDraft.plainBody) }
    }
    var richPlainBody by richPlainBodyState
    var richTextEnabled by rememberSaveable(note.id) { mutableStateOf(initialDraft.richTextEnabled) }
    var markdownPreview by rememberSaveable(note.id) {
        mutableStateOf(note.resolvedDocument().markdownEnabled && !initialDraft.richTextEnabled && initialDraft.plainBody.isNotBlank())
    }
    val markdownFocusManager = androidx.compose.ui.platform.LocalFocusManager.current
    var accentSeed by rememberSaveable(note.id) { mutableStateOf(note.accentSeed) }
    var folderId by rememberSaveable(note.id) { mutableStateOf(note.folderId) }
    var pinned by rememberSaveable(note.id) { mutableStateOf(note.pinned) }
    var shareDialogVisible by remember { mutableStateOf(false) }
    var revisionDialogVisible by remember { mutableStateOf(false) }
    var moreActionsVisible by remember { mutableStateOf(false) }
    var paperSettingsVisible by remember { mutableStateOf(false) }
    var encryptDialogVisible by remember { mutableStateOf(false) }
    var encryptionSettingsVisible by remember { mutableStateOf(false) }
    var changePasswordDialogVisible by remember { mutableStateOf(false) }
    var disableEncryptionDialogVisible by remember { mutableStateOf(false) }
    var encryptionBusy by remember { mutableStateOf(false) }
    var encryptionError by remember { mutableStateOf("") }
    var busyLabel by remember { mutableStateOf<String?>(null) }
    var isSavingDraft by remember(note.id) { mutableStateOf(false) }
    var richCommitRequestId by remember(note.id) { mutableStateOf<Long?>(null) }
    var nextRichCommitRequestId by remember(note.id) { mutableLongStateOf(0L) }
    var pendingRichCommitAction by remember(note.id) {
        mutableStateOf<((RichTextEditorSnapshot) -> Unit)?>(null)
    }
    val undoStack = editHistory.undoStack
    val redoStack = editHistory.redoStack
    val pendingRichTextCommands = remember(note.id) { mutableStateListOf<RichTextEditorCommand>() }
    val hiddenAttachmentIds = remember(note.id) { mutableStateListOf<String>() }
    val editorListState = rememberLazyListState()
    val bodyFocusRequester = remember { FocusRequester() }
    val editorTitleBringIntoViewRequester = remember { BringIntoViewRequester() }
    val editorBodyBringIntoViewRequester = remember { BringIntoViewRequester() }
    var lastBodyBringIntoViewAt by remember { mutableLongStateOf(0L) }
    var markdownBodyLayoutResult by remember(note.id) { mutableStateOf<TextLayoutResult?>(null) }
    var titleFieldFocused by remember(note.id) { mutableStateOf(false) }
    var bodyFieldFocused by remember(note.id) { mutableStateOf(false) }
    val pendingRichTextCommand = pendingRichTextCommands.firstOrNull()
    val imeBottomPx = WindowInsets.ime.getBottom(density)
    val configuration = LocalConfiguration.current
    val compactFormattingToolbar = density.fontScale >= 1.5f ||
        (imeBottomPx > 0 && configuration.screenHeightDp < 520)
    val formattingToolbarReserve = if (compactFormattingToolbar) 72.dp else 80.dp
    val caretClearancePx = with(density) { formattingToolbarReserve.toPx() }

    val paperAccent = accentFor(accentSeed)
    val currentFolder = remember(folders, folderId) { folders.firstOrNull { it.id == folderId } }
    val visibleAttachments = latestNote.attachments.filterNot { attachment ->
        attachment.id in hiddenAttachmentIds
    }
    val previewNote = remember(
        editorBaseNote,
        titleText,
        bodyFieldValue.text,
        richBodyHtml,
        richPlainBody,
        richTextEnabled,
        accentSeed,
        folderId,
        pinned,
        visibleAttachments
    ) {
        editorBaseNote.toSmartisanDraftNote(
            title = titleText,
            plainBody = if (richTextEnabled) richPlainBody else bodyFieldValue.text,
            richBodyHtml = richBodyHtml,
            richTextEnabled = richTextEnabled,
            accentSeed = accentSeed,
            folderId = folderId,
            pinned = pinned,
            attachments = visibleAttachments
        )
    }
    val productVersions = remember(previewNote.versions, previewNote.latestVersionId) {
        previewNote.productVersions()
    }
    val selectedVersionIndex = productVersions.indexOfFirst { version -> version.id == selectedVersionId }
        .takeIf { it >= 0 }
        ?: productVersions.lastIndex.coerceAtLeast(0)
    val selectedVersion = productVersions.getOrNull(selectedVersionIndex)
    val showingLatestVersion = selectedVersion?.id == previewNote.latestVersionId
    val versionSwipeEnabled = productVersions.size > 1 &&
        !versionCreationBusy &&
        busyLabel == null &&
        imeBottomPx == 0 &&
        !titleFieldFocused &&
        !bodyFieldFocused
    val lastDurableExitDraft = remember(note.id) { mutableStateOf<NoteEntry?>(null) }
    val blankDraftDeleted = remember(note.id) { mutableStateOf(false) }
    val imageAttachments = remember(previewNote.attachments, previewNote.document, previewNote.updatedAtEpochMillis) {
        previewNote.documentImageAttachments()
    }
    val draftSourceText = remember(bodyFieldValue.text, richPlainBody, richTextEnabled) {
        if (richTextEnabled) richPlainBody else bodyFieldValue.text
    }

    fun journalLatestDraft(
        titleOverride: String = titleText,
        plainBodyOverride: String = if (richTextEnabled) richPlainBody else bodyFieldValue.text,
        richBodyHtmlOverride: String = richBodyHtml,
        richTextEnabledOverride: Boolean = richTextEnabled
    ): NoteDraftJournalCheckpoint? {
        nextJournalSequence += 1L
        val checkpoint = viewModel.journalNoteDraft(
            workspaceKey = editorWorkspaceKey,
            baseNote = editorBaseNote,
            note = editorBaseNote.toSmartisanDraftNote(
                title = titleOverride,
                plainBody = plainBodyOverride,
                richBodyHtml = richBodyHtmlOverride,
                richTextEnabled = richTextEnabledOverride,
                accentSeed = accentSeed,
                folderId = folderId,
                pinned = pinned,
                attachments = visibleAttachments
            ),
            editorSessionId = editorSessionId,
            sequence = nextJournalSequence
        )
        if (checkpoint == null) {
            latestJournalCheckpoint = null
            if (!journalWriteFailed) {
                Toast.makeText(
                    context,
                    "本地草稿暂未落盘，退出时会再次保存。",
                    Toast.LENGTH_LONG
                ).show()
            }
            journalWriteFailed = true
            return null
        }
        latestJournalCheckpoint = checkpoint
        journalWriteFailed = false
        return checkpoint
    }

    fun currentEditSnapshot(): SmartisanNoteEditSnapshot {
        return SmartisanNoteEditSnapshot(
            title = titleText,
            plainBody = if (richTextEnabled) richPlainBody else bodyFieldValue.text,
            richBodyHtml = richBodyHtml,
            richPlainBody = richPlainBody,
            richTextEnabled = richTextEnabled,
            accentSeed = accentSeed,
            folderId = folderId,
            pinned = pinned
        )
    }

    fun pushUndoSnapshot() {
        val snapshot = currentEditSnapshot()
        if (undoStack.lastOrNull() == snapshot) return
        undoStack += snapshot
        while (undoStack.size > SMARTISAN_NOTE_EDIT_HISTORY_LIMIT) {
            undoStack.removeAt(0)
        }
        redoStack.clear()
    }

    fun restoreEditSnapshot(snapshot: SmartisanNoteEditSnapshot) {
        titleText = snapshot.title
        bodyFieldValue = TextFieldValue(snapshot.plainBody, TextRange(snapshot.plainBody.length))
        richBodyHtml = snapshot.richBodyHtml
        richPlainBody = snapshot.richPlainBody
        richTextEnabled = snapshot.richTextEnabled
        accentSeed = snapshot.accentSeed
        folderId = snapshot.folderId
        pinned = snapshot.pinned
        pendingRichTextCommands.clear()
    }

    fun undoEdit() {
        if (undoStack.isEmpty()) return
        val current = currentEditSnapshot()
        val previous = undoStack.removeAt(undoStack.lastIndex)
        redoStack += current
        while (redoStack.size > SMARTISAN_NOTE_EDIT_HISTORY_LIMIT) {
            redoStack.removeAt(0)
        }
        restoreEditSnapshot(previous)
        journalLatestDraft()
    }

    fun redoEdit() {
        if (redoStack.isEmpty()) return
        val current = currentEditSnapshot()
        val next = redoStack.removeAt(redoStack.lastIndex)
        undoStack += current
        while (undoStack.size > SMARTISAN_NOTE_EDIT_HISTORY_LIMIT) {
            undoStack.removeAt(0)
        }
        restoreEditSnapshot(next)
        journalLatestDraft()
    }

    fun applyDraftFromNote(source: NoteEntry) {
        val refreshed = source.toSmartisanDraft()
        titleText = refreshed.title
        bodyFieldValue = TextFieldValue(refreshed.plainBody, TextRange(refreshed.plainBody.length))
        richBodyHtml = refreshed.richBodyHtml
        richPlainBody = refreshed.plainBody
        richTextEnabled = refreshed.richTextEnabled
        pendingRichTextCommands.clear()
        hiddenAttachmentIds.clear()
        accentSeed = source.accentSeed
        folderId = source.folderId
        pinned = source.pinned
        undoStack.clear()
        redoStack.clear()
    }

    val latestEditSnapshot by rememberUpdatedState(currentEditSnapshot())

    LaunchedEffect(note.id, editorSessionId) {
        val retainedSnapshot = editHistory.currentSnapshot
        if (retainedSnapshot == null) {
            applyDraftFromNote(initialVersionedNote)
        } else {
            restoreEditSnapshot(retainedSnapshot)
        }
    }

    LaunchedEffect(note.updatedAtEpochMillis, note.latestVersionId, note.versions, note.encryption) {
        editorBaseNote = if (note.encryption == null || note.encryptionUnlocked) {
            note.repairVersionStack()
        } else if (editorBaseNote.encryptionUnlocked) {
            editorBaseNote.copy(encryption = note.encryption)
        } else {
            note.repairVersionStack()
        }
    }

    LaunchedEffect(productVersions.map(NoteVersionSnapshot::id), previewNote.latestVersionId) {
        if (productVersions.none { version -> version.id == selectedVersionId }) {
            selectedVersionId = previewNote.latestVersionId
        }
    }

    LaunchedEffect(note.id, highlightQuery, richTextEnabled) {
        if (richTextEnabled) {
            return@LaunchedEffect
        }
        val query = highlightQuery?.trim().orEmpty()
        if (query.isBlank()) {
            return@LaunchedEffect
        }
        val start = bodyFieldValue.text.indexOf(query, ignoreCase = true)
        if (start >= 0) {
            bodyFieldValue = bodyFieldValue.copy(
                selection = TextRange(start, (start + query.length).coerceAtMost(bodyFieldValue.text.length))
            )
        }
    }

    val autoSaveDelayMillis = if (richTextEnabled) 800L else 450L

    LaunchedEffect(
        note.id,
        titleText,
        bodyFieldValue.text,
        richBodyHtml,
        richPlainBody,
        richTextEnabled,
        accentSeed,
        folderId,
        pinned,
        visibleAttachments,
        showingLatestVersion
    ) {
        delay(autoSaveDelayMillis)
        if (!showingLatestVersion) {
            return@LaunchedEffect
        }
        if (isSmartisanDraftDirty(latestNote, previewNote)) {
            viewModel.upsertNote(
                previewNote,
                expectedWorkspaceKey = editorWorkspaceKey
            )
        }
    }

    fun persistLatestDraft(
        reason: String,
        deleteBlankDraft: Boolean,
        richSnapshot: RichTextEditorSnapshot? = null,
        onComplete: (Boolean) -> Unit
    ) {
        val committedRichSnapshot = richSnapshot.takeIf { richTextEnabled }
        val candidate = editorBaseNote.toSmartisanDraftNote(
            title = titleText,
            plainBody = if (richTextEnabled) {
                committedRichSnapshot?.plain_text ?: richPlainBody
            } else {
                bodyFieldValue.text
            },
            richBodyHtml = committedRichSnapshot?.html ?: richBodyHtml,
            richTextEnabled = richTextEnabled,
            accentSeed = accentSeed,
            folderId = folderId,
            pinned = pinned,
            attachments = latestNote.attachments.filterNot { attachment ->
                attachment.id in hiddenAttachmentIds
            }
        )
        val committed = lastDurableExitDraft.value
        val needsBlankDeletion = deleteBlankDraft &&
            blankDraftDeletionEligibleAtEntry &&
            candidate.isBlankDraft() &&
            !blankDraftDeleted.value
        if (committed != null && !isSmartisanDraftDirty(committed, candidate) && !needsBlankDeletion) {
            onComplete(true)
            return
        }
        val checkpointForAttempt = journalLatestDraft(
            titleOverride = candidate.title,
            plainBodyOverride = if (richTextEnabled) {
                committedRichSnapshot?.plain_text ?: richPlainBody
            } else {
                bodyFieldValue.text
            },
            richBodyHtmlOverride = committedRichSnapshot?.html ?: richBodyHtml,
            richTextEnabledOverride = richTextEnabled
        )

        val completePersistence: (Boolean) -> Unit = { persisted ->
            if (persisted) {
                lastDurableExitDraft.value = candidate
                blankDraftDeleted.value = candidate.isBlankDraft() && needsBlankDeletion
                editorBaseNote = candidate
            }
            onComplete(persisted)
        }
        val completeNotePersistence: (com.ofairyo.gridtimer.data.NoteSaveResult) -> Unit = { result ->
            if (result.journaledForRecovery) {
                Toast.makeText(
                    context,
                    "\u4e3b\u6570\u636e\u6682\u65f6\u53d7\u4fdd\u62a4\uff0c\u4fbf\u7b7e\u5df2\u4fdd\u5b58\u5230\u672c\u5730\u6062\u590d\u533a\u3002",
                    Toast.LENGTH_LONG
                ).show()
            }
            completePersistence(result.savedLocally)
        }
        when (
            resolveSmartisanNoteExitAction(
                base = editorBaseNote,
                candidate = candidate,
                deleteBlankDraft = deleteBlankDraft && blankDraftDeletionEligibleAtEntry
            )
        ) {
            SmartisanNoteExitAction.SaveAndFlush -> viewModel.upsertNoteAndFlushResult(
                note = candidate,
                expectedWorkspaceKey = editorWorkspaceKey,
                reason = reason,
                draftCheckpoint = checkpointForAttempt,
                onComplete = completeNotePersistence
            )
            SmartisanNoteExitAction.DeleteBlankDraft -> {
                viewModel.deleteNotePermanentlyAndFlush(
                    noteId = latestNote.id,
                    expectedWorkspaceKey = editorWorkspaceKey,
                    reason = reason,
                    onComplete = completePersistence
                )
            }
            SmartisanNoteExitAction.Noop -> viewModel.flushStateToDisk(
                expectedWorkspaceKey = editorWorkspaceKey,
                reason = reason,
                onComplete = completePersistence
            )
        }
    }

    fun beginRichCommit(action: (RichTextEditorSnapshot) -> Unit) {
        pendingRichCommitAction = action
        nextRichCommitRequestId += 1L
        richCommitRequestId = nextRichCommitRequestId
    }

    fun createProductVersion(
        sourceVersionId: String,
        richSnapshot: RichTextEditorSnapshot? = null
    ) {
        if (versionCreationBusy || sourceVersionId.isBlank()) {
            return
        }
        versionCreationBusy = true
        busyLabel = "正在创建新版本…"
        val committedRichSnapshot = richSnapshot.takeIf { richTextEnabled }
        val candidate = editorBaseNote.toSmartisanDraftNote(
            title = titleText,
            plainBody = if (richTextEnabled) {
                committedRichSnapshot?.plain_text ?: richPlainBody
            } else {
                bodyFieldValue.text
            },
            richBodyHtml = committedRichSnapshot?.html ?: richBodyHtml,
            richTextEnabled = richTextEnabled,
            accentSeed = accentSeed,
            folderId = folderId,
            pinned = pinned,
            attachments = latestNote.attachments.filterNot { attachment ->
                attachment.id in hiddenAttachmentIds
            }
        )
        journalLatestDraft(
            titleOverride = candidate.title,
            plainBodyOverride = if (richTextEnabled) {
                committedRichSnapshot?.plain_text ?: richPlainBody
            } else {
                bodyFieldValue.text
            },
            richBodyHtmlOverride = committedRichSnapshot?.html ?: richBodyHtml,
            richTextEnabledOverride = richTextEnabled
        )
        viewModel.createNextNoteVersion(
            candidate,
            sourceVersionId,
            expectedWorkspaceKey = editorWorkspaceKey
        ) { created, message ->
            versionCreationBusy = false
            busyLabel = null
            if (created == null) {
                Toast.makeText(context, message, Toast.LENGTH_LONG).show()
            } else {
                editorBaseNote = created
                lastDurableExitDraft.value = created
                applyDraftFromNote(created)
                selectedVersionId = created.latestVersionId
                Toast.makeText(context, "已创建第 ${created.productVersions().size} 版", Toast.LENGTH_SHORT).show()
            }
        }
    }

    fun requestProductVersionCreation(sourceVersionId: String) {
        if (versionCreationBusy || busyLabel != null) {
            return
        }
        if (showingLatestVersion && richTextEnabled) {
            versionCreationBusy = true
            busyLabel = "正在保存当前内容…"
            beginRichCommit { snapshot ->
                versionCreationBusy = false
                createProductVersion(sourceVersionId, snapshot)
            }
        } else {
            createProductVersion(sourceVersionId)
        }
    }

    fun selectProductVersion(targetVersionId: String) {
        if (
            targetVersionId.isBlank() || targetVersionId == selectedVersionId ||
            productVersions.none { version -> version.id == targetVersionId } ||
            versionCreationBusy || busyLabel != null
        ) {
            return
        }
        if (!showingLatestVersion) {
            selectedVersionId = targetVersionId
            return
        }
        busyLabel = "正在保存当前内容…"
        val finishSwitch: (RichTextEditorSnapshot?) -> Unit = { snapshot ->
            persistLatestDraft(
                reason = "note_version_browse",
                deleteBlankDraft = false,
                richSnapshot = snapshot
            ) { persisted ->
                busyLabel = null
                if (persisted) {
                    selectedVersionId = targetVersionId
                } else {
                    Toast.makeText(context, "保存失败，仍停留在当前版本。", Toast.LENGTH_LONG).show()
                }
            }
        }
        if (richTextEnabled) {
            beginRichCommit { snapshot -> finishSwitch(snapshot) }
        } else {
            finishSwitch(null)
        }
    }

    val latestExitPersistence by rememberUpdatedState(
        newValue = { reason: String ->
            persistLatestDraft(reason = reason, deleteBlankDraft = false, onComplete = {})
        }
    )

    DisposableEffect(lifecycleOwner, note.id) {
        val observer = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_STOP) {
                latestExitPersistence("note_editor_stopped")
            }
        }
        lifecycleOwner.lifecycle.addObserver(observer)
        onDispose {
            lifecycleOwner.lifecycle.removeObserver(observer)
            editHistory.currentSnapshot = latestEditSnapshot
            if (context.noteProtectionActivity()?.isChangingConfigurations != true) {
                editHistoryViewModel.discard(editorSessionId)
            }
            latestExitPersistence("note_editor_disposed")
        }
    }

    fun persistAndFinishBack(richSnapshot: RichTextEditorSnapshot? = null) {
        persistLatestDraft(
            reason = "note_editor_back",
            deleteBlankDraft = true,
            richSnapshot = richSnapshot
        ) { persisted ->
            isSavingDraft = false
            busyLabel = null
            if (persisted) {
                onBack()
            } else {
                Toast.makeText(context, "保存失败，便签仍留在编辑页。", Toast.LENGTH_LONG).show()
            }
        }
    }

    fun handleBack() {
        if (isSavingDraft) {
            return
        }
        isSavingDraft = true
        busyLabel = "正在保存…"
        if (richTextEnabled && showingLatestVersion) {
            pendingRichCommitAction = { snapshot -> persistAndFinishBack(snapshot) }
            nextRichCommitRequestId += 1L
            richCommitRequestId = nextRichCommitRequestId
            return
        }
        persistAndFinishBack()
    }

    LaunchedEffect(richCommitRequestId) {
        val requestId = richCommitRequestId ?: return@LaunchedEffect
        delay(1_500L)
        if (richCommitRequestId == requestId) {
            richCommitRequestId = null
            pendingRichCommitAction = null
            isSavingDraft = false
            versionCreationBusy = false
            busyLabel = null
            Toast.makeText(context, "富文本仍在同步，请稍后再试。", Toast.LENGTH_LONG).show()
        }
    }

    BackHandler(
        enabled = !shareDialogVisible && !revisionDialogVisible && !moreActionsVisible &&
            (busyLabel == null || isSavingDraft)
    ) {
        handleBack()
    }

    fun applyBodyMutation(transform: (TextFieldValue) -> TextMutation) {
        markdownPreview = false
        val updated = transform(bodyFieldValue)
        if (updated.text != bodyFieldValue.text) {
            pushUndoSnapshot()
            journalLatestDraft(plainBodyOverride = updated.text)
        }
        bodyFieldValue = TextFieldValue(
            text = updated.text,
            selection = TextRange(updated.selectionStart, updated.selectionEnd)
        )
    }

    fun requestEditorTitleVisible() {
        scope.launch {
            runCatching { editorTitleBringIntoViewRequester.bringIntoView() }
            delay(140L)
            runCatching { editorTitleBringIntoViewRequester.bringIntoView() }
        }
    }

    fun requestEditorBodyVisible(
        rect: Rect? = null,
        throttleMillis: Long = 0L,
        keyboardAware: Boolean = false
    ) {
        val now = SystemClock.uptimeMillis()
        if (throttleMillis > 0L && now - lastBodyBringIntoViewAt < throttleMillis) {
            return
        }
        lastBodyBringIntoViewAt = now
        val targetRect = rect ?: run {
            if (richTextEnabled) return
            val layoutResult = markdownBodyLayoutResult ?: return
            val cursorOffset = bodyFieldValue.selection.end.coerceIn(
                0,
                minOf(bodyFieldValue.text.length, layoutResult.layoutInput.text.text.length)
            )
            val cursorRect = layoutResult.getCursorRect(cursorOffset)
            Rect(cursorRect.left, cursorRect.top, cursorRect.right, cursorRect.bottom + 36f)
        }
        if (!richTextEnabled && imeBottomPx > 0 && configuration.screenHeightDp >= 400 &&
            targetRect.top < with(density) { 24.dp.toPx() }
        ) {
            return
        }
        val adjustedRect = Rect(
            left = targetRect.left,
            top = targetRect.top,
            right = targetRect.right,
            bottom = targetRect.bottom + caretClearancePx
        )
        scope.launch {
            runCatching { editorBodyBringIntoViewRequester.bringIntoView(adjustedRect) }
            if (keyboardAware && imeBottomPx > 0) {
                delay(120L)
                runCatching { editorBodyBringIntoViewRequester.bringIntoView(adjustedRect) }
            }
        }
    }

    LaunchedEffect(
        note.id,
        richTextEnabled,
        bodyFieldFocused,
        bodyFieldValue.text,
        bodyFieldValue.selection,
        markdownBodyLayoutResult,
        imeBottomPx
    ) {
        if (richTextEnabled || !bodyFieldFocused) {
            return@LaunchedEffect
        }
        val layoutResult = markdownBodyLayoutResult ?: return@LaunchedEffect
        val layoutTextLength = layoutResult.layoutInput.text.text.length
        val cursorOffset = bodyFieldValue.selection.end.coerceIn(
            0,
            minOf(bodyFieldValue.text.length, layoutTextLength)
        )
        val cursorRect = layoutResult.getCursorRect(cursorOffset)
        requestEditorBodyVisible(
            rect = Rect(
                left = cursorRect.left,
                top = cursorRect.top,
                right = cursorRect.right,
                bottom = cursorRect.bottom + 36f
            ),
            throttleMillis = if (imeBottomPx > 0) 96L else 72L,
            keyboardAware = imeBottomPx > 0
        )
    }

    fun captureRewriteRevision() {
        if (titleText.isNotBlank() || draftSourceText.isNotBlank() || imageAttachments.isNotEmpty()) {
            viewModel.captureNoteRevision(
                previewNote,
                expectedWorkspaceKey = editorWorkspaceKey
            )
        }
    }

    fun enableRichTextMode() {
        if (richTextEnabled) {
            return
        }
        pushUndoSnapshot()
        captureRewriteRevision()
        val sourceText = bodyFieldValue.text
        richPlainBody = sourceText
        richBodyHtml = buildSmartisanRichTextBody(
            content = sourceText,
            markdownEnabled = looksLikeSmartisanMarkdown(sourceText)
        )
        richTextEnabled = true
        pendingRichTextCommands.clear()
        journalLatestDraft(
            plainBodyOverride = sourceText,
            richBodyHtmlOverride = richBodyHtml,
            richTextEnabledOverride = true
        )
    }

    fun disableRichTextMode() {
        if (!richTextEnabled) {
            return
        }
        pushUndoSnapshot()
        captureRewriteRevision()
        val plainText = richPlainBody
        bodyFieldValue = TextFieldValue(plainText, TextRange(plainText.length))
        richTextEnabled = false
        pendingRichTextCommands.clear()
        journalLatestDraft(
            plainBodyOverride = plainText,
            richTextEnabledOverride = false
        )
    }

    fun applyWritingTemplate(template: NoteWritingTemplate) {
        val currentBody = if (richTextEnabled) richPlainBody else bodyFieldValue.text
        val mergedBody = mergeNoteTemplateBody(current = currentBody, template = template.body)
        val wasBlankDraft = titleText.isBlank() && currentBody.isBlank() && imageAttachments.isEmpty()
        val titleWillChange = titleText.isBlank() && template.suggestedTitle.isNotBlank()
        val bodyWillChange = mergedBody != currentBody
        val accentWillChange = wasBlankDraft && accentSeed != template.accentSeed
        if (!titleWillChange && !bodyWillChange && !accentWillChange) {
            Toast.makeText(context, "模板内容已经在便签中。", Toast.LENGTH_SHORT).show()
            return
        }
        pushUndoSnapshot()
        if (titleWillChange) {
            titleText = template.suggestedTitle
        }
        if (accentWillChange) {
            accentSeed = template.accentSeed
        }
        if (richTextEnabled && bodyWillChange) {
            val templateHtml = buildSmartisanRichTextBody(
                content = template.body,
                markdownEnabled = looksLikeSmartisanMarkdown(template.body)
            )
            val currentHtml = richBodyHtml.ifBlank {
                buildSmartisanRichTextBody(
                    content = currentBody,
                    markdownEnabled = looksLikeSmartisanMarkdown(currentBody)
                )
            }
            richPlainBody = mergedBody
            richBodyHtml = appendSmartisanRichTextBody(currentHtml, templateHtml)
        } else if (!richTextEnabled && bodyWillChange) {
            bodyFieldValue = TextFieldValue(mergedBody, TextRange(mergedBody.length))
        }
        journalLatestDraft()
        requestEditorBodyVisible()
        Toast.makeText(context, "已插入${template.label}模板。", Toast.LENGTH_SHORT).show()
    }

    fun applyModelBody(text: String) {
        val safeText = text
        pushUndoSnapshot()
        if (richTextEnabled) {
            richPlainBody = safeText
            richBodyHtml = buildSmartisanRichTextBody(
                content = safeText,
                markdownEnabled = looksLikeSmartisanMarkdown(safeText)
            )
        } else {
            bodyFieldValue = TextFieldValue(safeText, TextRange(safeText.length))
        }
        journalLatestDraft(
            plainBodyOverride = safeText,
            richBodyHtmlOverride = richBodyHtml,
            richTextEnabledOverride = richTextEnabled
        )
        requestEditorBodyVisible()
    }

    fun appendTranscriptionResult(result: NoteMediaTranscriptionResult) {
        val insertion = result.toNoteBlockText()
        val currentBody = if (richTextEnabled) richPlainBody else bodyFieldValue.text
        val mergedBody = listOf(currentBody.trimEnd(), insertion)
            .filter(String::isNotBlank)
            .joinToString("\n\n")
        pushUndoSnapshot()
        if (titleText.isBlank()) {
            titleText = result.suggestedNoteTitle()
        }
        if (richTextEnabled) {
            richPlainBody = mergedBody
            richBodyHtml = buildSmartisanRichTextBody(
                content = mergedBody,
                markdownEnabled = looksLikeSmartisanMarkdown(mergedBody)
            )
        } else {
            bodyFieldValue = TextFieldValue(mergedBody, TextRange(mergedBody.length))
        }
        journalLatestDraft(
            plainBodyOverride = mergedBody,
            richBodyHtmlOverride = richBodyHtml,
            richTextEnabledOverride = richTextEnabled
        )
        requestEditorBodyVisible()
        Toast.makeText(context, "已写入本地转写文字。", Toast.LENGTH_SHORT).show()
    }

    fun requestModelRewrite(sourceOverride: String? = null) {
        if (busyLabel != null) {
            return
        }
        val apiKey = syncSession.aiApiKey.trim()
        if (apiKey.isBlank()) {
            val message = "请先在“我的”里填写 OpenAI API Key"
            viewModel.updateAiLastMessage(message)
            Toast.makeText(context, message, Toast.LENGTH_SHORT).show()
            return
        }
        val sourceBody = sourceOverride ?: if (richTextEnabled) richPlainBody else bodyFieldValue.text
        if (titleText.isBlank() && sourceBody.isBlank()) {
            Toast.makeText(context, "先写一点内容，再调用模型。", Toast.LENGTH_SHORT).show()
            return
        }
        val sourceTitle = titleText
        val baseUrl = syncSession.aiBaseUrl.ifBlank { DEFAULT_AI_BASE_URL }
        val model = syncSession.aiModel.ifBlank { DEFAULT_AI_MODEL }
        busyLabel = "模型正在整理…"
        viewModel.updateAiLastMessage("模型正在整理")
        scope.launch {
            val result = withContext(Dispatchers.IO) {
                NativeOptimizerBridge.completeNoteWithAi(
                    apiKey = apiKey,
                    baseUrl = baseUrl,
                    model = model,
                    title = sourceTitle,
                    content = sourceBody,
                    userInstruction = "整理这篇笔记，保留事实，补足结构。"
                )
            }
            val ok = result?.getOrNull(0)?.toBooleanStrictOrNull() == true
            val message = result?.getOrNull(1).orEmpty().ifBlank {
                if (ok) "已完成" else "模型请求不可用"
            }
            val output = result?.getOrNull(2).orEmpty()
            if (ok && output.isNotBlank()) {
                captureRewriteRevision()
                applyModelBody(output)
                viewModel.updateAiLastMessage("已写回便签")
                Toast.makeText(context, "已写回便签。", Toast.LENGTH_SHORT).show()
            } else {
                viewModel.updateAiLastMessage(message)
                Toast.makeText(context, message, Toast.LENGTH_LONG).show()
            }
            busyLabel = null
        }
    }

    val imagePicker = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.PickMultipleVisualMedia(6)
    ) { uris ->
        uris.forEach { uri ->
            viewModel.importNoteImage(
                note.id,
                uri,
                expectedWorkspaceKey = editorWorkspaceKey
            ) { attachment ->
                if (attachment != null && richTextEnabled) {
                    pendingRichTextCommands += RichTextEditorCommand.insertImage(
                        attachmentId = attachment.id,
                        description = attachment.displayName
                    )
                }
            }
        }
    }
    val mediaTranscriptionPicker = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument()
    ) { uri ->
        if (uri == null || busyLabel != null) {
            return@rememberLauncherForActivityResult
        }
        busyLabel = "正在本机离线转写..."
        viewModel.transcribeNoteMedia(
            sourceUri = uri,
            languageTag = NoteMediaTranscriptionLanguages.chinese.tag
        ) { result, message ->
            if (result != null) {
                appendTranscriptionResult(result)
            } else {
                Toast.makeText(context, message.ifBlank { "本地转写失败。" }, Toast.LENGTH_LONG).show()
            }
            busyLabel = null
        }
    }
    fun launchMediaTranscriptionPicker() {
        if (busyLabel != null) {
            return
        }
        mediaTranscriptionPicker.launch(arrayOf("audio/*", "video/*"))
    }

    val editorBottomClearance = if (imeBottomPx > 0) 0.dp else bottomContentPadding
    val scrollEditorChrome = imeBottomPx > 0 && configuration.screenHeightDp < 400
    val bodyCaretOnFirstLine = !richTextEnabled && bodyFieldFocused &&
        (markdownBodyLayoutResult?.let { layoutResult ->
            val cursorOffset = bodyFieldValue.selection.end.coerceIn(
                0,
                minOf(bodyFieldValue.text.length, layoutResult.layoutInput.text.text.length)
            )
            layoutResult.getLineForOffset(cursorOffset) == 0
        } == true)
    LaunchedEffect(note.id, imeBottomPx > 0, titleFieldFocused, bodyCaretOnFirstLine) {
        if (imeBottomPx > 0 && (titleFieldFocused || bodyCaretOnFirstLine)) {
            editorListState.scrollToItem(0)
        }
    }
    val editorChrome: @Composable () -> Unit = {
        SimpleNoteEditorTopBar(
            busy = busyLabel != null || !showingLatestVersion,
            canUndo = showingLatestVersion && undoStack.isNotEmpty(),
            canRedo = showingLatestVersion && redoStack.isNotEmpty(),
            compact = compactFormattingToolbar,
            onBack = ::handleBack,
            onUndo = ::undoEdit,
            onRedo = ::redoEdit,
            onRequestModelRewrite = { requestModelRewrite() },
            onPickImage = {
                imagePicker.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
            },
            onSave = ::handleBack
        )
        SimpleNoteMetadataRow(
            folderLabel = currentFolder?.name ?: "全部便签",
            updatedLabel = noteUpdatedLabel(
                selectedVersion?.toNoteEntry(previewNote) ?: previewNote,
                System.currentTimeMillis()
            ),
            characterCount = if (showingLatestVersion) {
                draftSourceText.length
            } else {
                selectedVersion?.document?.plainText(preserveStructure = false)?.length ?: 0
            },
            pinned = pinned,
            richTextEnabled = richTextEnabled,
            accent = paperAccent,
            onOpenPaperSettings = { if (showingLatestVersion) paperSettingsVisible = true },
            onTogglePinned = {
                if (showingLatestVersion) {
                    pushUndoSnapshot()
                    pinned = !pinned
                    journalLatestDraft()
                }
            },
            onToggleRichText = {
                if (showingLatestVersion) {
                    if (richTextEnabled) disableRichTextMode() else enableRichTextMode()
                }
            },
            onMoreActions = { if (showingLatestVersion) moreActionsVisible = true }
        )
    }

    Box(modifier = Modifier.fillMaxSize()) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .windowInsetsPadding(WindowInsets.statusBars.only(WindowInsetsSides.Top))
                .navigationBarsPadding()
                .imePadding()
        ) {
            if (showSheetHandle && imeBottomPx == 0) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(top = 8.dp, bottom = 6.dp),
                    contentAlignment = Alignment.Center
                ) {
                    Box(
                        modifier = Modifier
                            .size(width = 44.dp, height = 5.dp)
                            .clip(RoundedCornerShape(999.dp))
                            .background(MaterialTheme.colorScheme.outline.copy(alpha = 0.22f))
                    )
                }
            }
            if (!scrollEditorChrome) {
                editorChrome()
            }
            Box(
                modifier = Modifier
                    .weight(1f)
                    .padding(top = if (imeBottomPx > 0) 12.dp else 0.dp)
            ) {
                LazyColumn(
                    modifier = Modifier
                        .fillMaxSize(),
                    state = editorListState,
                    contentPadding = PaddingValues(
                        top = 10.dp,
                        bottom = editorBottomClearance + formattingToolbarReserve
                    ),
                    verticalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    if (scrollEditorChrome) {
                        item {
                            Column {
                                editorChrome()
                            }
                        }
                    }
                    if (imeBottomPx == 0) {
                        item(key = "note-version-bar") {
                            SimpleNoteVersionBar(
                            version = selectedVersion,
                            currentIndex = selectedVersionIndex,
                            totalCount = productVersions.size,
                            latest = showingLatestVersion,
                            busy = versionCreationBusy || busyLabel != null,
                            swipeEnabled = versionSwipeEnabled,
                            onOlder = {
                                productVersions.getOrNull(selectedVersionIndex - 1)?.let { older ->
                                    selectProductVersion(older.id)
                                }
                            },
                            onNewer = {
                                productVersions.getOrNull(selectedVersionIndex + 1)?.let { newer ->
                                    selectProductVersion(newer.id)
                                }
                            },
                            onCreate = {
                                selectedVersion?.id?.let(::requestProductVersionCreation)
                            }
                            )
                        }
                    } else {
                        item(key = "note-version-divider") {
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 24.dp)
                                    .height(1.dp)
                                    .background(MaterialTheme.colorScheme.outline.copy(alpha = 0.12f))
                            )
                        }
                    }
                    if (productVersions.size > 1 && imeBottomPx == 0) {
                        item(key = "note-version-stack-handle") {
                            NoteVersionStackHandle(
                                versionId = selectedVersion?.id,
                                currentIndex = selectedVersionIndex,
                                totalCount = productVersions.size,
                                enabled = versionSwipeEnabled,
                                onOlder = {
                                    productVersions.getOrNull(selectedVersionIndex - 1)?.let { older ->
                                        selectProductVersion(older.id)
                                    }
                                },
                                onNewer = {
                                    productVersions.getOrNull(selectedVersionIndex + 1)?.let { newer ->
                                        selectProductVersion(newer.id)
                                    }
                                }
                            )
                        }
                    }
                    item(key = "note-paper-card") {
                        AnimatedContent(
                            targetState = selectedVersion?.id.orEmpty(),
                            transitionSpec = {
                                val initialIndex = productVersions.indexOfFirst { it.id == initialState }
                                val targetIndex = productVersions.indexOfFirst { it.id == targetState }
                                val newer = targetIndex >= initialIndex
                                (
                                    slideInHorizontally(animationSpec = tween(180)) { width ->
                                        if (newer) width / 6 else -width / 6
                                    } + fadeIn(animationSpec = tween(140))
                                ).togetherWith(
                                    slideOutHorizontally(animationSpec = tween(160)) { width ->
                                        if (newer) -width / 8 else width / 8
                                    } + fadeOut(animationSpec = tween(120))
                                )
                            },
                            label = "note-version-card"
                        ) { activeVersionId ->
                            if (activeVersionId == previewNote.latestVersionId) {
                SmartisanCardSurface(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 12.dp),
                    accent = paperAccent,
                    shape = RoundedCornerShape(16.dp),
                    containerColor = noteSurfaceColor(accentSeed),
                    shadowElevation = 4.dp,
                    borderColor = paperAccent.copy(alpha = 0.12f)
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .background(
                                Brush.verticalGradient(
                                    colors = listOf(Color.White.copy(alpha = 0.16f), Color.Transparent)
                                )
                            )
                            .drawBehind {
                                val lineSpacing = 31.dp.toPx()
                                val firstLine = 96.dp.toPx()
                                var lineY = firstLine
                                while (lineY < size.height) {
                                    drawLine(
                                        color = paperAccent.copy(alpha = 0.08f),
                                        start = androidx.compose.ui.geometry.Offset(0f, lineY),
                                        end = androidx.compose.ui.geometry.Offset(size.width, lineY),
                                        strokeWidth = 1.dp.toPx()
                                    )
                                    lineY += lineSpacing
                                }
                            }
                            .padding(horizontal = 18.dp, vertical = 18.dp),
                        verticalArrangement = Arrangement.spacedBy(14.dp)
                    ) {
                        BasicTextField(
                            value = titleText,
                            onValueChange = {
                                val safeTitle = it
                                if (safeTitle != titleText) {
                                    pushUndoSnapshot()
                                    journalLatestDraft(titleOverride = safeTitle)
                                }
                                titleText = safeTitle
                            },
                            textStyle = MaterialTheme.typography.headlineSmall.copy(
                                fontWeight = FontWeight.SemiBold,
                                color = MaterialTheme.colorScheme.onSurface
                            ),
                            cursorBrush = SolidColor(MaterialTheme.colorScheme.secondary),
                            modifier = Modifier
                                .fillMaxWidth()
                                .bringIntoViewRequester(editorTitleBringIntoViewRequester)
                                .onFocusChanged {
                                    titleFieldFocused = it.isFocused
                                    if (it.isFocused) {
                                        requestEditorTitleVisible()
                                    }
                                },
                            decorationBox = { inner ->
                                if (titleText.isBlank()) {
                                    Text(
                                        text = "标题",
                                        style = MaterialTheme.typography.headlineSmall.copy(
                                            fontWeight = FontWeight.SemiBold,
                                            color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.28f)
                                        )
                                    )
                                }
                                inner()
                            }
                        )
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(1.dp)
                                .background(MaterialTheme.colorScheme.outline.copy(alpha = 0.14f))
                        )
                        if (!richTextEnabled && (note.resolvedDocument().markdownEnabled || looksLikeSmartisanMarkdown(bodyFieldValue.text))) {
                            androidx.compose.material3.TextButton(onClick = {
                                markdownFocusManager.clearFocus()
                                markdownPreview = !markdownPreview
                            }) {
                                Text(if (markdownPreview) "编辑原文" else "预览公式与排版")
                            }
                        }
                        if (richTextEnabled) {
                            SmartisanRichTextEditor(
                                html = richBodyHtml,
                                attachments = visibleAttachments,
                                placeholder = "写点什么",
                                accentColorArgb = paperAccent.toArgb(),
                                pendingCommand = pendingRichTextCommand,
                                commitRequestId = richCommitRequestId,
                                onCommandHandled = {
                                    if (pendingRichTextCommands.isNotEmpty()) {
                                        pendingRichTextCommands.removeAt(0)
                                    }
                                },
                                onCommitSnapshot = { requestId, snapshot ->
                                    if (richCommitRequestId == requestId) {
                                        richCommitRequestId = null
                                        val action = pendingRichCommitAction
                                        pendingRichCommitAction = null
                                        action?.invoke(snapshot)
                                    }
                                },
                                onCaretRectChange = { rect ->
                                    bodyFieldFocused = true
                                    requestEditorBodyVisible(
                                        rect = rect,
                                        throttleMillis = 48L,
                                        keyboardAware = imeBottomPx > 0
                                    )
                                },
                                onInteraction = {
                                    bodyFieldFocused = true
                                    requestEditorBodyVisible(
                                        throttleMillis = 96L,
                                        keyboardAware = imeBottomPx > 0
                                    )
                                },
                                onFocusChange = { focused ->
                                    bodyFieldFocused = focused
                                },
                                onSnapshotChange = { snapshot ->
                                    val safeHtml = snapshot.html
                                    val safePlainText = snapshot.plain_text
                                    var contentChanged = false
                                    if (richBodyHtml != safeHtml) {
                                        pushUndoSnapshot()
                                        richBodyHtml = safeHtml
                                        contentChanged = true
                                    }
                                    if (richPlainBody != safePlainText) {
                                        if (!contentChanged) {
                                            pushUndoSnapshot()
                                        }
                                        richPlainBody = safePlainText
                                        contentChanged = true
                                    }
                                    if (contentChanged) {
                                        journalLatestDraft(
                                            plainBodyOverride = safePlainText,
                                            richBodyHtmlOverride = safeHtml,
                                            richTextEnabledOverride = true
                                        )
                                        requestEditorBodyVisible(
                                            throttleMillis = 160L,
                                            keyboardAware = imeBottomPx > 0
                                        )
                                    }
                                },
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .bringIntoViewRequester(editorBodyBringIntoViewRequester)
                            )
                        } else if (markdownPreview) {
                            AndroidRenderedMarkdown(
                                content = bodyFieldValue.text,
                                modifier = Modifier.fillMaxWidth(),
                                preserveLineBreaks = true
                            )
                        } else {
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .defaultMinSize(minHeight = if (compactFormattingToolbar) 180.dp else 480.dp)
                                    .clickable(
                                        interactionSource = remember { MutableInteractionSource() },
                                        indication = null,
                                        onClick = { bodyFocusRequester.requestFocus() }
                                    )
                            ) {
                            val acceptBodyEdit: (TextFieldValue) -> Unit = { updated ->
                                val previous = bodyFieldValue
                                val safeText = updated.text
                                val safeValue = updated.copy(
                                    text = safeText,
                                    selection = TextRange(
                                        updated.selection.start.coerceIn(0, safeText.length),
                                        updated.selection.end.coerceIn(0, safeText.length)
                                    ),
                                    composition = updated.composition?.let {
                                        TextRange(
                                            start = it.start.coerceIn(0, safeText.length),
                                            end = it.end.coerceIn(0, safeText.length)
                                        )
                                    }
                                )
                                if (shouldInvokeModelFromDoubleSpace(previous, safeValue) && busyLabel == null) {
                                    pushUndoSnapshot()
                                    val cleaned = removeDoubleSpaceTrigger(safeValue)
                                    bodyFieldValue = cleaned
                                    if (cleaned.text != previous.text) {
                                        journalLatestDraft(plainBodyOverride = cleaned.text)
                                    }
                                    requestModelRewrite(cleaned.text)
                                } else {
                                    val textChanged = safeValue.text != previous.text
                                    if (textChanged) pushUndoSnapshot()
                                    bodyFieldValue = safeValue
                                    if (textChanged) journalLatestDraft(plainBodyOverride = safeValue.text)
                                }
                            }
                            BasicTextField(
                            value = bodyFieldValue,
                            keyboardOptions = androidx.compose.foundation.text.KeyboardOptions(autoCorrect = false),
                            onValueChange = acceptBodyEdit,
                            onTextLayout = { markdownBodyLayoutResult = it },
                            textStyle = MaterialTheme.typography.bodyLarge.copy(
                                color = MaterialTheme.colorScheme.onSurface,
                                lineHeight = 31.sp
                            ),
                            cursorBrush = SolidColor(MaterialTheme.colorScheme.secondary),
                            modifier = Modifier
                                .fillMaxWidth()
                                .focusRequester(bodyFocusRequester)
                                .bringIntoViewRequester(editorBodyBringIntoViewRequester)
                                .onPreviewKeyEvent { event ->
                                    if (event.nativeKeyEvent.keyCode != android.view.KeyEvent.KEYCODE_ENTER)
                                        return@onPreviewKeyEvent false
                                    val live = bodyFieldState.value
                                    val cursor = NativeOptimizerBridge.stickyEnterCursor(event.nativeKeyEvent,
                                        live.composition != null, live.selection.start, live.selection.end, live.text.length)
                                    if (cursor < 0) return@onPreviewKeyEvent false
                                    acceptBodyEdit(TextFieldValue(
                                        live.text.replaceRange(live.selection.min, live.selection.max, "\n"),
                                        TextRange(cursor)))
                                    true
                                }
                                .onFocusChanged {
                                    bodyFieldFocused = it.isFocused
                                    if (it.isFocused) {
                                        requestEditorBodyVisible(keyboardAware = true)
                                    }
                                },
                            decorationBox = { inner ->
                                Box(modifier = Modifier.fillMaxWidth()) {
                                    if (bodyFieldValue.text.isBlank()) {
                                        Text(
                                            text = "写点什么",
                                            style = MaterialTheme.typography.bodyLarge.copy(
                                                color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.28f),
                                                lineHeight = 31.sp
                                            )
                                        )
                                    }
                                    inner()
                                }
                            }
                                )
                            }
                        }
                        if (imageAttachments.isNotEmpty()) {
                            LazyRow(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                                items(imageAttachments, key = NoteAttachment::id) { attachment ->
                                    Box {
                                        NoteThumbnailBox(
                                            attachment = attachment,
                                            width = 132.dp,
                                            height = 132.dp,
                                            onClick = {
                                                onRequestPreviewAttachment(null, attachment.id)
                                            }
                                        )
                                        Box(
                                            modifier = Modifier
                                                .align(Alignment.TopEnd)
                                                .padding(8.dp)
                                        ) {
                                            MiniChromeIconBadge(
                                                icon = Icons.Rounded.DeleteForever,
                                                accent = MaterialTheme.colorScheme.primary,
                                                onClick = {
                                                    if (attachment.id !in hiddenAttachmentIds) {
                                                        hiddenAttachmentIds += attachment.id
                                                    }
                                                    if (richTextEnabled) {
                                                        richBodyHtml = removeRichTextAttachmentReference(
                                                            richBodyHtml,
                                                            attachment.id
                                                        )
                                                    }
                                                    viewModel.deleteNoteAttachment(
                                                        note.id,
                                                        attachment.id,
                                                        expectedWorkspaceKey = editorWorkspaceKey
                                                    )
                                                }
                                            )
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                            } else {
                                productVersions.firstOrNull { version -> version.id == activeVersionId }
                                    ?.let { historicalVersion ->
                                        HistoricalNoteVersionCard(
                                            version = historicalVersion,
                                            onPreviewAttachment = { attachmentId ->
                                                onRequestPreviewAttachment(
                                                    historicalVersion.id,
                                                    attachmentId
                                                )
                                            }
                                        )
                                    }
                            }
                        }
            }
                }
                if (showingLatestVersion) Box(
                    modifier = Modifier
                        .align(Alignment.BottomCenter)
                        .fillMaxWidth()
                        .padding(horizontal = 12.dp)
                        .padding(bottom = editorBottomClearance)
                ) {
                    NoteEditorKeyboardToolbar(
                        accent = paperAccent,
                        containerColor = MaterialTheme.colorScheme.surface,
                        compact = compactFormattingToolbar,
                        onApplyAction = { action ->
                            if (richTextEnabled) {
                                pushUndoSnapshot()
                                pendingRichTextCommands += action.toRichTextEditorCommand()
                            } else {
                                applyBodyMutation { current ->
                                    val transformed = NativeOptimizerBridge.transformNoteContent(
                                        action = action,
                                        content = current.text,
                                        selectionStart = current.selection.start,
                                        selectionEnd = current.selection.end
                                    )
                                    TextMutation(
                                        text = transformed.content,
                                        selectionStart = transformed.selectionStart,
                                        selectionEnd = transformed.selectionEnd
                                    )
                                }
                            }
                        }
                    )
                }
            }
        }

        busyLabel?.let { label ->
            Surface(
                modifier = Modifier
                    .align(Alignment.Center)
                    .clip(RoundedCornerShape(24.dp)),
                color = MaterialTheme.colorScheme.surface
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 18.dp, vertical = 14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    CircularProgressIndicator(modifier = Modifier.size(20.dp), strokeWidth = 2.5.dp)
                    Text(text = label, style = MaterialTheme.typography.bodyMedium)
                }
            }
        }
    }

    if (moreActionsVisible) {
        NoteMoreActionsDialog(
            richTextEnabled = richTextEnabled,
            canRunBusyAction = busyLabel == null,
            hasRevisions = note.revisions.isNotEmpty(),
            encrypted = note.encryption != null,
            onDismiss = { moreActionsVisible = false },
            onToggleRichText = {
                moreActionsVisible = false
                if (richTextEnabled) {
                    disableRichTextMode()
                } else {
                    enableRichTextMode()
                }
            },
            onPaperSettings = {
                moreActionsVisible = false
                paperSettingsVisible = true
            },
            onTranscribe = {
                moreActionsVisible = false
                launchMediaTranscriptionPicker()
            },
            onOrderedList = {
                moreActionsVisible = false
                if (richTextEnabled) {
                    pendingRichTextCommands += RichTextEditorCommand.ORDERED_LIST
                } else {
                    applyBodyMutation { current ->
                        toggleOrderedList(current.text, current.selection.start, current.selection.end)
                    }
                }
            },
            onManageEncryption = {
                moreActionsVisible = false
                encryptionError = ""
                if (previewNote.encryption == null) {
                    encryptDialogVisible = true
                } else {
                    encryptionSettingsVisible = true
                }
            },
            onShare = {
                moreActionsVisible = false
                shareDialogVisible = true
            },
            onCaptureRevision = {
                moreActionsVisible = false
                viewModel.captureNoteRevision(
                    previewNote,
                    expectedWorkspaceKey = editorWorkspaceKey
                ) { saved ->
                    Toast.makeText(
                        context,
                        if (saved) "已保存恢复点。" else "恢复点保存失败，请重试。",
                        if (saved) Toast.LENGTH_SHORT else Toast.LENGTH_LONG
                    ).show()
                }
            },
            onShowRevisions = {
                moreActionsVisible = false
                revisionDialogVisible = true
            },
            onDelete = {
                moreActionsVisible = false
                onRequestDelete()
            }
        )
    }

    if (paperSettingsVisible) {
        NotePaperSettingsDialog(
            folders = folders,
            folderId = folderId,
            accentSeed = accentSeed,
            onDismiss = { paperSettingsVisible = false },
            onSelectFolder = { selectedFolderId ->
                if (folderId != selectedFolderId) {
                    pushUndoSnapshot()
                    folderId = selectedFolderId
                    journalLatestDraft()
                }
            },
            onSelectTone = { selectedAccentSeed ->
                if (accentSeed != selectedAccentSeed) {
                    pushUndoSnapshot()
                    accentSeed = selectedAccentSeed
                    journalLatestDraft()
                }
            },
            onApplyTemplate = { template ->
                paperSettingsVisible = false
                applyWritingTemplate(template)
            }
        )
    }

    if (shareDialogVisible) {
        NoteShareDialog(
            onDismiss = { shareDialogVisible = false },
            onCopy = {
                copyTextToClipboard(context, previewNote.displayTitle(), buildShareableNoteText(previewNote))
                Toast.makeText(context, "已复制便签内容。", Toast.LENGTH_SHORT).show()
                shareDialogVisible = false
            },
            onShareText = {
                shareTextWithChooser(context, buildShareableNoteText(previewNote), "分享便签")
                shareDialogVisible = false
            },
            onShareImage = {
                scope.launch {
                    shareDialogVisible = false
                    busyLabel = "正在生成长图…"
                    exportNoteAsImage(context, workspaceKey, previewNote, currentFolder, true)
                    busyLabel = null
                }
            },
            onShareHtml = {
                scope.launch {
                    shareDialogVisible = false
                    busyLabel = "正在生成网页…"
                    val htmlFile = exportNoteAsHtml(context, workspaceKey, previewNote, currentFolder)
                    shareFileWithChooser(context, htmlFile, "text/html", "分享网页便签")
                    busyLabel = null
                }
            }
        )
    }

    if (revisionDialogVisible) {
        NoteRevisionHistoryDialog(
            revisions = note.revisions,
            onDismiss = { revisionDialogVisible = false },
            onRestore = { revision ->
                val restoredNote = latestNote.copy(
                    title = revision.title,
                    content = revision.content,
                    document = revision.document,
                    accentSeed = revision.accentSeed,
                    pinned = revision.pinned,
                    folderId = revision.folderId,
                    deletedAtEpochMillis = null
                )
                viewModel.restoreNoteRevision(
                    noteId = note.id,
                    revisionId = revision.id,
                    expectedWorkspaceKey = editorWorkspaceKey
                ) { restored ->
                    if (restored) {
                        applyDraftFromNote(restoredNote)
                        revisionDialogVisible = false
                        Toast.makeText(context, "已从恢复点还原。", Toast.LENGTH_SHORT).show()
                    } else {
                        Toast.makeText(context, "恢复点保存失败，请重试。", Toast.LENGTH_LONG).show()
                    }
                }
            }
        )
    }

    if (encryptDialogVisible) {
        NotePasswordDialog(
            title = "加密便签",
            description = "设置后，标题、正文、富文本和版本记录只以密文保存。密码无法找回。",
            confirmPassword = true,
            busy = encryptionBusy,
            errorMessage = encryptionError,
            confirmLabel = "开始加密",
            onDismiss = { if (!encryptionBusy) encryptDialogVisible = false },
            onConfirm = { password ->
                encryptionBusy = true
                encryptionError = ""
                viewModel.encryptNote(
                    previewNote,
                    password,
                    expectedWorkspaceKey = editorWorkspaceKey
                ) { encrypted, message ->
                    encryptionBusy = false
                    if (encrypted) {
                        encryptDialogVisible = false
                        onBack()
                    } else {
                        encryptionError = message
                    }
                }
            }
        )
    }

    if (encryptionSettingsVisible) {
        NoteProtectionSettingsDialog(
            busy = encryptionBusy,
            onDismiss = { if (!encryptionBusy) encryptionSettingsVisible = false },
            onLock = {
                encryptionBusy = true
                viewModel.upsertNoteAndFlush(
                    note = previewNote,
                    expectedWorkspaceKey = editorWorkspaceKey,
                    reason = "encrypted_sticky_lock",
                    draftCheckpoint = latestJournalCheckpoint
                ) { persisted ->
                    encryptionBusy = false
                    if (persisted) {
                        encryptionSettingsVisible = false
                        onBack()
                    } else {
                        Toast.makeText(context, "锁定前保存失败，请重试", Toast.LENGTH_LONG).show()
                    }
                }
            },
            onChangePassword = {
                encryptionSettingsVisible = false
                encryptionError = ""
                changePasswordDialogVisible = true
            },
            onDisableEncryption = {
                encryptionSettingsVisible = false
                encryptionError = ""
                disableEncryptionDialogVisible = true
            }
        )
    }

    if (changePasswordDialogVisible) {
        NotePasswordDialog(
            title = "修改密码",
            description = "会生成新的加密密钥并重新加密当前内容。旧密码随后失效。",
            confirmPassword = true,
            busy = encryptionBusy,
            errorMessage = encryptionError,
            confirmLabel = "修改密码",
            onDismiss = { if (!encryptionBusy) changePasswordDialogVisible = false },
            onConfirm = { password ->
                encryptionBusy = true
                encryptionError = ""
                viewModel.changeEncryptedNotePassword(
                    previewNote,
                    password,
                    expectedWorkspaceKey = editorWorkspaceKey
                ) { changed, message ->
                    encryptionBusy = false
                    if (changed) {
                        changePasswordDialogVisible = false
                        onBack()
                    } else {
                        encryptionError = message
                    }
                }
            }
        )
    }

    if (disableEncryptionDialogVisible) {
        DisableNoteEncryptionDialog(
            busy = encryptionBusy,
            errorMessage = encryptionError,
            onDismiss = { if (!encryptionBusy) disableEncryptionDialogVisible = false },
            onConfirm = {
                encryptionBusy = true
                encryptionError = ""
                viewModel.disableNoteEncryption(
                    previewNote,
                    expectedWorkspaceKey = editorWorkspaceKey
                ) { disabled, message ->
                    encryptionBusy = false
                    if (disabled) {
                        disableEncryptionDialogVisible = false
                        onBack()
                    } else {
                        encryptionError = message
                    }
                }
            }
        )
    }
}

internal fun isSmartisanDraftDirty(base: NoteEntry, candidate: NoteEntry): Boolean {
    val baseDraft = base.toSmartisanDraft()
    val candidateDraft = candidate.toSmartisanDraft()
    val baseBody = baseDraft.plainBody.replace("\r\n", "\n").trimEnd()
    val candidateBody = candidateDraft.plainBody.replace("\r\n", "\n").trimEnd()
    return base.kind != candidate.kind ||
        baseDraft.title.trim() != candidateDraft.title.trim() ||
        baseBody != candidateBody ||
        baseDraft.richTextEnabled != candidateDraft.richTextEnabled ||
        (baseDraft.richTextEnabled && baseDraft.richBodyHtml.trim() != candidateDraft.richBodyHtml.trim()) ||
        base.accentSeed != candidate.accentSeed ||
        base.pinned != candidate.pinned ||
        base.folderId != candidate.folderId ||
        base.attachments != candidate.attachments
}

internal fun NoteEntry.versionIdForSearchQuery(rawQuery: String): String {
    val versions = productVersions()
    val latest = versions.firstOrNull { version -> version.id == latestVersionId }
        ?: versions.lastOrNull()
    val query = rawQuery.trim()
    if (query.isBlank() || latest?.searchableText()?.contains(query, ignoreCase = true) == true) {
        return latest?.id ?: latestVersionId
    }
    return versions
        .firstOrNull { version ->
            version.id != latest?.id && version.searchableText().contains(query, ignoreCase = true)
        }
        ?.id
        ?: latest?.id
        ?: latestVersionId
}

private fun shouldInvokeModelFromDoubleSpace(previous: TextFieldValue, updated: TextFieldValue): Boolean {
    val cursor = updated.selection.end
    if (updated.text.length != previous.text.length + 1) return false
    if (cursor < 2 || cursor > updated.text.length) return false
    return updated.text[cursor - 1] == ' ' && updated.text[cursor - 2] == ' '
}

private fun removeDoubleSpaceTrigger(value: TextFieldValue): TextFieldValue {
    val cursor = value.selection.end.coerceIn(0, value.text.length)
    if (cursor < 1) return value
    val nextText = value.text.removeRange(cursor - 1, cursor)
    val nextCursor = (cursor - 1).coerceIn(0, nextText.length)
    return value.copy(
        text = nextText,
        selection = TextRange(nextCursor, nextCursor),
        composition = null
    )
}

internal fun resolveSmartisanNoteExitAction(
    base: NoteEntry,
    candidate: NoteEntry,
    deleteBlankDraft: Boolean = true
): SmartisanNoteExitAction {
    if (candidate.isBlankDraft()) {
        return if (deleteBlankDraft && base.isBlankDraft()) {
            SmartisanNoteExitAction.DeleteBlankDraft
        } else if (isSmartisanDraftDirty(base, candidate)) {
            SmartisanNoteExitAction.SaveAndFlush
        } else {
            SmartisanNoteExitAction.Noop
        }
    }
    if (isSmartisanDraftDirty(base, candidate)) {
        return SmartisanNoteExitAction.SaveAndFlush
    }
    return SmartisanNoteExitAction.Noop
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun SmartisanNoteCard(
    note: NoteEntry,
    folder: NoteFolder?,
    now: Long,
    onOpen: () -> Unit,
    onTogglePinned: () -> Unit
) {
    val accent = accentFor(note.accentSeed)
    val interactionSource = remember { MutableInteractionSource() }
    val pressed by interactionSource.collectIsPressedAsState()
    SmartisanCardSurface(
        modifier = Modifier
            .fillMaxWidth()
            .graphicsLayer { translationY = if (pressed) 2f else 0f }
            .clip(RoundedCornerShape(28.dp))
            .clickable(interactionSource = interactionSource, indication = null, onClick = onOpen),
        accent = accent,
        shape = RoundedCornerShape(28.dp),
        containerColor = noteSurfaceColor(note.accentSeed),
        shadowElevation = 8.dp,
        borderColor = accent.copy(alpha = 0.16f)
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(
                    text = note.displayTitle(),
                    modifier = Modifier.weight(1f),
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                    style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold)
                )
                Spacer(modifier = Modifier.width(8.dp))
                MiniChromeIconBadge(
                    icon = Icons.Rounded.PushPin,
                    accent = if (note.pinned) accent else MaterialTheme.colorScheme.onSurface.copy(alpha = 0.42f),
                    onClick = onTogglePinned
                )
            }
            Text(
                text = note.previewBody(),
                maxLines = 3,
                overflow = TextOverflow.Ellipsis,
                style = MaterialTheme.typography.bodyMedium.copy(
                    color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.72f)
                )
            )
            if (note.documentImageAttachments().isNotEmpty()) {
                LazyRow(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    items(note.documentImageAttachments(3), key = NoteAttachment::id) { attachment ->
                        NoteThumbnailBox(attachment = attachment, width = 92.dp, height = 74.dp)
                    }
                }
            }
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                folder?.let { MiniChromeBadge(label = it.name, accent = accentFor("blue")) }
                note.checklistStats()?.let { stats ->
                    MiniChromeBadge(
                        label = "待办 ${stats.completed}/${stats.total}",
                        accent = if (stats.remaining == 0) accentFor("green") else accent
                    )
                }
                MiniChromeBadge(label = noteUpdatedLabel(note, now), accent = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.56f))
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun SmartisanTrashCard(
    note: NoteEntry,
    folder: NoteFolder?,
    now: Long,
    onRestore: () -> Unit,
    onDeletePermanently: () -> Unit
) {
    SmartisanCardSurface(
        accent = MaterialTheme.colorScheme.primary,
        shape = RoundedCornerShape(28.dp),
        containerColor = MaterialTheme.colorScheme.surface,
        shadowElevation = 4.dp
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Text(
                text = note.displayTitle(),
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
                style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold)
            )
            Text(
                text = note.previewBody(),
                maxLines = 3,
                overflow = TextOverflow.Ellipsis,
                style = MaterialTheme.typography.bodyMedium.copy(
                    color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.7f)
                )
            )
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                folder?.let { MiniChromeBadge(label = it.name, accent = accentFor("blue")) }
                MiniChromeBadge(
                    label = note.deletedAtEpochMillis?.let { "删除于 ${safeFormat(timeFormatter, it)}" } ?: noteUpdatedLabel(note, now),
                    accent = MaterialTheme.colorScheme.primary
                )
            }
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                PhysicalButton(
                    label = "恢复",
                    icon = Icons.Rounded.RestoreFromTrash,
                    accent = accentFor("green"),
                    filled = false,
                    modifier = Modifier.weight(1f),
                    onClick = onRestore
                )
                PhysicalButton(
                    label = "彻底删除",
                    icon = Icons.Rounded.DeleteForever,
                    accent = MaterialTheme.colorScheme.primary,
                    filled = false,
                    modifier = Modifier.weight(1f),
                    onClick = onDeletePermanently
                )
            }
        }
    }
}

@Composable
private fun NoteListEmptyCard(title: String, description: String) {
    SmartisanCardSurface(
        accent = notesAccentColor,
        shape = RoundedCornerShape(28.dp),
        containerColor = MaterialTheme.colorScheme.surface,
        shadowElevation = 4.dp
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(24.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Text(text = title, style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold))
            Text(
                text = description,
                style = MaterialTheme.typography.bodyMedium.copy(
                    color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.64f)
                )
            )
        }
    }
}

@Composable
private fun NoteActionChip(
    text: String,
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    accent: Color,
    enabled: Boolean = true,
    onClick: () -> Unit
) {
    Surface(
        modifier = Modifier.clickable(enabled = enabled, onClick = onClick),
        shape = RoundedCornerShape(18.dp),
        color = accent.copy(alpha = if (enabled) 0.1f else 0.04f)
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            BalancedIcon(
                imageVector = icon,
                tint = if (enabled) accent else accent.copy(alpha = 0.42f),
                size = 16.dp
            )
            Text(
                text = text,
                style = MaterialTheme.typography.labelLarge.copy(
                    color = if (enabled) accent else accent.copy(alpha = 0.42f),
                    fontWeight = FontWeight.SemiBold
                )
            )
        }
    }
}

private fun Modifier.noteVersionSwipeGesture(
    enabled: Boolean,
    versionId: String?,
    currentIndex: Int,
    totalCount: Int,
    onOlder: () -> Unit,
    onNewer: () -> Unit
): Modifier {
    if (!enabled) {
        return this
    }
    return pointerInput(versionId, currentIndex, totalCount) {
        var horizontalDrag = 0f
        val swipeThreshold = 44.dp.toPx()
        detectHorizontalDragGestures(
            onDragStart = { horizontalDrag = 0f },
            onHorizontalDrag = { change, dragAmount ->
                horizontalDrag += dragAmount
                change.consume()
            },
            onDragCancel = { horizontalDrag = 0f },
            onDragEnd = {
                when {
                    horizontalDrag <= -swipeThreshold && currentIndex < totalCount - 1 -> onNewer()
                    horizontalDrag >= swipeThreshold && currentIndex > 0 -> onOlder()
                }
                horizontalDrag = 0f
            }
        )
    }
}

@Composable
private fun NoteVersionStackHandle(
    versionId: String?,
    currentIndex: Int,
    totalCount: Int,
    enabled: Boolean,
    onOlder: () -> Unit,
    onNewer: () -> Unit
) {
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .height(44.dp)
            .padding(horizontal = 24.dp)
            .noteVersionSwipeGesture(
                enabled = enabled,
                versionId = versionId,
                currentIndex = currentIndex,
                totalCount = totalCount,
                onOlder = onOlder,
                onNewer = onNewer
            )
    ) {
        Surface(
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .fillMaxWidth()
                .padding(horizontal = 20.dp)
                .height(22.dp),
            shape = RoundedCornerShape(topStart = 16.dp, topEnd = 16.dp),
            color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.48f)
        ) {}
        Surface(
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .fillMaxWidth()
                .padding(horizontal = 10.dp)
                .height(28.dp),
            shape = RoundedCornerShape(topStart = 16.dp, topEnd = 16.dp),
            color = MaterialTheme.colorScheme.surface.copy(alpha = 0.92f),
            tonalElevation = 1.dp
        ) {}
        Box(
            modifier = Modifier
                .align(Alignment.Center)
                .size(width = 46.dp, height = 4.dp)
                .clip(RoundedCornerShape(999.dp))
                .background(
                    if (enabled) {
                        accentFor("amber").copy(alpha = 0.46f)
                    } else {
                        MaterialTheme.colorScheme.outline.copy(alpha = 0.22f)
                    }
                )
        )
    }
}

@Composable
private fun SimpleNoteVersionBar(
    version: NoteVersionSnapshot?,
    currentIndex: Int,
    totalCount: Int,
    latest: Boolean,
    busy: Boolean,
    swipeEnabled: Boolean,
    onOlder: () -> Unit,
    onNewer: () -> Unit,
    onCreate: () -> Unit
) {
    Surface(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp)
            .noteVersionSwipeGesture(
                enabled = swipeEnabled,
                versionId = version?.id,
                currentIndex = currentIndex,
                totalCount = totalCount,
                onOlder = onOlder,
                onNewer = onNewer
            ),
        shape = RoundedCornerShape(18.dp),
        color = MaterialTheme.colorScheme.surface,
        tonalElevation = 1.dp
    ) {
        Column(
            modifier = Modifier.padding(horizontal = 14.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(9.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text(
                        text = if (totalCount > 1) {
                            "版本 ${version?.sequence ?: currentIndex + 1L} / $totalCount"
                        } else {
                            "第 ${version?.sequence ?: 1L} 版"
                        },
                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.SemiBold)
                    )
                    Text(
                        text = "创建于 ${safeFormat(dateTimeFormatter, version?.createdAtEpochMillis ?: 0L, "--")}",
                        style = MaterialTheme.typography.bodySmall.copy(
                            color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.56f)
                        )
                    )
                }
                MiniChromeBadge(
                    label = if (latest) "最新" else "历史版本",
                    accent = if (latest) accentFor("green") else accentFor("amber")
                )
            }
            if (totalCount > 1) {
                Text(
                    text = "向右查看旧版，向左查看新版",
                    style = MaterialTheme.typography.labelSmall.copy(
                        color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.48f)
                    )
                )
            }
            PhysicalButton(
                label = when {
                    busy -> "正在创建"
                    latest -> "下一个版本"
                    else -> "基于此版本创建新版本"
                },
                icon = Icons.Rounded.Add,
                accent = accentFor("amber"),
                filled = latest,
                enabled = !busy && version != null,
                modifier = Modifier.fillMaxWidth(),
                onClick = onCreate
            )
        }
    }
}

@Composable
private fun HistoricalNoteVersionCard(
    version: NoteVersionSnapshot,
    onPreviewAttachment: (String) -> Unit
) {
    val accent = accentFor(version.accentSeed)
    val body = version.document.plainText(preserveStructure = true).ifBlank { version.content }
    val formattedHistory = version.document.richTextEnabled || version.document.markdownEnabled
    val historicalHtml = remember(version.id, version.document, version.content) {
        version.historicalDisplayHtml()
    }
    val inlineAttachmentIds = remember(version.document) {
        if (version.document.richTextEnabled) {
            version.document.richTextAttachmentIds().toSet()
        } else {
            emptySet()
        }
    }
    val galleryAttachments = remember(version.attachments, inlineAttachmentIds) {
        version.attachments.filterNot { attachment -> attachment.id in inlineAttachmentIds }
    }
    SmartisanCardSurface(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp),
        accent = accent,
        shape = RoundedCornerShape(16.dp),
        containerColor = noteSurfaceColor(version.accentSeed),
        shadowElevation = 4.dp,
        borderColor = accent.copy(alpha = 0.12f)
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .background(
                    Brush.verticalGradient(
                        colors = listOf(Color.White.copy(alpha = 0.16f), Color.Transparent)
                    )
                )
                .padding(horizontal = 18.dp, vertical = 18.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp)
        ) {
            SelectionContainer {
                Text(
                    text = version.title.ifBlank { "未命名便签" },
                    style = MaterialTheme.typography.headlineSmall.copy(
                        fontWeight = FontWeight.SemiBold,
                        color = MaterialTheme.colorScheme.onSurface
                    )
                )
            }
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(1.dp)
                    .background(MaterialTheme.colorScheme.outline.copy(alpha = 0.14f))
            )
            if (version.document.markdownEnabled && !version.document.richTextEnabled) {
                AndroidRenderedMarkdown(content = body, modifier = Modifier.fillMaxWidth(), preserveLineBreaks = true)
            } else if (formattedHistory) {
                SmartisanRichTextEditor(
                    html = historicalHtml,
                    attachments = version.attachments,
                    placeholder = "这个版本没有正文。",
                    accentColorArgb = accent.toArgb(),
                    pendingCommand = null,
                    commitRequestId = null,
                    onCommandHandled = {},
                    onSnapshotChange = {},
                    onCommitSnapshot = { _, _ -> },
                    readOnly = true,
                    modifier = Modifier.fillMaxWidth()
                )
            } else {
                SelectionContainer {
                    Text(
                        text = body.ifBlank { "这个版本没有正文。" },
                        style = MaterialTheme.typography.bodyLarge.copy(
                            color = MaterialTheme.colorScheme.onSurface,
                            lineHeight = 31.sp
                        )
                    )
                }
            }
            if (galleryAttachments.isNotEmpty()) {
                LazyRow(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    items(galleryAttachments, key = NoteAttachment::id) { attachment ->
                        NoteThumbnailBox(
                            attachment = attachment,
                            width = 132.dp,
                            height = 132.dp,
                            onClick = { onPreviewAttachment(attachment.id) }
                        )
                    }
                }
            }
        }
    }
}

internal fun NoteVersionSnapshot.historicalDisplayHtml(): String {
    val body = document.plainText(preserveStructure = true).ifBlank { content }
    if (document.richTextEnabled) {
        val richHtml = document.blocks
            .firstOrNull { block -> block.type == NoteBlockType.TEXT }
            ?.text
            .orEmpty()
            .trim()
        if (richHtml.isNotBlank()) {
            return richHtml
        }
    }
    return buildSmartisanRichTextBody(body, document.markdownEnabled)
}

@Composable
private fun SimpleNoteEditorTopBar(
    busy: Boolean,
    canUndo: Boolean,
    canRedo: Boolean,
    compact: Boolean = false,
    onBack: () -> Unit,
    onUndo: () -> Unit,
    onRedo: () -> Unit,
    onRequestModelRewrite: () -> Unit,
    onPickImage: () -> Unit,
    onSave: () -> Unit
) {
    val barColor = Color(0xFF73584B)
    val contentColor = Color(0xFFFDF8F2)
    val actionSize = if (compact) 40.dp else 46.dp
    Surface(
        modifier = Modifier.fillMaxWidth(),
        color = barColor
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 8.dp, vertical = if (compact) 4.dp else 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(2.dp)
        ) {
            SimpleNoteIconButton(
                label = "返回",
                icon = Icons.AutoMirrored.Rounded.ArrowBack,
                tint = contentColor,
                size = actionSize,
                onClick = onBack
            )
            SimpleNoteIconButton(
                label = "撤销",
                icon = Icons.AutoMirrored.Rounded.Undo,
                tint = contentColor,
                size = actionSize,
                enabled = canUndo,
                onClick = onUndo
            )
            SimpleNoteIconButton(
                label = "重做",
                icon = Icons.AutoMirrored.Rounded.Redo,
                tint = contentColor,
                size = actionSize,
                enabled = canRedo,
                onClick = onRedo
            )
            Spacer(modifier = Modifier.weight(1f))
            SimpleNoteTextButton(
                label = "AI",
                tint = contentColor,
                size = actionSize,
                enabled = !busy,
                onClick = onRequestModelRewrite
            )
            SimpleNoteIconButton(
                label = "图片",
                icon = Icons.Rounded.Image,
                tint = contentColor,
                size = actionSize,
                enabled = !busy,
                onClick = onPickImage
            )
            SimpleNoteIconButton(
                label = "完成",
                icon = Icons.Rounded.Check,
                tint = contentColor,
                size = actionSize,
                enabled = !busy,
                onClick = onSave
            )
        }
    }
}

@Composable
private fun SimpleNoteMetadataRow(
    folderLabel: String,
    updatedLabel: String,
    characterCount: Int,
    pinned: Boolean,
    richTextEnabled: Boolean,
    accent: Color,
    onOpenPaperSettings: () -> Unit,
    onTogglePinned: () -> Unit,
    onToggleRichText: () -> Unit,
    onMoreActions: () -> Unit
) {
    Surface(
        modifier = Modifier.fillMaxWidth(),
        color = MaterialTheme.colorScheme.surface
    ) {
        BoxWithConstraints(modifier = Modifier.fillMaxWidth()) {
            val largeText = LocalDensity.current.fontScale >= 1.5f
            val scrollMetadata = largeText || maxWidth < 360.dp
            val metadataScrollState = rememberScrollState()
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 10.dp, vertical = 7.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(5.dp)
            ) {
                Row(
                    modifier = Modifier
                        .weight(1f)
                        .then(
                            if (scrollMetadata) Modifier.horizontalScroll(metadataScrollState)
                            else Modifier
                        ),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(5.dp)
                ) {
                    SimpleNoteMetadataPill(
                        modifier = Modifier.width(if (scrollMetadata) if (largeText) 144.dp else 96.dp else 104.dp),
                        text = folderLabel,
                        accent = accent,
                        onClick = onOpenPaperSettings
                    )
                    Text(
                        text = "$updatedLabel | $characterCount 字",
                        modifier = if (scrollMetadata) {
                            Modifier.width(if (largeText) 220.dp else 152.dp)
                        } else {
                            Modifier.weight(1f)
                        },
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        style = MaterialTheme.typography.labelMedium.copy(
                            color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.54f),
                            letterSpacing = 0.sp
                        )
                    )
                }
                SimpleNoteIconButton(
                    label = if (pinned) "取消置顶" else "置顶",
                    icon = Icons.Rounded.PushPin,
                    tint = if (pinned) accent else MaterialTheme.colorScheme.onSurface.copy(alpha = 0.38f),
                    size = 40.dp,
                    onClick = onTogglePinned
                )
                SimpleNoteMetadataPill(
                    modifier = Modifier.width(if (largeText) 72.dp else 48.dp),
                    text = if (richTextEnabled) "RTF" else "TXT",
                    accent = accent,
                    onClick = onToggleRichText
                )
                SimpleNoteIconButton(
                    label = "更多",
                    icon = Icons.Rounded.MoreHoriz,
                    tint = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.58f),
                    size = 40.dp,
                    onClick = onMoreActions
                )
            }
        }
    }
}

@Composable
private fun SimpleNoteIconButton(
    label: String,
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    tint: Color,
    size: Dp = 46.dp,
    enabled: Boolean = true,
    onClick: () -> Unit
) {
    Box(
        modifier = Modifier
            .size(size)
            .clip(RoundedCornerShape(14.dp))
            .clickable(enabled = enabled, onClick = onClick),
        contentAlignment = Alignment.Center
    ) {
        BalancedIcon(
            imageVector = icon,
            tint = if (enabled) tint else tint.copy(alpha = 0.32f),
            size = 23.dp,
            contentDescription = label
        )
    }
}

@Composable
private fun SimpleNoteTextButton(
    label: String,
    tint: Color,
    size: Dp = 46.dp,
    enabled: Boolean = true,
    onClick: () -> Unit
) {
    Box(
        modifier = Modifier
            .size(size)
            .clip(RoundedCornerShape(14.dp))
            .clickable(enabled = enabled, onClick = onClick),
        contentAlignment = Alignment.Center
    ) {
        Text(
            text = label,
            maxLines = 1,
            style = (if (size <= 42.dp) MaterialTheme.typography.titleSmall else MaterialTheme.typography.titleMedium).copy(
                color = if (enabled) tint else tint.copy(alpha = 0.32f),
                fontWeight = FontWeight.Bold
            )
        )
    }
}

@Composable
private fun SimpleNoteMetadataPill(
    text: String,
    accent: Color,
    modifier: Modifier = Modifier,
    onClick: () -> Unit
) {
    Surface(
        modifier = modifier
            .clip(RoundedCornerShape(10.dp))
            .clickable(onClick = onClick),
        shape = RoundedCornerShape(10.dp),
        color = accent.copy(alpha = 0.09f)
    ) {
        Box(
            modifier = Modifier.padding(horizontal = 9.dp, vertical = 8.dp),
            contentAlignment = Alignment.Center
        ) {
            Text(
                text = text,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                style = MaterialTheme.typography.labelLarge.copy(
                    color = accent,
                    fontWeight = FontWeight.SemiBold
                )
            )
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun NotePaperSettingsDialog(
    folders: List<NoteFolder>,
    folderId: String?,
    accentSeed: String,
    onDismiss: () -> Unit,
    onSelectFolder: (String?) -> Unit,
    onSelectTone: (String) -> Unit,
    onApplyTemplate: (NoteWritingTemplate) -> Unit
) {
    Dialog(onDismissRequest = onDismiss) {
        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(max = 720.dp)
                .windowInsetsPadding(WindowInsets.safeDrawing)
                .padding(20.dp),
            shape = RoundedCornerShape(24.dp),
            color = MaterialTheme.colorScheme.background
        ) {
            LazyColumn(
                contentPadding = PaddingValues(20.dp),
                verticalArrangement = Arrangement.spacedBy(18.dp)
            ) {
                item {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            text = "便签设置",
                            style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.SemiBold)
                        )
                        CapsuleAction(
                            text = "关闭",
                            icon = Icons.AutoMirrored.Rounded.ArrowBack,
                            onClick = onDismiss
                        )
                    }
                }
                item {
                    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Text(text = "文件夹", style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold))
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            ChoicePill(
                                text = "暂不分类",
                                selected = folderId == null,
                                accent = accentFor("amber"),
                                onClick = { onSelectFolder(null) }
                            )
                            folders.forEach { folder ->
                                ChoicePill(
                                    text = folder.name,
                                    selected = folderId == folder.id,
                                    accent = accentFor("blue"),
                                    onClick = { onSelectFolder(folder.id) }
                                )
                            }
                        }
                    }
                }
                item {
                    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Text(text = "纸张", style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold))
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            noteToneOptions().forEach { (seed, label) ->
                                ChoicePill(
                                    text = label,
                                    selected = accentSeed == seed,
                                    accent = accentFor(seed),
                                    onClick = { onSelectTone(seed) }
                                )
                            }
                        }
                    }
                }
                item {
                    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Text(text = "快速开始", style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold))
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            noteWritingTemplates().forEach { template ->
                                NoteActionChip(
                                    text = template.label,
                                    icon = template.icon,
                                    accent = accentFor(template.accentSeed),
                                    onClick = { onApplyTemplate(template) }
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

private tailrec fun Context.noteProtectionActivity(): Activity? = when (this) {
    is Activity -> this
    is ContextWrapper -> baseContext.noteProtectionActivity()
    else -> null
}

@Composable
internal fun EncryptedNoteSecureWindowEffect(enabled: Boolean) {
    val context = androidx.compose.ui.platform.LocalContext.current
    DisposableEffect(context, enabled) {
        val window = context.noteProtectionActivity()?.window
        val wasSecure = window?.attributes?.flags?.and(WindowManager.LayoutParams.FLAG_SECURE) != 0
        if (enabled && window != null && !wasSecure) {
            window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        }
        onDispose {
            if (enabled && window != null && !wasSecure) {
                window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
            }
        }
    }
}

@Composable
internal fun NotePasswordDialog(
    title: String,
    description: String,
    confirmPassword: Boolean,
    busy: Boolean,
    errorMessage: String,
    confirmLabel: String,
    onDismiss: () -> Unit,
    onConfirm: (String) -> Unit
) {
    var password by remember { mutableStateOf("") }
    var repeatedPassword by remember { mutableStateOf("") }
    val localError = when {
        confirmPassword && repeatedPassword.isNotEmpty() && password != repeatedPassword -> "两次输入的密码不一致"
        confirmPassword && password.isNotEmpty() &&
            password.codePointCount(0, password.length) < 8 -> "密码至少 8 位"
        else -> ""
    }
    Dialog(onDismissRequest = { if (!busy) onDismiss() }) {
        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .padding(20.dp),
            shape = RoundedCornerShape(28.dp),
            color = MaterialTheme.colorScheme.background
        ) {
            Column(
                modifier = Modifier.padding(20.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp)
            ) {
                Text(title, style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.SemiBold))
                Text(
                    description,
                    style = MaterialTheme.typography.bodyMedium.copy(
                        color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.68f)
                    )
                )
                OutlinedTextField(
                    value = password,
                    onValueChange = { if (it.length <= 128) password = it },
                    modifier = Modifier.fillMaxWidth(),
                    enabled = !busy,
                    singleLine = true,
                    label = { Text(if (confirmPassword) "设置密码" else "密码") },
                    visualTransformation = PasswordVisualTransformation()
                )
                if (confirmPassword) {
                    OutlinedTextField(
                        value = repeatedPassword,
                        onValueChange = { if (it.length <= 128) repeatedPassword = it },
                        modifier = Modifier.fillMaxWidth(),
                        enabled = !busy,
                        singleLine = true,
                        label = { Text("再次输入密码") },
                        visualTransformation = PasswordVisualTransformation()
                    )
                }
                val visibleError = errorMessage.ifBlank { localError }
                if (visibleError.isNotBlank()) {
                    Text(
                        visibleError,
                        style = MaterialTheme.typography.bodySmall.copy(color = MaterialTheme.colorScheme.error)
                    )
                }
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    PhysicalButton(
                        label = "取消",
                        icon = Icons.AutoMirrored.Rounded.ArrowBack,
                        accent = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.7f),
                        filled = false,
                        enabled = !busy,
                        modifier = Modifier.weight(1f),
                        onClick = onDismiss
                    )
                    PhysicalButton(
                        label = if (busy) "处理中" else confirmLabel,
                        icon = Icons.Rounded.Lock,
                        accent = notesAccentColor,
                        filled = true,
                        enabled = !busy && password.isNotBlank() &&
                            (!confirmPassword || (
                                password.codePointCount(0, password.length) >= 8 &&
                                    password == repeatedPassword
                            )),
                        modifier = Modifier.weight(1f),
                        onClick = { onConfirm(password) }
                    )
                }
            }
        }
    }
}

@Composable
internal fun NoteProtectionSettingsDialog(
    busy: Boolean,
    onDismiss: () -> Unit,
    onLock: () -> Unit,
    onChangePassword: () -> Unit,
    onDisableEncryption: () -> Unit
) {
    Dialog(onDismissRequest = { if (!busy) onDismiss() }) {
        Surface(
            modifier = Modifier.fillMaxWidth().padding(20.dp),
            shape = RoundedCornerShape(28.dp),
            color = MaterialTheme.colorScheme.background
        ) {
            Column(modifier = Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(14.dp)) {
                Text("加密设置", style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.SemiBold))
                Text(
                    "标题、正文、富文本和版本记录会以密文保存。密码不会保存，也无法找回。",
                    style = MaterialTheme.typography.bodyMedium.copy(
                        color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.68f)
                    )
                )
                PhysicalButton(label = "立即锁定", icon = Icons.Rounded.Lock, accent = notesAccentColor, filled = false, enabled = !busy, onClick = onLock)
                PhysicalButton(label = "修改密码", icon = Icons.Rounded.LockOpen, accent = accentFor("blue"), filled = false, enabled = !busy, onClick = onChangePassword)
                PhysicalButton(label = "取消加密", icon = Icons.Rounded.LockOpen, accent = MaterialTheme.colorScheme.error, filled = false, enabled = !busy, onClick = onDisableEncryption)
                PhysicalButton(label = "关闭", icon = Icons.AutoMirrored.Rounded.ArrowBack, accent = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.72f), filled = false, enabled = !busy, onClick = onDismiss)
            }
        }
    }
}

@Composable
internal fun DisableNoteEncryptionDialog(
    busy: Boolean,
    errorMessage: String,
    onDismiss: () -> Unit,
    onConfirm: () -> Unit
) {
    Dialog(onDismissRequest = { if (!busy) onDismiss() }) {
        Surface(
            modifier = Modifier.fillMaxWidth().padding(20.dp),
            shape = RoundedCornerShape(28.dp),
            color = MaterialTheme.colorScheme.background
        ) {
            Column(modifier = Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(14.dp)) {
                Text("取消加密", style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.SemiBold))
                Text("取消后，内容会恢复为普通明文便签。", style = MaterialTheme.typography.bodyMedium)
                if (errorMessage.isNotBlank()) {
                    Text(errorMessage, style = MaterialTheme.typography.bodySmall.copy(color = MaterialTheme.colorScheme.error))
                }
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    PhysicalButton(label = "返回", icon = Icons.AutoMirrored.Rounded.ArrowBack, accent = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.72f), filled = false, modifier = Modifier.weight(1f), enabled = !busy, onClick = onDismiss)
                    PhysicalButton(label = if (busy) "处理中" else "确认取消", icon = Icons.Rounded.LockOpen, accent = MaterialTheme.colorScheme.error, filled = true, modifier = Modifier.weight(1f), enabled = !busy, onClick = onConfirm)
                }
            }
        }
    }
}

@Composable
private fun NoteMoreActionsDialog(
    richTextEnabled: Boolean,
    canRunBusyAction: Boolean,
    hasRevisions: Boolean,
    encrypted: Boolean,
    onDismiss: () -> Unit,
    onToggleRichText: () -> Unit,
    onPaperSettings: () -> Unit,
    onTranscribe: () -> Unit,
    onOrderedList: () -> Unit,
    onManageEncryption: () -> Unit,
    onShare: () -> Unit,
    onCaptureRevision: () -> Unit,
    onShowRevisions: () -> Unit,
    onDelete: () -> Unit
) {
    Dialog(onDismissRequest = onDismiss) {
        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(max = 720.dp)
                .windowInsetsPadding(WindowInsets.safeDrawing)
                .padding(20.dp),
            shape = RoundedCornerShape(28.dp),
            color = MaterialTheme.colorScheme.background
        ) {
            LazyColumn(
                contentPadding = PaddingValues(20.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp)
            ) {
                item {
                    Text(text = "更多", style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.SemiBold))
                }
                item {
                    PhysicalButton(
                        label = if (richTextEnabled) "切到文本" else "切到富文本",
                        icon = Icons.Rounded.TextFields,
                        accent = accentFor("red"),
                        filled = false,
                        onClick = onToggleRichText
                    )
                }
                item {
                    PhysicalButton(
                        label = "纸张与分类",
                        icon = Icons.Rounded.Title,
                        accent = accentFor("amber"),
                        filled = false,
                        onClick = onPaperSettings
                    )
                }
                item {
                    PhysicalButton(
                        label = "转写",
                        icon = Icons.Rounded.TextFields,
                        accent = accentFor("blue"),
                        filled = false,
                        enabled = canRunBusyAction,
                        onClick = onTranscribe
                    )
                }
                item {
                    PhysicalButton(
                        label = "编号",
                        icon = Icons.Rounded.Title,
                        accent = accentFor("blue"),
                        filled = false,
                        onClick = onOrderedList
                    )
                }
                item {
                    PhysicalButton(
                        label = if (encrypted) "加密设置" else "加密",
                        icon = Icons.Rounded.Lock,
                        accent = notesAccentColor,
                        filled = false,
                        onClick = onManageEncryption
                    )
                }
                item {
                    PhysicalButton(
                        label = "分享",
                        icon = Icons.Rounded.Share,
                        accent = accentFor("blue"),
                        filled = false,
                        onClick = onShare
                    )
                }
                item {
                    PhysicalButton(
                        label = "保存恢复点",
                        icon = Icons.Rounded.Save,
                        accent = accentFor("amber"),
                        filled = false,
                        onClick = onCaptureRevision
                    )
                }
                item {
                    PhysicalButton(
                        label = "恢复记录",
                        icon = Icons.Rounded.History,
                        accent = accentFor("amber"),
                        filled = false,
                        enabled = hasRevisions,
                        onClick = onShowRevisions
                    )
                }
                item {
                    PhysicalButton(
                        label = "删除便签",
                        icon = Icons.Rounded.DeleteForever,
                        accent = MaterialTheme.colorScheme.primary,
                        filled = false,
                        onClick = onDelete
                    )
                }
                item {
                    PhysicalButton(
                        label = "关闭",
                        icon = Icons.AutoMirrored.Rounded.ArrowBack,
                        accent = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.72f),
                        filled = false,
                        onClick = onDismiss
                    )
                }
            }
        }
    }
}

@Composable
private fun NoteShareDialog(
    onDismiss: () -> Unit,
    onCopy: () -> Unit,
    onShareText: () -> Unit,
    onShareImage: () -> Unit,
    onShareHtml: () -> Unit
) {
    Dialog(onDismissRequest = onDismiss) {
        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .padding(20.dp),
            shape = RoundedCornerShape(28.dp),
            color = MaterialTheme.colorScheme.background
        ) {
            Column(
                modifier = Modifier.padding(20.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp)
            ) {
                Text(text = "分享便签", style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.SemiBold))
                PhysicalButton(label = "复制内容", icon = Icons.Rounded.ContentCopy, accent = accentFor("blue"), filled = false, onClick = onCopy)
                PhysicalButton(label = "分享文字", icon = Icons.Rounded.Share, accent = accentFor("blue"), filled = false, onClick = onShareText)
                PhysicalButton(label = "分享长图", icon = Icons.Rounded.Collections, accent = accentFor("teal"), filled = false, onClick = onShareImage)
                PhysicalButton(label = "分享网页", icon = Icons.Rounded.Link, accent = accentFor("teal"), filled = false, onClick = onShareHtml)
                PhysicalButton(
                    label = "关闭",
                    icon = Icons.AutoMirrored.Rounded.ArrowBack,
                    accent = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.72f),
                    filled = false,
                    onClick = onDismiss
                )
            }
        }
    }
}

@Composable
private fun NoteRevisionHistoryDialog(
    revisions: List<NoteRevisionSnapshot>,
    onDismiss: () -> Unit,
    onRestore: (NoteRevisionSnapshot) -> Unit
) {
    Dialog(onDismissRequest = onDismiss) {
        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .padding(20.dp),
            shape = RoundedCornerShape(28.dp),
            color = MaterialTheme.colorScheme.background
        ) {
            Column(
                modifier = Modifier.padding(20.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Column(
                        modifier = Modifier.weight(1f),
                        verticalArrangement = Arrangement.spacedBy(4.dp)
                    ) {
                        Text(
                            text = "恢复记录",
                            style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.SemiBold)
                        )
                        Text(
                            text = if (revisions.isEmpty()) "还没有恢复记录。" else "这些记录只用于误操作恢复，不属于便签版本。",
                            style = MaterialTheme.typography.bodySmall.copy(
                                color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.62f)
                            )
                        )
                    }
                    CapsuleAction(text = "关闭", icon = Icons.AutoMirrored.Rounded.ArrowBack, onClick = onDismiss)
                }

                if (revisions.isEmpty()) {
                    Text(
                        text = "当前便签还没有恢复记录。",
                        style = MaterialTheme.typography.bodyMedium
                    )
                } else {
                    LazyColumn(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        items(revisions, key = NoteRevisionSnapshot::id) { revision ->
                            SmartisanCardSurface(
                                accent = accentFor(revision.accentSeed),
                                shape = RoundedCornerShape(24.dp),
                                modifier = Modifier.fillMaxWidth(),
                                shadowElevation = 4.dp
                            ) {
                                Column(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(18.dp),
                                    verticalArrangement = Arrangement.spacedBy(10.dp)
                                ) {
                                    Text(
                                        text = revision.title.ifBlank { "未命名版本" },
                                        style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold)
                                    )
                                    Text(
                                        text = safeFormat(dateTimeFormatter, revision.capturedAtEpochMillis, "--"),
                                        style = MaterialTheme.typography.bodySmall.copy(
                                            color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.62f)
                                        )
                                    )
                                    Text(
                                        text = revision.document
                                            .toStorageContent()
                                            .lineSequence()
                                            .map(String::trim)
                                            .firstOrNull(String::isNotBlank)
                                            .orEmpty()
                                            .ifBlank { "该版本没有正文预览。" },
                                        maxLines = 3,
                                        overflow = TextOverflow.Ellipsis,
                                        style = MaterialTheme.typography.bodyMedium
                                    )
                                    PhysicalButton(
                                        label = "恢复到这个版本",
                                        icon = Icons.Rounded.History,
                                        accent = accentFor("amber"),
                                        filled = false,
                                        onClick = { onRestore(revision) }
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

private data class NoteWritingTemplate(
    val label: String,
    val suggestedTitle: String,
    val body: String,
    val accentSeed: String,
    val icon: androidx.compose.ui.graphics.vector.ImageVector
)

private fun noteWritingTemplates(): List<NoteWritingTemplate> {
    return listOf(
        NoteWritingTemplate(
            label = "闪念",
            suggestedTitle = "闪念",
            body = "一句话结论\n\n为什么现在值得记下它\n\n下一步要做什么",
            accentSeed = "amber",
            icon = Icons.Rounded.TextFields
        ),
        NoteWritingTemplate(
            label = "待办",
            suggestedTitle = "待办清单",
            body = "- [ ] 第一件事\n- [ ] 第二件事\n- [ ] 第三件事",
            accentSeed = "green",
            icon = Icons.Rounded.CheckBox
        ),
        NoteWritingTemplate(
            label = "会议",
            suggestedTitle = "会议纪要",
            body = "## 结论\n\n## 关键信息\n- \n\n## 待办\n- [ ] ",
            accentSeed = "blue",
            icon = Icons.Rounded.Title
        ),
        NoteWritingTemplate(
            label = "复盘",
            suggestedTitle = "今日复盘",
            body = "## 做对了什么\n- \n\n## 要修什么\n- \n\n## 下一步\n- [ ] ",
            accentSeed = "red",
            icon = Icons.Rounded.History
        )
    )
}

private fun mergeNoteTemplateBody(current: String, template: String): String {
    val normalizedCurrent = current.replace("\r\n", "\n").trimEnd()
    val normalizedTemplate = template.replace("\r\n", "\n").trim()
    return when {
        normalizedTemplate.isBlank() -> normalizedCurrent
        normalizedCurrent.isBlank() -> normalizedTemplate
        normalizedCurrent.contains(normalizedTemplate) -> normalizedCurrent
        else -> "$normalizedCurrent\n\n$normalizedTemplate"
    }
}

private fun appendSmartisanRichTextBody(currentHtml: String, appendedHtml: String): String {
    val normalizedCurrent = currentHtml.trim()
    val normalizedAppend = appendedHtml.trim()
    return when {
        normalizedAppend.isBlank() -> normalizedCurrent
        normalizedCurrent.isBlank() -> normalizedAppend
        else -> "$normalizedCurrent<p><br/></p>$normalizedAppend"
    }
}

private fun buildNoteSections(notes: List<NoteEntry>, now: Long): List<NoteDaySection> {
    if (notes.isEmpty()) return emptyList()
    val zoneId = ZoneId.systemDefault()
    val today = Instant.ofEpochMilli(now).atZone(zoneId).toLocalDate()
    return notes.groupBy { Instant.ofEpochMilli(it.updatedAtEpochMillis).atZone(zoneId).toLocalDate() }
        .toList()
        .sortedByDescending { it.first }
        .map { (date, grouped) ->
            NoteDaySection(
                key = "day-${date.toEpochDay()}",
                label = sectionLabel(date, today),
                notes = grouped
            )
        }
}

private fun sectionLabel(date: LocalDate, today: LocalDate): String {
    return when (date) {
        today -> "今天"
        today.minusDays(1) -> "昨天"
        else -> "${date.monthValue}月${date.dayOfMonth}日"
    }
}

private fun looksLikeSmartisanMarkdown(text: String): Boolean {
    return text.lineSequence().any { line ->
        val trimmed = line.trim()
        trimmed.startsWith("# ") ||
            trimmed.startsWith("> ") ||
            trimmed.startsWith("- [ ] ") ||
            trimmed.startsWith("- [x] ", ignoreCase = true) ||
            trimmed.startsWith("- ") ||
            trimmed.matches(Regex("^\\d+\\.\\s+.*$")) ||
            (trimmed.startsWith("[") && trimmed.endsWith("]") && trimmed.length > 2) ||
            trimmed.contains("**") ||
            trimmed.contains("__")
    }
}

private fun NoteEntry.toSmartisanDraft(): SmartisanNoteDraft {
    val resolved = resolvedDocument()
    val editableDocument = resolved.copy(
        blocks = resolved.blocks.filter { block -> block.type == NoteBlockType.TEXT }
    )
    val richBodyHtml = editableDocument.blocks.firstOrNull()?.text.orEmpty()
    val fullBody = editableDocument.plainText(preserveStructure = true)
    val trimmedBody = if (title.trim().isBlank() && !editableDocument.richTextEnabled) {
        editableDocument.withoutLeadingMeaningfulTextLine().plainText(preserveStructure = true)
    } else {
        fullBody
    }
    val plainBody = if (resolved.richTextEnabled) {
        resolved.richTextPlainText.ifBlank { fullBody }
    } else if (title.isNotBlank()) {
        fullBody
    } else {
        trimmedBody
    }
    val draftTitle = when {
        title.isNotBlank() -> title
        trimmedBody != fullBody && !isBlankDraft() -> displayTitle()
        else -> ""
    }
    return SmartisanNoteDraft(
        title = draftTitle,
        plainBody = plainBody,
        richBodyHtml = richBodyHtml,
        richTextEnabled = resolved.richTextEnabled
    )
}

internal fun NoteEntry.toSmartisanDraftNote(
    title: String,
    plainBody: String,
    richBodyHtml: String,
    richTextEnabled: Boolean,
    accentSeed: String,
    folderId: String?,
    pinned: Boolean,
    attachments: List<NoteAttachment> = this.attachments,
    now: Long = System.currentTimeMillis()
): NoteEntry {
    val normalizedBody = plainBody.replace("\r\n", "\n").trimEnd()
    val normalizedRichHtml = if (richTextEnabled && normalizedBody.isNotBlank()) {
        richBodyHtml.trim()
    } else {
        ""
    }
    val currentDraft = toSmartisanDraft()
    val unchanged = currentDraft.title.trim() == title.trim() &&
        currentDraft.plainBody.replace("\r\n", "\n").trimEnd() == normalizedBody &&
        currentDraft.richTextEnabled == richTextEnabled &&
        (!richTextEnabled || currentDraft.richBodyHtml.trim() == normalizedRichHtml) &&
        this.accentSeed == accentSeed &&
        this.folderId == folderId &&
        this.pinned == pinned &&
        this.attachments == attachments
    if (unchanged) {
        // A read-only visit must preserve block identities and updatedAt so it
        // cannot reorder this note on the collection page.
        return this
    }
    val inlineAttachmentIds = if (richTextEnabled) {
        richTextAttachmentIds(normalizedRichHtml).toSet()
    } else {
        emptySet()
    }
    val existingTextBlockId = document.blocks
        .firstOrNull { block -> block.type == NoteBlockType.TEXT }
        ?.id
        ?.takeIf(String::isNotBlank)
        ?: "$id:editor:text"
    val blocks = buildList {
        if (normalizedBody.isNotBlank() || normalizedRichHtml.isNotBlank()) {
            add(
                NoteBlock(
                    id = existingTextBlockId,
                    type = NoteBlockType.TEXT,
                    text = if (richTextEnabled) normalizedRichHtml else normalizedBody
                )
            )
        }
        attachments.forEach { attachment ->
            if (attachment.id !in inlineAttachmentIds) {
                val imageBlockId = document.blocks.firstOrNull { block ->
                    block.type == NoteBlockType.IMAGE && block.attachmentId == attachment.id
                }?.id?.takeIf(String::isNotBlank) ?: "$id:editor:image:${attachment.id}"
                add(
                    NoteBlock(
                        id = imageBlockId,
                        type = NoteBlockType.IMAGE,
                        attachmentId = attachment.id,
                        caption = attachment.displayName
                    )
                )
            }
        }
    }
    val document = NoteDocument(
        markdownEnabled = !richTextEnabled && (resolvedDocument().markdownEnabled || looksLikeSmartisanMarkdown(normalizedBody)),
        richTextEnabled = richTextEnabled,
        richTextPlainText = normalizedBody,
        blocks = blocks
    )
    return copy(
        title = title.trim(),
        content = document.toStorageContent(),
        document = document,
        accentSeed = accentSeed,
        folderId = folderId,
        pinned = pinned,
        attachments = attachments,
        updatedAtEpochMillis = now
    ).repairVersionStack()
}

private val SMARTISAN_BOLD_ASTERISK_REGEX = Regex("""\*\*(.+?)\*\*""")
private val SMARTISAN_BOLD_UNDERSCORE_REGEX = Regex("""__(.+?)__""")
private val SMARTISAN_STRIKE_REGEX = Regex("""~~(.+?)~~""")
private val SMARTISAN_ORDERED_ITEM_REGEX = Regex("""^\d+\.\s+(.*)$""")

internal fun buildSmartisanRichTextBody(content: String, markdownEnabled: Boolean): String {
    return NativeOptimizerBridge.renderRichTextBody(content, markdownEnabled)
        ?: fallbackSmartisanRichTextBody(content, markdownEnabled)
}

private fun fallbackSmartisanRichTextBody(content: String, markdownEnabled: Boolean): String {
    if (content.trim().isEmpty()) {
        return ""
    }
    return if (markdownEnabled) {
        fallbackSmartisanMarkdownBody(content)
    } else {
        fallbackSmartisanPlainTextBody(content)
    }
}

private fun fallbackSmartisanPlainTextBody(content: String): String {
    return content.replace("\r\n", "\n")
        .lines()
        .joinToString("") { line ->
            if (line.isBlank()) {
                "<p><br/></p>"
            } else {
                "<p>${escapeSmartisanRichText(line.trim())}</p>"
            }
        }
}

private fun fallbackSmartisanMarkdownBody(content: String): String {
    val lines = content.replace("\r\n", "\n").lines()
    val builder = StringBuilder()
    var index = 0
    while (index < lines.size) {
        val trimmed = lines[index].trim()
        when {
            trimmed.isEmpty() -> index += 1
            isSmartisanCenteredMarkdownLine(trimmed) -> {
                val centered = trimmed.substring(1, trimmed.length - 1).trim()
                builder.append("<div class=\"note-center\">")
                builder.append(renderSmartisanMarkdownBlock(centered))
                builder.append("</div>")
                index += 1
            }
            trimmed.startsWith("- [ ] ") || trimmed.startsWith("- [x] ", ignoreCase = true) -> {
                builder.append("<ul data-note-todo=\"true\">")
                while (index < lines.size) {
                    val item = lines[index].trim()
                    val done = item.startsWith("- [x] ", ignoreCase = true)
                    if (!item.startsWith("- [ ] ") && !done) {
                        break
                    }
                    val payload = if (done) {
                        item.substring("- [x] ".length)
                    } else {
                        item.removePrefix("- [ ] ")
                    }
                    builder.append("<li data-done=\"")
                    builder.append(done)
                    builder.append("\">")
                    builder.append(renderSmartisanMarkdownInline(payload.trim()))
                    builder.append("</li>")
                    index += 1
                }
                builder.append("</ul>")
            }
            trimmed.startsWith("- ") -> {
                builder.append("<ul>")
                while (index < lines.size) {
                    val item = lines[index].trim()
                    if (!item.startsWith("- ") || item.startsWith("- [ ] ") || item.startsWith("- [x] ", ignoreCase = true)) {
                        break
                    }
                    builder.append("<li>")
                    builder.append(renderSmartisanMarkdownInline(item.removePrefix("- ").trim()))
                    builder.append("</li>")
                    index += 1
                }
                builder.append("</ul>")
            }
            SMARTISAN_ORDERED_ITEM_REGEX.matches(trimmed) -> {
                builder.append("<ol>")
                while (index < lines.size) {
                    val item = lines[index].trim()
                    val match = SMARTISAN_ORDERED_ITEM_REGEX.matchEntire(item)
                    if (match == null) {
                        break
                    }
                    builder.append("<li>")
                    builder.append(renderSmartisanMarkdownInline(match.groupValues[1].trim()))
                    builder.append("</li>")
                    index += 1
                }
                builder.append("</ol>")
            }
            trimmed.startsWith("> ") -> {
                builder.append("<blockquote>")
                while (index < lines.size) {
                    val item = lines[index].trim()
                    if (!item.startsWith("> ")) {
                        break
                    }
                    builder.append("<p>")
                    builder.append(renderSmartisanMarkdownInline(item.removePrefix("> ").trim()))
                    builder.append("</p>")
                    index += 1
                }
                builder.append("</blockquote>")
            }
            else -> {
                builder.append(renderSmartisanMarkdownBlock(trimmed))
                index += 1
            }
        }
    }
    return builder.toString()
}

private fun renderSmartisanMarkdownBlock(value: String): String {
    val headingLevel = smartisanMarkdownHeadingLevel(value)
    return if (headingLevel > 0) {
        val payload = value.drop(headingLevel).trimStart()
        "<h$headingLevel>${renderSmartisanMarkdownInline(payload)}</h$headingLevel>"
    } else {
        "<p>${renderSmartisanMarkdownInline(value)}</p>"
    }
}

private fun smartisanMarkdownHeadingLevel(value: String): Int {
    val count = value.takeWhile { it == '#' }.length
    return if (count in 1..6 && value.getOrNull(count) == ' ') {
        count
    } else {
        0
    }
}

private fun isSmartisanCenteredMarkdownLine(value: String): Boolean {
    return value.startsWith("[") && value.endsWith("]") && value.length > 2
}

private fun renderSmartisanMarkdownInline(value: String): String {
    var rendered = escapeSmartisanRichText(value)
    rendered = SMARTISAN_STRIKE_REGEX.replace(rendered) { matchResult ->
        "<s>${matchResult.groupValues[1]}</s>"
    }
    rendered = SMARTISAN_BOLD_ASTERISK_REGEX.replace(rendered) { matchResult ->
        "<strong>${matchResult.groupValues[1]}</strong>"
    }
    rendered = SMARTISAN_BOLD_UNDERSCORE_REGEX.replace(rendered) { matchResult ->
        "<strong>${matchResult.groupValues[1]}</strong>"
    }
    return rendered
}

private fun escapeSmartisanRichText(value: String): String {
    return value
        .replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace("\"", "&quot;")
        .replace("'", "&#39;")
}

private fun NoteTextAction.toRichTextEditorCommand(): RichTextEditorCommand {
    return when (this) {
        com.ofairyo.gridtimer.core.NoteTextAction.HEADING -> RichTextEditorCommand.HEADING
        com.ofairyo.gridtimer.core.NoteTextAction.CENTER -> RichTextEditorCommand.CENTER
        com.ofairyo.gridtimer.core.NoteTextAction.BULLET_LIST -> RichTextEditorCommand.BULLET_LIST
        com.ofairyo.gridtimer.core.NoteTextAction.BOLD -> RichTextEditorCommand.BOLD
        com.ofairyo.gridtimer.core.NoteTextAction.QUOTE -> RichTextEditorCommand.QUOTE
        com.ofairyo.gridtimer.core.NoteTextAction.TODO -> RichTextEditorCommand.TODO
    }
}
"####,
    },
    KotlinSource {
        path: "com/ofairyo/gridtimer/ui/SmartisanTheme.kt",
        contents: r####"package com.ofairyo.gridtimer.ui

import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.Surface
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.view.WindowCompat
import com.ofairyo.gridtimer.core.NativeOptimizerBridge
import com.ofairyo.gridtimer.data.ThemeMode

private const val ThemeTokenFieldCount = 37

private val FallbackLightTokens = longArrayOf(
    0L, 0L,
    0xFFFAF9FCL, 0xFF1A1C20L, 0xFFF7F7FAL, 0xFF1A1C20L,
    0xFFE0E3E8L, 0xFF44474FL, 0xFFDAD9DDL, 0xFFFAF9FCL,
    0xFFFFFFFFL, 0xFFF7F7FAL, 0xFFF3F4F7L, 0xFFEAECF1L, 0xFFE0E3E8L,
    0xFF3F608FL, 0xFFFFFFFFL, 0xFFD6E3FFL, 0xFF244875L,
    0xFF526072L, 0xFFFFFFFFL, 0xFFD6E4F7L, 0xFF3B4859L,
    0xFF8A4B08L, 0xFFFFFFFFL, 0xFFFFDDBFL, 0xFF2D1600L,
    0xFF74777FL, 0xFFC4C6D0L,
    0xFFBA1A1AL, 0xFFFFFFFFL, 0xFFFFDAD6L, 0xFF410002L,
    0xFF2F3035L, 0xFFF1F0F4L, 0xFFAFC6FFL, 0x99000000L
)

private val FallbackDarkTokens = longArrayOf(
    1L, 0L,
    0xFF101114L, 0xFFE7E9EDL, 0xFF13151AL, 0xFFE7E9EDL,
    0xFF3A404BL, 0xFFADB3BDL, 0xFF101114L, 0xFF353B46L,
    0xFF0B0C0FL, 0xFF13151AL, 0xFF171A20L, 0xFF252A33L, 0xFF2D333DL,
    0xFFAFC6FFL, 0xFF0B2E5AL, 0xFF244A78L, 0xFFD7E3FFL,
    0xFFA7D5C2L, 0xFF10372AL, 0xFF274E40L, 0xFFC2F1DDL,
    0xFFFFB77DL, 0xFF4B2500L, 0xFF6A3A08L, 0xFFFFDDBFL,
    0xFF747B87L, 0xFF3A404BL,
    0xFFFFB4ABL, 0xFF690005L, 0xFF93000AL, 0xFFFFDAD6L,
    0xFFE7E9EDL, 0xFF2D333DL, 0xFF3F608FL, 0xB3000000L
)

private val FallbackOledTokens = FallbackDarkTokens.copyOf().apply {
    this[1] = 1L
    this[2] = 0xFF000000L
    this[4] = 0xFF000000L
    this[8] = 0xFF000000L
    this[10] = 0xFF000000L
    this[11] = 0xFF08090BL
    this[12] = 0xFF0D0F12L
    this[13] = 0xFF111419L
    this[14] = 0xFF1B1F25L
    this[9] = 0xFF242A32L
}

private fun ThemeMode.nativeCode(): Int = when (this) {
    ThemeMode.SYSTEM -> 0
    ThemeMode.LIGHT -> 1
    ThemeMode.DARK -> 2
    ThemeMode.OLED -> 3
}

private fun fallbackThemeTokens(preference: ThemeMode, systemIsDark: Boolean): LongArray =
    when (preference) {
        ThemeMode.LIGHT -> FallbackLightTokens
        ThemeMode.DARK -> FallbackDarkTokens
        ThemeMode.OLED -> FallbackOledTokens
        ThemeMode.SYSTEM -> if (systemIsDark) FallbackDarkTokens else FallbackLightTokens
    }

private fun Long.asComposeColor(): Color = Color(this)

private fun LongArray.toColorScheme(): ColorScheme {
    require(size == ThemeTokenFieldCount)
    fun colorAt(index: Int): Color = this[index].asComposeColor()
    return if (this[0] == 1L) {
        darkColorScheme(
            primary = colorAt(15),
            onPrimary = colorAt(16),
            primaryContainer = colorAt(17),
            onPrimaryContainer = colorAt(18),
            inversePrimary = colorAt(35),
            secondary = colorAt(19),
            onSecondary = colorAt(20),
            secondaryContainer = colorAt(21),
            onSecondaryContainer = colorAt(22),
            tertiary = colorAt(23),
            onTertiary = colorAt(24),
            tertiaryContainer = colorAt(25),
            onTertiaryContainer = colorAt(26),
            background = colorAt(2),
            onBackground = colorAt(3),
            surface = colorAt(4),
            onSurface = colorAt(5),
            surfaceVariant = colorAt(6),
            onSurfaceVariant = colorAt(7),
            surfaceTint = Color.Transparent,
            inverseSurface = colorAt(33),
            inverseOnSurface = colorAt(34),
            error = colorAt(29),
            onError = colorAt(30),
            errorContainer = colorAt(31),
            onErrorContainer = colorAt(32),
            outline = colorAt(27),
            outlineVariant = colorAt(28),
            scrim = colorAt(36),
            surfaceBright = colorAt(9),
            surfaceDim = colorAt(8),
            surfaceContainer = colorAt(12),
            surfaceContainerHigh = colorAt(13),
            surfaceContainerHighest = colorAt(14),
            surfaceContainerLow = colorAt(11),
            surfaceContainerLowest = colorAt(10)
        )
    } else {
        lightColorScheme(
            primary = colorAt(15),
            onPrimary = colorAt(16),
            primaryContainer = colorAt(17),
            onPrimaryContainer = colorAt(18),
            inversePrimary = colorAt(35),
            secondary = colorAt(19),
            onSecondary = colorAt(20),
            secondaryContainer = colorAt(21),
            onSecondaryContainer = colorAt(22),
            tertiary = colorAt(23),
            onTertiary = colorAt(24),
            tertiaryContainer = colorAt(25),
            onTertiaryContainer = colorAt(26),
            background = colorAt(2),
            onBackground = colorAt(3),
            surface = colorAt(4),
            onSurface = colorAt(5),
            surfaceVariant = colorAt(6),
            onSurfaceVariant = colorAt(7),
            surfaceTint = Color.Transparent,
            inverseSurface = colorAt(33),
            inverseOnSurface = colorAt(34),
            error = colorAt(29),
            onError = colorAt(30),
            errorContainer = colorAt(31),
            onErrorContainer = colorAt(32),
            outline = colorAt(27),
            outlineVariant = colorAt(28),
            scrim = colorAt(36),
            surfaceBright = colorAt(9),
            surfaceDim = colorAt(8),
            surfaceContainer = colorAt(12),
            surfaceContainerHigh = colorAt(13),
            surfaceContainerHighest = colorAt(14),
            surfaceContainerLow = colorAt(11),
            surfaceContainerLowest = colorAt(10)
        )
    }
}

val LocalOledTheme = staticCompositionLocalOf { false }

val ColorScheme.panel: Color
    get() = surfaceContainer

val ColorScheme.panelSecondary: Color
    get() = surfaceContainerHigh

val ColorScheme.panelTertiary: Color
    get() = surfaceContainerLow

val ColorScheme.glassStroke: Color
    get() = outline.copy(alpha = if (isLight(this)) 0.34f else 0.72f)

val ColorScheme.chrome: Color
    get() = surfaceContainerHighest

val ColorScheme.topHighlight: Color
    get() = onSurface.copy(alpha = if (isLight(this)) 0.18f else 0.09f)

val ColorScheme.depthShadow: Color
    get() = Color.Black.copy(alpha = if (isLight(this)) 0.14f else 0.64f)

val ColorScheme.focusGlow: Color
    get() = secondary.copy(alpha = if (isLight(this)) 0.18f else 0.24f)

val ColorScheme.scrimColor: Color
    get() = scrim

private fun isLight(colorScheme: ColorScheme): Boolean = colorScheme.background.red > 0.5f

private val SmartisanTypography = Typography(
    displaySmall = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.Bold,
        fontSize = 38.sp,
        lineHeight = 42.sp,
        letterSpacing = 1.1.sp
    ),
    headlineSmall = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.Bold,
        fontSize = 27.sp,
        lineHeight = 33.sp,
        letterSpacing = 0.8.sp
    ),
    titleLarge = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.SemiBold,
        fontSize = 22.sp,
        lineHeight = 28.sp
    ),
    titleMedium = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.SemiBold,
        fontSize = 18.sp,
        lineHeight = 24.sp
    ),
    titleSmall = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.SemiBold,
        fontSize = 15.sp,
        lineHeight = 21.sp
    ),
    bodyLarge = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontSize = 16.sp,
        lineHeight = 28.sp
    ),
    bodyMedium = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontSize = 15.sp,
        lineHeight = 26.sp
    ),
    bodySmall = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontSize = 13.sp,
        lineHeight = 22.sp
    ),
    labelLarge = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.Medium,
        fontSize = 14.sp,
        lineHeight = 19.sp,
        letterSpacing = 0.4.sp
    ),
    labelMedium = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.Medium,
        fontSize = 12.sp,
        lineHeight = 16.sp,
        letterSpacing = 0.3.sp
    )
)

private val SmartisanShapes = Shapes(
    extraSmall = RoundedCornerShape(8.dp),
    small = RoundedCornerShape(10.dp),
    medium = RoundedCornerShape(14.dp),
    large = RoundedCornerShape(20.dp),
    extraLarge = RoundedCornerShape(28.dp)
)

@Composable
fun SmartisanTheme(
    preference: ThemeMode,
    systemIsDark: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit
) {
    val tokenValues = remember(preference, systemIsDark) {
        NativeOptimizerBridge.resolveThemeTokens(
            preferenceCode = preference.nativeCode(),
            systemIsDark = systemIsDark
        ) ?: fallbackThemeTokens(preference, systemIsDark)
    }
    val colorScheme = remember(tokenValues) { tokenValues.toColorScheme() }
    val resolvedDark = tokenValues[0] == 1L
    val resolvedOled = tokenValues[1] == 1L
    val view = LocalView.current
    if (!view.isInEditMode) {
        SideEffect {
            view.context.findActivity()?.window?.let { window ->
                runCatching {
                    window.statusBarColor = Color.Transparent.toArgb()
                    window.navigationBarColor = Color.Transparent.toArgb()
                    val controller = WindowCompat.getInsetsController(window, view)
                    controller.isAppearanceLightStatusBars = !resolvedDark
                    controller.isAppearanceLightNavigationBars = !resolvedDark
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                        window.isNavigationBarContrastEnforced = false
                    }
                }
            }
        }
    }

    MaterialTheme(
        colorScheme = colorScheme,
        typography = SmartisanTypography,
        shapes = SmartisanShapes
    ) {
        CompositionLocalProvider(LocalOledTheme provides resolvedOled) {
            Surface(
                modifier = Modifier.fillMaxSize(),
                color = colorScheme.background,
                contentColor = colorScheme.onBackground,
                content = content
            )
        }
    }
}

private tailrec fun Context.findActivity(): Activity? = when (this) {
    is Activity -> this
    is ContextWrapper -> baseContext.findActivity()
    else -> null
}
"####,
    },
    KotlinSource {
        path: "com/ofairyo/gridtimer/ui/TimerNotificationEffects.kt",
        contents: r####"package com.ofairyo.gridtimer.ui

import android.Manifest
import android.content.ContextWrapper
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import com.ofairyo.gridtimer.data.TimerSlot
import com.ofairyo.gridtimer.notifications.NativeNotificationBridge
import com.ofairyo.gridtimer.notifications.TimerLiveUpdateNotifier
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

private const val TIMER_LIVE_UPDATE_REFRESH_INTERVAL_MILLIS = 15_000L

@Composable
internal fun TimerNotificationEffects(slots: List<TimerSlot>) {
    val context = LocalContext.current
    val appContext = remember(context) { context.applicationContext }
    val activity = remember(context) { context.findActivity() }
    var hasRequestedNotificationPermission by rememberSaveable { mutableStateOf(false) }
    val notificationPermissionLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.RequestPermission()
    ) { granted ->
        hasRequestedNotificationPermission = !granted
    }
    var appInForeground by remember(activity) {
        mutableStateOf(activity?.lifecycle?.currentState?.isAtLeast(Lifecycle.State.STARTED) ?: true)
    }
    val notificationSyncScope = rememberCoroutineScope()
    val runningSlots = remember(slots) {
        slots
            .filter { it.runningSinceEpochMillis != null }
            .sortedBy { it.id }
    }
    val runtimeNotificationPermissionGranted = context.hasNotificationRuntimePermission()
    val latestRunningSlots by rememberUpdatedState(runningSlots)
    val latestContext by rememberUpdatedState(context)

    DisposableEffect(activity, appContext) {
        if (activity == null) {
            onDispose { }
        } else {
            val observer = LifecycleEventObserver { _, event ->
                when (event) {
                    Lifecycle.Event.ON_START,
                    Lifecycle.Event.ON_RESUME -> {
                        appInForeground = true
                        notificationSyncScope.launch(Dispatchers.IO) {
                            syncTimerLiveUpdateNow(
                                context = latestContext,
                                appContext = appContext,
                                runningSlots = latestRunningSlots
                            )
                        }
                    }

                    Lifecycle.Event.ON_STOP -> {
                        appInForeground = false
                        notificationSyncScope.launch(Dispatchers.IO) {
                            syncTimerLiveUpdateNow(
                                context = latestContext,
                                appContext = appContext,
                                runningSlots = latestRunningSlots
                            )
                        }
                    }
                    else -> Unit
                }
            }
            activity.lifecycle.addObserver(observer)
            onDispose {
                activity.lifecycle.removeObserver(observer)
            }
        }
    }

    LaunchedEffect(runtimeNotificationPermissionGranted, runningSlots, appInForeground, activity) {
        if (
            activity != null &&
            shouldRequestTimerNotificationPermission(
                notificationRuntimePermissionGranted = runtimeNotificationPermissionGranted,
                hasRunningSlots = runningSlots.isNotEmpty(),
                appInForeground = appInForeground,
                runtimePermissionRequired = Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU
            ) &&
            !hasRequestedNotificationPermission
        ) {
            hasRequestedNotificationPermission = true
            notificationPermissionLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
        }
    }

    LaunchedEffect(runningSlots, context, appInForeground, runtimeNotificationPermissionGranted) {
        withContext(Dispatchers.IO) {
            syncTimerLiveUpdateNow(
                context = context,
                appContext = appContext,
                runningSlots = runningSlots
            )
        }
    }

    LaunchedEffect(runningSlots, context, runtimeNotificationPermissionGranted) {
        if (!shouldRunTimerLiveUpdateRefresh(runtimeNotificationPermissionGranted, runningSlots.isNotEmpty())) {
            return@LaunchedEffect
        }

        while (true) {
            delay(TIMER_LIVE_UPDATE_REFRESH_INTERVAL_MILLIS)
            withContext(Dispatchers.IO) {
                syncTimerLiveUpdateNow(
                    context = context,
                    appContext = appContext,
                    runningSlots = runningSlots
                )
            }
        }
    }
}

private fun syncTimerLiveUpdateNow(
    context: Context,
    appContext: Context,
    runningSlots: List<TimerSlot>
) {
    TimerLiveUpdateNotifier.refreshChannelMetadata(appContext)
    val notificationsGranted = runCatching {
        context.canPostTimerNotifications()
    }.getOrDefault(false)
    if (!shouldSyncTimerLiveUpdate(notificationsGranted, runningSlots.isNotEmpty())) {
        TimerLiveUpdateNotifier.cancel(appContext)
    } else {
        runCatching {
            TimerLiveUpdateNotifier.sync(appContext, runningSlots)
        }.getOrElse {
            TimerLiveUpdateNotifier.cancel(appContext)
        }
    }
}

internal fun shouldSyncTimerLiveUpdate(
    notificationsGranted: Boolean,
    hasRunningSlots: Boolean
): Boolean {
    return NativeNotificationBridge.shouldSyncTimerLiveUpdate(
        notificationsGranted = notificationsGranted,
        hasRunningSlots = hasRunningSlots
    ) ?: (notificationsGranted && hasRunningSlots)
}

internal fun shouldRunTimerLiveUpdateRefresh(
    notificationRuntimePermissionGranted: Boolean,
    hasRunningSlots: Boolean
): Boolean {
    return NativeNotificationBridge.shouldRunTimerLiveUpdateRefresh(
        notificationRuntimePermissionGranted = notificationRuntimePermissionGranted,
        hasRunningSlots = hasRunningSlots
    ) ?: (notificationRuntimePermissionGranted && hasRunningSlots)
}

internal fun shouldRequestTimerNotificationPermission(
    notificationRuntimePermissionGranted: Boolean,
    hasRunningSlots: Boolean,
    appInForeground: Boolean,
    runtimePermissionRequired: Boolean
): Boolean {
    return NativeNotificationBridge.shouldRequestTimerNotificationPermission(
        notificationRuntimePermissionGranted = notificationRuntimePermissionGranted,
        hasRunningSlots = hasRunningSlots,
        appInForeground = appInForeground,
        runtimePermissionRequired = runtimePermissionRequired
    ) ?: (runtimePermissionRequired &&
        hasRunningSlots &&
        appInForeground &&
        !notificationRuntimePermissionGranted)
}

private fun Context.canPostTimerNotifications(): Boolean {
    val runtimePermissionGranted = hasNotificationRuntimePermission()

    return runtimePermissionGranted && NotificationManagerCompat.from(applicationContext).areNotificationsEnabled()
}

private fun Context.hasNotificationRuntimePermission(): Boolean {
    return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        ContextCompat.checkSelfPermission(
            this,
            Manifest.permission.POST_NOTIFICATIONS
        ) == PackageManager.PERMISSION_GRANTED
    } else {
        true
    }
}

private tailrec fun Context.findActivity(): ComponentActivity? = when (this) {
    is ComponentActivity -> this
    is ContextWrapper -> baseContext.findActivity()
    else -> null
}
"####,
    },
    KotlinSource {
        path: "com/ofairyo/gridtimer/ui/TimerViewModel.kt",
        contents: r####"package com.ofairyo.gridtimer.ui

import android.app.Application
import android.net.Uri
import android.util.Log
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.ofairyo.gridtimer.core.NativeOptimizerBridge
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.SupervisorJob
import com.ofairyo.gridtimer.data.FinanceProfile
import com.ofairyo.gridtimer.data.preciseAmount
import com.ofairyo.gridtimer.data.parseFinanceMinorDraft
import com.ofairyo.gridtimer.data.formatFinanceMinor
import com.ofairyo.gridtimer.data.FinanceRestoreResult
import com.ofairyo.gridtimer.data.AutomaticAccountSyncTrigger
import com.ofairyo.gridtimer.GridTimerApplication
import com.ofairyo.gridtimer.data.NoteEntry
import com.ofairyo.gridtimer.data.NoteDraftJournalCheckpoint
import com.ofairyo.gridtimer.data.NoteSaveFailure
import com.ofairyo.gridtimer.data.NoteSaveResult
import com.ofairyo.gridtimer.data.NoteAttachment
import com.ofairyo.gridtimer.data.NoteMediaTranscriber
import com.ofairyo.gridtimer.data.NoteMediaTranscriptionResult
import com.ofairyo.gridtimer.data.NoteSortMode
import com.ofairyo.gridtimer.data.ThemeMode
import com.ofairyo.gridtimer.data.TimerRepository
import com.ofairyo.gridtimer.data.createNextProductVersion
import com.ofairyo.gridtimer.data.hasAeadCiphertextRecoveryEnvelope
import com.ofairyo.gridtimer.data.isEncryptionLocked
import com.ofairyo.gridtimer.data.repairVersionStack
import com.ofairyo.gridtimer.data.snapshotForHistory
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.decodeFromString
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import java.util.UUID
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicLong

internal class NoteMutationDrainController(
    private val scope: CoroutineScope,
    private val reportFailure: (Throwable) -> Unit
) {
    private data class QueuedNoteMutation(
        val operation: suspend () -> NoteSaveResult,
        val completion: CompletableDeferred<NoteSaveResult>
    )

    private val queue = Channel<QueuedNoteMutation>(capacity = Channel.BUFFERED)
    private val lifecycleLock = Any()
    private val shutdownRequested = AtomicBoolean(false)
    private val shutdownCompletion = CompletableDeferred<NoteSaveResult>()
    private val worker = scope.launch { runWorker() }

    private suspend fun runWorker() {
        try {
            for (mutation in queue) {
                mutation.completion.complete(execute(mutation))
            }
        } finally {
            // An operation-level CancellationException can terminate the worker
            // without cancelling its supervisor. Close the channel here so a
            // later shutdown barrier fails promptly instead of waiting forever.
            queue.close()
            drainAbandonedMutations()
        }
    }

    private suspend fun execute(mutation: QueuedNoteMutation): NoteSaveResult {
        return try {
            mutation.operation()
        } catch (cancellation: CancellationException) {
            mutation.completion.complete(
                NoteSaveResult.failed(
                    NoteSaveFailure.QUEUE_UNAVAILABLE,
                    "The note mutation worker was cancelled."
                )
            )
            throw cancellation
        } catch (throwable: Throwable) {
            reportFailure(throwable)
            NoteSaveResult.failed(
                NoteSaveFailure.VERSION_REPAIR_FAILED,
                "${throwable::class.java.simpleName}: ${throwable.message.orEmpty()}"
            )
        }
    }

    private fun drainAbandonedMutations() {
        while (true) {
            val abandoned = queue.tryReceive().getOrNull() ?: break
            abandoned.completion.complete(
                NoteSaveResult.failed(
                    NoteSaveFailure.QUEUE_UNAVAILABLE,
                    "The note mutation queue closed before this operation ran."
                )
            )
        }
    }

    fun enqueue(operation: suspend () -> NoteSaveResult): CompletableDeferred<NoteSaveResult> {
        val completion = CompletableDeferred<NoteSaveResult>()
        val queued = synchronized(lifecycleLock) {
            !shutdownRequested.get() && queue.trySend(
                QueuedNoteMutation(operation = operation, completion = completion)
            ).isSuccess
        }
        if (!queued) {
            completion.complete(queueUnavailableResult())
        }
        return completion
    }

    private fun queueUnavailableResult(): NoteSaveResult = NoteSaveResult.failed(
        NoteSaveFailure.QUEUE_UNAVAILABLE,
        "The note mutation queue is full, closing, or closed."
    )

    private suspend fun finishShutdown(
        flushOperation: suspend () -> NoteSaveResult,
        afterClosed: () -> Unit
    ) {
        var terminalResult = queueUnavailableResult()
        try {
            terminalResult = runFlushBarrier(flushOperation)
        } catch (cancellation: CancellationException) {
            throw cancellation
        } catch (throwable: Throwable) {
            reportFailure(throwable)
        } finally {
            withContext(NonCancellable) {
                queue.close()
                worker.join()
                runCatching(afterClosed).onFailure(reportFailure)
                shutdownCompletion.complete(terminalResult)
            }
        }
    }

    private suspend fun runFlushBarrier(
        flushOperation: suspend () -> NoteSaveResult
    ): NoteSaveResult {
        val flushCompletion = CompletableDeferred<NoteSaveResult>()
        queue.send(QueuedNoteMutation(flushOperation, flushCompletion))
        return flushCompletion.await()
    }

    fun shutdownAfterDrain(
        afterClosed: () -> Unit = {},
        flushOperation: suspend () -> NoteSaveResult
    ): CompletableDeferred<NoteSaveResult> {
        val shouldStart = synchronized(lifecycleLock) {
            shutdownRequested.compareAndSet(false, true)
        }
        if (shouldStart) {
            scope.launch { finishShutdown(flushOperation, afterClosed) }
        }
        return shutdownCompletion
    }

    fun isAcceptingMutations(): Boolean = !shutdownRequested.get()
}

class TimerViewModel(application: Application) : AndroidViewModel(application) {

    private val repository = GridTimerApplication.timerRepository(application)
    private val _selectedSlotId = MutableStateFlow<Int?>(null)
    private val _archiveRestoreInProgress = MutableStateFlow(false)
    val archiveRestoreInProgress: StateFlow<Boolean> = _archiveRestoreInProgress.asStateFlow()
    private val financeProfileUpdateMutex = Mutex()
    private val financeProfileUpdateSequence = AtomicLong(0L)
    private val latestFinanceProfileRequestByWorkspace = ConcurrentHashMap<String, Long>()
    private val noteEncryptionSessions = ConcurrentHashMap<String, String>()
    private val noteUnlockRequests = NoteUnlockRequestGate()
    private val protectionTransitionNoteIds = ConcurrentHashMap.newKeySet<String>()
    private val noteVersionCreationKeys = ConcurrentHashMap.newKeySet<String>()
    private val noteProtectionJson = Json {
        ignoreUnknownKeys = false
        encodeDefaults = true
        coerceInputValues = false
    }
    private val noteMutationScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val noteMutationController = NoteMutationDrainController(noteMutationScope) { throwable ->
        Log.e("TimerViewModel", "Queued note mutation failed.", throwable)
    }

    val appData = repository.appData
    val syncSession = repository.syncSession
    val selectedSlotId: StateFlow<Int?> = _selectedSlotId.asStateFlow()

    fun currentWorkspaceKey(): String = repository.currentWorkspaceKey()

    fun journalNoteDraft(
        workspaceKey: String,
        baseNote: NoteEntry,
        note: NoteEntry,
        editorSessionId: String,
        sequence: Long
    ): NoteDraftJournalCheckpoint? {
        val sealedBase = appData.value.notes.firstOrNull { persisted ->
            persisted.id == baseNote.id && persisted.hasAeadCiphertextRecoveryEnvelope()
        } ?: noteForPersistence(baseNote, workspaceKey) ?: return null
        val sealedDraft = noteForPersistence(note, workspaceKey) ?: return null
        if (sealedDraft.encryption != null && !sealedDraft.hasAeadCiphertextRecoveryEnvelope()) {
            return null
        }
        return repository.journalNoteDraft(
            workspaceKey = workspaceKey,
            baseNote = sealedBase,
            note = sealedDraft,
            editorSessionId = editorSessionId,
            sequence = sequence
        )
    }

    private fun decodeProtectedNote(raw: String): NoteEntry? = runCatching {
        noteProtectionJson.decodeFromString<NoteEntry>(raw)
    }.getOrNull()

    private fun noteEncryptionSessionKey(workspaceKey: String, noteId: String): String =
        "$workspaceKey\u0000$noteId"

    private fun noteForPersistence(note: NoteEntry, workspaceKey: String): NoteEntry? {
        val sessionKey = noteEncryptionSessionKey(workspaceKey, note.id)
        val sessionToken = noteEncryptionSessions[sessionKey]
        if (sessionToken == null) {
            return when {
                note.encryption != null && note.isEncryptionLocked() -> note.copy(encryptionUnlocked = false)
                note.encryption != null -> null
                sessionKey in protectionTransitionNoteIds -> null
                else -> note.copy(encryptionUnlocked = false)
            }
        }
        val encoded = runCatching { noteProtectionJson.encodeToString(note) }.getOrNull() ?: return null
        val sealedJson = NativeOptimizerBridge.sealEncryptedNote(encoded, sessionToken) ?: return null
        return decodeProtectedNote(sealedJson)?.copy(encryptionUnlocked = false)
    }

    private fun closeNoteEncryptionSession(workspaceKey: String, noteId: String) {
        val sessionKey = noteEncryptionSessionKey(workspaceKey, noteId)
        noteEncryptionSessions.remove(sessionKey)?.let(NativeOptimizerBridge::closeEncryptedNoteSession)
        protectionTransitionNoteIds.remove(sessionKey)
    }

    fun unlockEncryptedNote(
        note: NoteEntry,
        password: String,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        onComplete: (NoteEntry?, String) -> Unit
    ) {
        if (note.encryption == null || password.isBlank()) {
            onComplete(null, "密码错误或数据损坏")
            return
        }
        val request = noteUnlockRequests.begin(expectedWorkspaceKey, note.id)
        viewModelScope.launch {
            var tokenToClose: String? = null
            try {
                val result = withContext(Dispatchers.Default) {
                    val encoded = runCatching { noteProtectionJson.encodeToString(note) }.getOrNull()
                    encoded?.let { NativeOptimizerBridge.unlockNote(it, password) }.also {
                        // Record ownership before dispatching back to Main: cancellation
                        // may discard the result while the native session already exists.
                        tokenToClose = it?.getOrNull(1)?.takeIf(String::isNotBlank)
                    }
                }
                val unlocked = result?.getOrNull(0)?.let(::decodeProtectedNote)
                val token = tokenToClose.orEmpty()
                val requestCurrent = noteUnlockRequests.finish(request, currentWorkspaceKey(), unlocked?.id ?: note.id)
                val currentNote = appData.value.notes.firstOrNull { it.id == note.id }
                if (!requestCurrent || !noteUnlockTargetMatches(note, currentNote)) {
                    onComplete(null, "解锁已取消，请重新输入密码")
                } else if (unlocked == null || token.isBlank()) {
                    onComplete(null, "密码错误或数据损坏")
                } else {
                    val sessionKey = noteEncryptionSessionKey(expectedWorkspaceKey, note.id)
                    closeNoteEncryptionSession(expectedWorkspaceKey, note.id)
                    noteEncryptionSessions[sessionKey] = token
                    tokenToClose = null
                    onComplete(unlocked.copy(encryptionUnlocked = true), "")
                }
            } finally {
                noteUnlockRequests.discard(request)
                tokenToClose?.let(NativeOptimizerBridge::closeEncryptedNoteSession)
            }
        }
    }

    fun cancelPendingNoteUnlocks() = noteUnlockRequests.invalidateAll()

    fun encryptNote(
        note: NoteEntry,
        password: String,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        onComplete: (Boolean, String) -> Unit
    ) {
        if (password.codePointCount(0, password.length) !in 8..128) {
            onComplete(false, "密码至少 8 位，最多 128 位")
            return
        }
        if (note.encryption != null) {
            onComplete(false, "这条内容已经加密")
            return
        }
        if (note.attachments.isNotEmpty()) {
            onComplete(false, "请先移除图片，再启用加密")
            return
        }
        val sessionKey = noteEncryptionSessionKey(expectedWorkspaceKey, note.id)
        protectionTransitionNoteIds += sessionKey
        viewModelScope.launch {
            val result = withContext(Dispatchers.Default) {
                val encoded = runCatching { noteProtectionJson.encodeToString(note) }.getOrNull()
                encoded?.let { NativeOptimizerBridge.encryptNote(it, password) }
            }
            val sealedNote = result?.getOrNull(0)?.let(::decodeProtectedNote)
            val token = result?.getOrNull(1).orEmpty()
            if (sealedNote == null || token.isBlank() || sealedNote.encryption == null) {
                token.takeIf(String::isNotBlank)?.let(NativeOptimizerBridge::closeEncryptedNoteSession)
                protectionTransitionNoteIds.remove(sessionKey)
                onComplete(false, "加密失败，请重试")
                return@launch
            }
            noteEncryptionSessions[sessionKey] = token
            enqueueNoteMutation(onComplete = { persisted ->
                noteEncryptionSessions.remove(sessionKey)?.let(NativeOptimizerBridge::closeEncryptedNoteSession)
                if (!persisted) protectionTransitionNoteIds.remove(sessionKey)
                onComplete(persisted, if (persisted) "已加密" else "加密保存失败")
            }) {
                repository.upsertNoteDurably(
                    sealedNote,
                    expectedWorkspaceKey = expectedWorkspaceKey,
                    reason = "note_encryption_enable"
                )
            }
        }
    }

    fun changeEncryptedNotePassword(
        note: NoteEntry,
        newPassword: String,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        onComplete: (Boolean, String) -> Unit
    ) {
        val sessionKey = noteEncryptionSessionKey(expectedWorkspaceKey, note.id)
        val token = noteEncryptionSessions[sessionKey]
        if (
            note.encryption == null || token == null ||
            newPassword.codePointCount(0, newPassword.length) !in 8..128
        ) {
            onComplete(false, "新密码至少 8 位，最多 128 位")
            return
        }
        if (!protectionTransitionNoteIds.add(sessionKey)) {
            onComplete(false, "加密状态正在更新，请稍后重试")
            return
        }
        viewModelScope.launch {
            val prepared = withContext(Dispatchers.Default) {
                val encoded = runCatching { noteProtectionJson.encodeToString(note) }.getOrNull()
                encoded?.let {
                    NativeOptimizerBridge.changeEncryptedNotePassword(it, token, newPassword)
                }?.let { candidateJson ->
                    decodeProtectedNote(candidateJson)?.let { candidateNote ->
                        candidateJson to candidateNote
                    }
                }
            }
            if (prepared == null) {
                protectionTransitionNoteIds.remove(sessionKey)
                onComplete(false, "修改密码失败，请重试")
                return@launch
            }
            val (candidateJson, sealedNote) = prepared
            val candidateResolved = AtomicBoolean(false)
            fun abortPreparedCandidate() {
                if (!candidateResolved.compareAndSet(false, true)) return
                val aborted = NativeOptimizerBridge.abortEncryptedNotePasswordChange(
                    candidateJson,
                    token
                )
                if (!aborted) {
                    noteEncryptionSessions.remove(sessionKey)
                        ?.let(NativeOptimizerBridge::closeEncryptedNoteSession)
                }
                protectionTransitionNoteIds.remove(sessionKey)
            }
            enqueueNoteMutation(onComplete = { persisted ->
                if (!persisted) abortPreparedCandidate()
                onComplete(persisted, if (persisted) "密码已修改" else "修改密码保存失败")
            }) {
                val persisted = try {
                    repository.upsertNoteDurably(
                        sealedNote,
                        expectedWorkspaceKey = expectedWorkspaceKey,
                        reason = "note_encryption_password_change"
                    )
                } catch (throwable: Throwable) {
                    abortPreparedCandidate()
                    throw throwable
                }
                if (!persisted) {
                    abortPreparedCandidate()
                    false
                } else {
                    val committed = NativeOptimizerBridge.commitEncryptedNotePasswordChange(
                        candidateJson,
                        token
                    )
                    candidateResolved.set(true)
                    val mappedToken = noteEncryptionSessions.remove(sessionKey)
                    if (!committed) {
                        mappedToken?.let(NativeOptimizerBridge::closeEncryptedNoteSession)
                        Log.e(
                            "TimerViewModel",
                            "Password-change data committed, but native session finalization failed; note remains locked."
                        )
                    }
                    protectionTransitionNoteIds.remove(sessionKey)
                    true
                }
            }
        }
    }

    fun disableNoteEncryption(
        note: NoteEntry,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        onComplete: (Boolean, String) -> Unit
    ) {
        val sessionKey = noteEncryptionSessionKey(expectedWorkspaceKey, note.id)
        if (note.encryption == null || noteEncryptionSessions[sessionKey] == null) {
            onComplete(false, "请先解锁这条内容")
            return
        }
        val previousProtectionRevision = maxOf(
            note.protectionStateRevision,
            note.encryption.protectionRevision
        )
        if (previousProtectionRevision == Long.MAX_VALUE) {
            onComplete(false, "Protection state revision is exhausted.")
            return
        }
        val plaintext = note.copy(
            protectionStateRevision = previousProtectionRevision + 1L,
            encryption = null,
            encryptionUnlocked = false
        )
        enqueueNoteMutation(onComplete = { persisted ->
            if (persisted) closeNoteEncryptionSession(expectedWorkspaceKey, note.id)
            onComplete(persisted, if (persisted) "已取消加密" else "取消加密保存失败")
        }) {
            repository.upsertNoteDurably(
                plaintext,
                expectedWorkspaceKey = expectedWorkspaceKey,
                reason = "note_encryption_disable"
            )
        }
    }

    fun lockEncryptedNote(
        noteId: String,
        expectedWorkspaceKey: String = currentWorkspaceKey()
    ) {
        noteUnlockRequests.invalidate(expectedWorkspaceKey, noteId)
        val sessionKey = noteEncryptionSessionKey(expectedWorkspaceKey, noteId)
        if (sessionKey in protectionTransitionNoteIds && noteEncryptionSessions[sessionKey] == null) {
            viewModelScope.launch {
                delay(1_500L)
                protectionTransitionNoteIds.remove(sessionKey)
            }
        } else {
            closeNoteEncryptionSession(expectedWorkspaceKey, noteId)
        }
    }

    fun lockAllEncryptedNotes() {
        cancelPendingNoteUnlocks()
        noteEncryptionSessions.keys.toList().forEach { sessionKey ->
            noteEncryptionSessions.remove(sessionKey)
                ?.let(NativeOptimizerBridge::closeEncryptedNoteSession)
            protectionTransitionNoteIds.remove(sessionKey)
        }
    }

    private fun enqueueNoteSaveMutation(
        onComplete: (NoteSaveResult) -> Unit,
        operation: suspend () -> NoteSaveResult
    ) {
        val completion = noteMutationController.enqueue(operation)
        viewModelScope.launch {
            onComplete(completion.await())
        }
    }

    private fun enqueueNoteMutation(
        onComplete: (Boolean) -> Unit = {},
        operation: suspend () -> Boolean
    ) {
        enqueueNoteSaveMutation(
            onComplete = { result -> onComplete(result.committed) }
        ) {
            if (operation()) {
                NoteSaveResult.committed()
            } else {
                NoteSaveResult.failed(NoteSaveFailure.FLUSH_FAILED)
            }
        }
    }

    suspend fun snapshotForDataExport(): com.ofairyo.gridtimer.data.PreparedDataExport = repository.snapshotForDataExport()

    fun openSlot(slotId: Int) {
        _selectedSlotId.value = slotId
    }

    fun closeSlot() {
        _selectedSlotId.value = null
    }

    fun updateSlotTitle(slotId: Int, title: String) {
        viewModelScope.launch {
            repository.updateSlotTitle(slotId, title)
        }
    }

    fun updateSlotNote(slotId: Int, note: String) {
        viewModelScope.launch {
            repository.updateSlotNote(slotId, note)
        }
    }

    fun setSlotCategory(slotId: Int, categoryId: String?) {
        viewModelScope.launch {
            repository.setSlotCategory(slotId, categoryId)
        }
    }

    fun updateSlotOrder(slotOrder: List<Int>) {
        viewModelScope.launch {
            repository.setSlotOrder(slotOrder)
        }
    }

    fun addCategoryAndAssign(slotId: Int?, name: String) {
        viewModelScope.launch {
            repository.addCategoryAndAssign(slotId, name)
        }
    }

    fun toggleSlotRunning(slotId: Int, running: Boolean) {
        viewModelScope.launch {
            if (running) {
                repository.pauseSlot(slotId)
            } else {
                repository.startSlot(slotId)
            }
        }
    }

    fun resetSlot(slotId: Int) {
        viewModelScope.launch {
            repository.resetSlot(slotId)
        }
    }

    fun archiveSlot(slotId: Int) {
        viewModelScope.launch {
            repository.archiveSlot(slotId)
        }
    }

    fun restoreArchivedTask(archivedTaskId: String, onComplete: (Int?, String) -> Unit) {
        if (!_archiveRestoreInProgress.compareAndSet(false, true)) return
        val expectedWorkspaceKey = currentWorkspaceKey()
        viewModelScope.launch {
            try {
                val result = repository.restoreArchivedTask(archivedTaskId, expectedWorkspaceKey)
                if (currentWorkspaceKey() == expectedWorkspaceKey) {
                    onComplete(result.first, result.second)
                }
            } catch (cancellation: CancellationException) {
                throw cancellation
            } catch (throwable: Throwable) {
                Log.e("TimerViewModel", "Archive restore failed.", throwable)
                if (currentWorkspaceKey() == expectedWorkspaceKey) {
                    onComplete(null, "恢复未完成，请重试")
                }
            } finally {
                _archiveRestoreInProgress.value = false
            }
        }
    }

    fun deleteSession(sessionId: String) {
        viewModelScope.launch {
            repository.deleteSession(sessionId)
        }
    }

    fun deleteArchivedTask(archivedTaskId: String) {
        viewModelScope.launch {
            repository.deleteArchivedTask(archivedTaskId)
        }
    }

    fun upsertNote(
        note: NoteEntry,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        onComplete: (Boolean) -> Unit = {}
    ) {
        val persistedNote = noteForPersistence(note, expectedWorkspaceKey)
        if (persistedNote == null) {
            onComplete(false)
            return
        }
        enqueueNoteMutation(onComplete = onComplete) {
            repository.upsertNote(persistedNote, expectedWorkspaceKey)
        }
    }

    fun upsertNoteAndFlush(
        note: NoteEntry,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        reason: String = "note_editor_back",
        draftCheckpoint: NoteDraftJournalCheckpoint? = null,
        onComplete: (Boolean) -> Unit = {}
    ) {
        val persistedNote = noteForPersistence(note, expectedWorkspaceKey)
        if (persistedNote == null) {
            onComplete(false)
            return
        }
        enqueueNoteMutation(onComplete = onComplete) {
            repository.upsertNoteDurably(
                note = persistedNote,
                expectedWorkspaceKey = expectedWorkspaceKey,
                reason = reason,
                draftCheckpoint = draftCheckpoint
            )
        }
    }

    fun upsertNoteAndFlushResult(
        note: NoteEntry,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        reason: String = "note_editor_back",
        draftCheckpoint: NoteDraftJournalCheckpoint? = null,
        onComplete: (NoteSaveResult) -> Unit
    ) {
        val persistedNote = noteForPersistence(note, expectedWorkspaceKey)
        if (persistedNote == null) {
            onComplete(
                NoteSaveResult.failed(
                    NoteSaveFailure.SERIALIZATION_FAILED,
                    "The note could not be prepared for persistence."
                )
            )
            return
        }
        enqueueNoteSaveMutation(onComplete = onComplete) {
            repository.upsertNoteDurablyResult(
                note = persistedNote,
                expectedWorkspaceKey = expectedWorkspaceKey,
                reason = reason,
                draftCheckpoint = draftCheckpoint
            )
        }
    }

    fun createNextNoteVersion(
        note: NoteEntry,
        sourceVersionId: String,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        onComplete: (NoteEntry?, String) -> Unit
    ) {
        val timestamp = System.currentTimeMillis()
        val current = note.repairVersionStack(now = timestamp)
        val expectedLatestVersionId = current.latestVersionId
        if (expectedLatestVersionId.isBlank() || sourceVersionId.isBlank()) {
            onComplete(null, "当前版本信息不完整，请重新打开便签后再试。")
            return
        }
        val creationKey = "$expectedWorkspaceKey:${note.id}:$expectedLatestVersionId"
        if (!noteVersionCreationKeys.add(creationKey)) {
            onComplete(null, "新版本正在创建，请稍候。")
            return
        }
        val newVersionId = "${note.id}:version:${UUID.randomUUID()}"
        val created = current.createNextProductVersion(
            sourceVersionId = sourceVersionId,
            expectedLatestVersionId = expectedLatestVersionId,
            newVersionId = newVersionId,
            now = timestamp
        )
        if (created == null) {
            noteVersionCreationKeys.remove(creationKey)
            onComplete(null, "版本已变化，请重新查看后再试。")
            return
        }
        val noteToPersist = if (created.encryption != null) created else current
        val persistedNote = noteForPersistence(noteToPersist, expectedWorkspaceKey)
        if (persistedNote == null) {
            noteVersionCreationKeys.remove(creationKey)
            onComplete(null, "当前内容尚未保存，新版本没有创建。")
            return
        }
        enqueueNoteMutation(onComplete = { persisted ->
            noteVersionCreationKeys.remove(creationKey)
            if (persisted) {
                val visibleCreated = if (created.encryption != null) {
                    created.copy(
                        encryption = persistedNote.encryption,
                        encryptionUnlocked = true
                    )
                } else {
                    created
                }
                onComplete(visibleCreated, "已创建下一版本")
            } else {
                onComplete(null, "保存失败，新版本没有创建。")
            }
        }) {
            repository.createNextNoteVersionDurably(
                note = persistedNote,
                expectedWorkspaceKey = expectedWorkspaceKey,
                sourceVersionId = sourceVersionId,
                expectedLatestVersionId = expectedLatestVersionId,
                newVersionId = newVersionId
            )
        }
    }

    fun setNotePinned(
        noteId: String,
        pinned: Boolean,
        expectedWorkspaceKey: String = currentWorkspaceKey()
    ) {
        enqueueNoteMutation {
            repository.setNotePinned(noteId, pinned, expectedWorkspaceKey)
        }
    }

    fun captureNoteRevision(
        noteId: String,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        onComplete: (Boolean) -> Unit = {}
    ) {
        enqueueNoteMutation(onComplete = onComplete) {
            repository.captureNoteRevision(noteId, expectedWorkspaceKey)
        }
    }

    fun captureNoteRevision(
        note: NoteEntry,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        onComplete: (Boolean) -> Unit = {}
    ) {
        if (note.encryption != null) {
            val timestamp = System.currentTimeMillis()
            val snapshot = note.snapshotForHistory(timestamp)
            val withRevision = note.copy(
                revisions = listOf(snapshot) + note.revisions.filterNot { it.id == snapshot.id }
            )
            val persistedNote = noteForPersistence(withRevision, expectedWorkspaceKey)
            if (persistedNote == null) {
                onComplete(false)
                return
            }
            enqueueNoteMutation(onComplete = onComplete) {
                repository.upsertNoteDurably(
                    persistedNote,
                    expectedWorkspaceKey = expectedWorkspaceKey,
                    reason = "encrypted_note_revision_capture"
                )
            }
            return
        }
        enqueueNoteMutation(onComplete = onComplete) {
            repository.upsertNoteAndCaptureRevisionDurably(note, expectedWorkspaceKey)
        }
    }

    fun restoreNoteRevision(
        noteId: String,
        revisionId: String,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        onComplete: (Boolean) -> Unit = {}
    ) {
        enqueueNoteMutation(onComplete = onComplete) {
            repository.restoreNoteRevision(noteId, revisionId, expectedWorkspaceKey)
        }
    }

    fun restoreNoteRevisionAndFlush(
        noteId: String,
        revisionId: String,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        onComplete: (Boolean) -> Unit = {}
    ) {
        enqueueNoteMutation(onComplete = onComplete) {
            repository.restoreNoteRevision(noteId, revisionId, expectedWorkspaceKey)
        }
    }

    fun createNoteFolder(
        name: String,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        onCreated: (String?) -> Unit = {}
    ) {
        viewModelScope.launch {
            onCreated(repository.createNoteFolder(name, expectedWorkspaceKey))
        }
    }

    fun renameNoteFolder(
        folderId: String,
        name: String,
        expectedWorkspaceKey: String = currentWorkspaceKey()
    ) {
        enqueueNoteMutation {
            repository.renameNoteFolder(folderId, name, expectedWorkspaceKey)
        }
    }

    fun deleteNoteFolder(
        folderId: String,
        expectedWorkspaceKey: String = currentWorkspaceKey()
    ) {
        enqueueNoteMutation {
            repository.deleteNoteFolder(folderId, expectedWorkspaceKey)
        }
    }

    fun selectNoteFolder(
        folderId: String?,
        expectedWorkspaceKey: String = currentWorkspaceKey()
    ) {
        viewModelScope.launch {
            repository.setSelectedNoteFolder(folderId, expectedWorkspaceKey)
        }
    }

    fun setNoteSortMode(
        sortMode: NoteSortMode,
        expectedWorkspaceKey: String = currentWorkspaceKey()
    ) {
        viewModelScope.launch {
            repository.setNoteSortMode(sortMode, expectedWorkspaceKey)
        }
    }

    fun deleteNote(
        noteId: String,
        expectedWorkspaceKey: String = currentWorkspaceKey()
    ) {
        enqueueNoteMutation {
            repository.deleteNote(noteId, expectedWorkspaceKey)
        }
    }

    fun restoreNote(
        noteId: String,
        expectedWorkspaceKey: String = currentWorkspaceKey()
    ) {
        enqueueNoteMutation {
            repository.restoreNote(noteId, expectedWorkspaceKey)
        }
    }

    fun deleteNotePermanently(noteId: String) {
        val expectedWorkspaceKey = currentWorkspaceKey()
        viewModelScope.launch {
            repository.deleteNotePermanently(noteId, expectedWorkspaceKey)
        }
    }

    fun deleteNotePermanentlyAndFlush(
        noteId: String,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        reason: String = "blank_note_draft_back",
        onComplete: (Boolean) -> Unit = {}
    ) {
        enqueueNoteMutation(onComplete = onComplete) {
            repository.deleteNotePermanently(
                noteId = noteId,
                expectedWorkspaceKey = expectedWorkspaceKey,
                reason = reason
            )
        }
    }

    fun emptyNoteTrash(expectedWorkspaceKey: String = currentWorkspaceKey()) {
        enqueueNoteMutation {
            repository.emptyNoteTrash(expectedWorkspaceKey)
        }
    }

    fun moveNoteToFolder(
        noteId: String,
        folderId: String?,
        expectedWorkspaceKey: String = currentWorkspaceKey()
    ) {
        enqueueNoteMutation {
            repository.moveNoteToFolder(noteId, folderId, expectedWorkspaceKey)
        }
    }

    suspend fun saveWordPageVersion(workspaceKey: String, noteId: String, original: NoteAttachment, bytes: ByteArray): Boolean =
        currentWorkspaceKey() == workspaceKey && repository.saveWordPageVersion(workspaceKey, noteId, original, bytes)

    fun importNoteImage(
        noteId: String,
        sourceUri: Uri,
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        onImported: (NoteAttachment?) -> Unit = {}
    ) {
        if (appData.value.notes.firstOrNull { it.id == noteId }?.encryption != null) {
            onImported(null)
            return
        }
        viewModelScope.launch {
            onImported(repository.importNoteImage(noteId, sourceUri, expectedWorkspaceKey))
        }
    }

    fun transcribeNoteMedia(
        sourceUri: Uri,
        languageTag: String = "zh-CN",
        onFinished: (NoteMediaTranscriptionResult?, String) -> Unit
    ) {
        viewModelScope.launch {
            val result = runCatching {
                NoteMediaTranscriber.transcribe(
                    context = getApplication(),
                    sourceUri = sourceUri,
                    languageTag = languageTag
                )
            }
            result.fold(
                onSuccess = { transcription -> onFinished(transcription, "") },
                onFailure = { throwable ->
                    onFinished(null, throwable.message?.takeIf(String::isNotBlank) ?: "本地转写失败。")
                }
            )
        }
    }

    fun deleteNoteAttachment(
        noteId: String,
        attachmentId: String,
        expectedWorkspaceKey: String = currentWorkspaceKey()
    ) {
        if (appData.value.notes.firstOrNull { it.id == noteId }?.encryption != null) return
        enqueueNoteMutation {
            repository.deleteNoteAttachment(noteId, attachmentId, expectedWorkspaceKey)
        }
    }

    fun cycleTheme(current: ThemeMode) {
        val nextMode = when (current) {
            ThemeMode.SYSTEM -> ThemeMode.LIGHT
            ThemeMode.LIGHT -> ThemeMode.DARK
            ThemeMode.DARK -> ThemeMode.OLED
            ThemeMode.OLED -> ThemeMode.SYSTEM
        }
        viewModelScope.launch {
            repository.setThemeMode(nextMode)
        }
    }

    fun setThemeMode(themeMode: ThemeMode) {
        viewModelScope.launch {
            repository.setThemeMode(themeMode)
        }
    }

    fun updateFinanceProfile(
        expectedWorkspaceKey: String,
        profile: FinanceProfile,
        onComplete: (Boolean, FinanceProfile?) -> Unit = { _, _ -> }
    ) {
        val requestId = financeProfileUpdateSequence.incrementAndGet()
        latestFinanceProfileRequestByWorkspace[expectedWorkspaceKey] = requestId
        viewModelScope.launch {
            withContext(NonCancellable) {
                val receipt = runCatching {
                    financeProfileUpdateMutex.withLock {
                        if (latestFinanceProfileRequestByWorkspace[expectedWorkspaceKey] != requestId) {
                            true to null
                        } else {
                            repository.updateFinanceProfile(expectedWorkspaceKey, profile)
                        }
                    }
                }.getOrDefault(false to null)
                latestFinanceProfileRequestByWorkspace.remove(expectedWorkspaceKey, requestId)
                onComplete(receipt.first, receipt.second)
            }
        }
    }

    fun restoreFinanceProfileSafely(
        expectedWorkspaceKey: String,
        backup: FinanceProfile,
        onComplete: (FinanceRestoreResult) -> Unit
    ) {
        viewModelScope.launch {
            try {
                onComplete(repository.restoreFinanceProfileSafely(expectedWorkspaceKey, backup))
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (_: Throwable) {
                onComplete(FinanceRestoreResult(durableCommitted = false))
            }
        }
    }

    fun updateSyncServerUrl(serverUrl: String) {
        viewModelScope.launch {
            repository.updateSyncServerUrl(serverUrl)
        }
    }

    fun updateSyncEmail(email: String) {
        viewModelScope.launch {
            repository.updateSyncEmail(email)
        }
    }

    fun updateSyncDeviceName(deviceName: String) {
        viewModelScope.launch {
            repository.updateSyncDeviceName(deviceName)
        }
    }

    fun updateAiApiKey(apiKey: String) {
        viewModelScope.launch {
            repository.updateAiApiKey(apiKey)
        }
    }

    suspend fun saveAiConfiguration(
        apiKey: String,
        baseUrl: String,
        model: String,
        expectedWorkspaceKey: String,
        expectedSession: com.ofairyo.gridtimer.data.SyncAccountSession
    ): Boolean = withContext(Dispatchers.IO) {
        repository.saveAiConfiguration(apiKey, baseUrl, model, expectedWorkspaceKey, expectedSession)
    }

    fun updateAiBaseUrl(baseUrl: String) {
        viewModelScope.launch {
            repository.updateAiBaseUrl(baseUrl)
        }
    }

    fun updateAiModel(model: String) {
        viewModelScope.launch {
            repository.updateAiModel(model)
        }
    }

    fun updateAiLastMessage(message: String) {
        viewModelScope.launch {
            repository.updateAiLastMessage(message)
        }
    }

    fun registerSyncAccount(email: String, password: String) {
        viewModelScope.launch {
            repository.registerSyncAccount(email, password)
        }
    }

    fun loginSyncAccount(email: String, password: String) {
        viewModelScope.launch {
            repository.loginSyncAccount(email, password)
        }
    }

    fun syncNow() {
        viewModelScope.launch {
            repository.syncNow()
        }
    }

    fun syncAutomaticallyIfDue(trigger: AutomaticAccountSyncTrigger) {
        viewModelScope.launch {
            repository.syncAutomaticallyIfDue(trigger)
        }
    }

    fun uploadLocalDataToAccount() {
        viewModelScope.launch {
            repository.uploadLocalDataToAccount()
        }
    }

    fun downloadAccountDataToPhone() {
        viewModelScope.launch {
            repository.downloadAccountDataToPhone()
        }
    }

    fun logoutSyncAccount() {
        viewModelScope.launch {
            repository.logoutSyncAccount()
        }
    }

    fun flushStateToDisk(
        expectedWorkspaceKey: String = currentWorkspaceKey(),
        reason: String = "manual",
        onComplete: (Boolean) -> Unit = {}
    ) {
        enqueueNoteMutation(onComplete = onComplete) {
            repository.flushNow(reason, expectedWorkspaceKey)
        }
    }

    override fun onCleared() {
        val expectedWorkspaceKey = currentWorkspaceKey()
        // Teardown cannot block Android's main thread. The independent I/O
        // scope owns the accepted queue through flush and session cleanup;
        // immediate process death is covered by the synchronous draft journal.
        noteMutationController.shutdownAfterDrain(
            flushOperation = {
                if (repository.flushNow("viewmodel_cleared", expectedWorkspaceKey)) {
                    NoteSaveResult.committed()
                } else {
                    NoteSaveResult.failed(NoteSaveFailure.FLUSH_FAILED)
                }
            },
            afterClosed = {
                lockAllEncryptedNotes()
            }
        )
        super.onCleared()
    }
}
"####,
    },
    KotlinSource {
        path: "com/ofairyo/gridtimer/ui/UiIndexes.kt",
        contents: android_timer_index::CONTENTS,
    },
];

#[cfg(test)]
mod tests {
    use super::{KotlinSource, SOURCES};

    fn source(path: &str) -> &'static str {
        SOURCES
            .iter()
            .find(|source: &&KotlinSource| source.path == path)
            .map(|source| source.contents)
            .unwrap_or_else(|| panic!("missing generated source: {path}"))
    }

    #[test]
    fn theme_is_resolved_once_from_rust_and_applied_semantically() {
        let models = source("com/ofairyo/gridtimer/data/Models.kt");
        let bridge = source("com/ofairyo/gridtimer/core/NativeOptimizerBridge.kt");
        let theme = source("com/ofairyo/gridtimer/ui/SmartisanTheme.kt");
        let screen = source("com/ofairyo/gridtimer/ui/GridTimerScreen.kt");
        let rich_text = source("com/ofairyo/gridtimer/ui/NoteRichTextUi.kt");

        assert!(models.contains("ThemeMode.OLED -> 3"));
        assert!(models.contains("val oledThemeEnabled: Boolean = false"));
        assert!(models.contains("ThemeMode.OLED) ThemeMode.OLED else themeMode"));
        assert!(bridge.contains("nativeResolveThemeTokens"));
        assert!(theme.contains("remember(preference, systemIsDark)"));
        assert!(theme.contains("NativeOptimizerBridge.resolveThemeTokens"));
        assert!(theme.contains("contentColor = colorScheme.onBackground"));
        assert!(theme.contains("import android.os.Build"));
        assert!(theme.contains("if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q)"));
        assert!(theme.contains("window.isNavigationBarContrastEnforced = false"));
        assert!(screen.contains("ThemeMode.OLED to \"OLED 纯黑\""));
        assert!(screen.contains("MaterialTheme.colorScheme.surfaceContainerLow"));
        assert!(rich_text.contains("--bg: ${backgroundHex};"));
        assert!(!rich_text.contains("linear-gradient(180deg, #faf8f3"));
    }

    #[test]
    fn timer_slot_badge_keeps_two_digit_index_on_one_line() {
        let screen = source("com/ofairyo/gridtimer/ui/GridTimerScreen.kt");
        let badge_start = screen
            .find("private fun SlotBadge(id: Int)")
            .expect("timer slot badge");
        let badge_end = screen[badge_start..]
            .find("private fun StatusLight(")
            .map(|offset| badge_start + offset)
            .expect("status light after timer slot badge");
        let badge = &screen[badge_start..badge_end];

        assert!(badge.contains("text = id.toString().padStart(2, '0')"));
        assert!(badge.contains("maxLines = 1"));
    }

    #[test]
    fn timer_detail_drag_handle_dismisses_without_stealing_list_scroll() {
        let screen = source("com/ofairyo/gridtimer/ui/GridTimerScreen.kt");
        let detail_start = screen
            .find("private fun TimerDetailScreen(")
            .expect("timer detail screen");
        let detail_end = screen[detail_start..]
            .find("private fun DetailHeroCard(")
            .map(|offset| detail_start + offset)
            .expect("detail hero card after timer detail screen");
        let detail = &screen[detail_start..detail_end];

        assert!(screen.contains("internal fun shouldDismissTimerDetailDrag("));
        assert!(detail.contains("testTag(\"detail_drag_handle\")"));
        assert!(detail.contains("contentDescription = \"下滑关闭格子详情\""));
        assert!(detail.contains("orientation = Orientation.Vertical"));
        assert!(detail.contains("graphicsLayer { translationY = sheetOffsetPx }"));
        assert!(detail.contains("minimumFlingDistancePx = minimumFlingDistancePx"));
        assert!(detail.contains("if (dismiss) latestOnClose()"));
        let handle_offset = detail
            .find("testTag(\"detail_drag_handle\")")
            .expect("fixed detail drag handle");
        let list_offset = detail.find("LazyColumn(").expect("detail content list");
        assert!(handle_offset < list_offset);
    }

    #[test]
    fn timer_tile_height_is_content_driven() {
        let screen = source("com/ofairyo/gridtimer/ui/GridTimerScreen.kt");
        let tile_start = screen.find("private fun TimerTile(").expect("timer tile");
        let tile_end = screen[tile_start..]
            .find("private fun LazyGridState.findVisibleSlotItemInfo(")
            .map(|offset| tile_start + offset)
            .expect("timer grid helpers after timer tile");
        let tile = &screen[tile_start..tile_end];

        assert!(tile.contains(".heightIn(min = 300.dp)"));
        assert!(!tile.contains(".aspectRatio(1f)"));
        assert!(!tile.contains("maxLines = 3"));
        assert!(screen.contains(".wrapContentHeight(align = Alignment.Top, unbounded = true)"));
        assert!(tile.contains("maxWidth < 156.dp || LocalDensity.current.fontScale > 1.15f"));
        assert!(tile.contains("private fun TimerTileBodyText("));
        assert!(!tile.contains("val tileBodyTextContent: @Composable ColumnScope.() -> Unit"));
        assert!(tile.contains("verticalArrangement = Arrangement.spacedBy(14.dp)"));
        assert!(tile.contains("verticalAlignment = Alignment.CenterVertically"));
    }

    #[test]
    fn timer_tile_uses_the_dial_as_its_only_toggle_control() {
        let screen = source("com/ofairyo/gridtimer/ui/GridTimerScreen.kt");
        let tile_start = screen.find("private fun TimerTile(").expect("timer tile");
        let tile_end = screen[tile_start..]
            .find("private fun TimerTileBodyText(")
            .map(|offset| tile_start + offset)
            .expect("timer tile body text after timer tile");
        let tile = &screen[tile_start..tile_end];

        assert!(tile.contains("interactionEnabled && !isHiddenPlaceholder"));
        assert!(tile.contains("testTag(\"slot_timer_toggle_${slot.id}\")"));
        assert!(tile.contains("onClickLabel = \"${startLabel}计时\""));
        assert!(tile.contains("role = Role.Button"));
        assert!(tile.contains("contentDescription = \"$timerDialTitle 时钟\""));
        assert_eq!(tile.matches("modifier = timerDialModifier").count(), 2);
        assert_eq!(tile.matches("onToggle()").count(), 1);
        assert!(!tile.contains("PhysicalButton("));
    }

    #[test]
    fn app_data_fallback_is_lossless_and_uses_stable_identity() {
        let models = source("com/ofairyo/gridtimer/data/Models.kt");
        assert!(models.contains("const val APP_DATA_SCHEMA_VERSION = 15"));
        assert!(models.contains("category-work"));
        assert!(models.contains("category-study"));
        assert!(models.contains("category-sport"));
        assert!(models.contains("category-life"));
        assert!(models.contains("val tombstones: List<DataTombstone>"));
        assert!(models.contains("slotOrderUpdatedAtEpochMillis"));
        assert!(!models.contains(".take(500)"));
        assert!(!models.contains(".take(200)"));
        assert!(!models.contains("MAX_NOTE_COUNT"));
        assert!(!models.contains("MAX_NOTE_FOLDER_COUNT"));
        assert!(!models.contains(".take(MAX_NOTE_ATTACHMENT_COUNT)"));
        assert!(!models.contains(".take(MAX_NOTE_REVISION_COUNT)"));
        assert!(models.contains("TimerSlot(id = slotId, updatedAt = 0L)"));
        assert!(
            models
                .matches("TimerSlot(id = slotId, updatedAt = 0L)")
                .count()
                >= 2
        );
        assert!(!models.contains("title = note.title.trim().take("));
        assert!(!models.contains("content = note.content\n                    .replace(\"\\r\\n\", \"\\n\")\n                    .trim()\n                    .take("));
        assert!(!models.contains("val safeDisplayName = displayName.trim().take("));
        assert!(!models.contains(".replace(SAFE_ATTACHMENT_FILE_CHARS, \"_\")\n        .take("));
        assert!(models.contains(".groupBy(NoteFolder::id)"));
        assert!(models.contains("matching.maxByOrNull(NoteFolder::updatedAtEpochMillis)"));
        assert!(!models.contains("maxOf(folder.createdAtEpochMillis, folder.updatedAtEpochMillis)"));
        assert!(models.contains("matching.maxByOrNull(TimerSlot::updatedAt)"));
        assert!(models.contains(".groupBy(NoteAttachment::id)"));
        assert!(models.contains("matching.maxByOrNull(NoteAttachment::revisionEpochMillis)"));
        assert!(models.contains("matching.maxByOrNull(NoteRevisionSnapshot::updatedAtEpochMillis)"));
        assert!(models.contains("maxOf(note.updatedAtEpochMillis, deletedAt ?: 0L)"));
        let note_documents = source("com/ofairyo/gridtimer/data/NoteDocuments.kt");
        assert!(!note_documents.contains("MAX_NOTE_BLOCK_COUNT"));
        assert!(!note_documents.contains("MAX_NOTE_REVISION_COUNT"));
        assert!(!note_documents.contains(".take(MAX_NOTE_ATTACHMENT_COUNT)"));
        assert!(!note_documents.contains(".take(4)"));
        assert!(!note_documents.contains("MAX_TEXT_BLOCK_LENGTH"));
        assert!(!note_documents.contains("MAX_NOTE_REVISION_CONTENT_LENGTH"));
        assert!(!note_documents.contains("MAX_RICH_TEXT_PLAIN_LENGTH"));
        assert!(note_documents.contains("content = finalDocument.toStorageContent(),"));
        assert!(note_documents.contains("text = text,"));
    }

    #[test]
    fn finance_sanitizer_never_caps_persisted_collections() {
        let finance = source("com/ofairyo/gridtimer/data/FinanceModels.kt");
        assert!(!finance.contains("MAX_FINANCE_DAILY_RECORDS"));
        assert!(!finance.contains("MAX_FINANCE_MONTHLY_RECORDS"));
        assert!(!finance.contains("MAX_FINANCE_LEDGER_LINES"));
        assert!(!finance.contains("takeLast(MAX_FINANCE"));
        assert!(!finance.contains("MAX_FINANCE_ENTRY_NAME_LENGTH"));
        assert!(!finance.contains("MAX_FINANCE_ENTRY_NOTE_LENGTH"));
        assert!(!finance.contains("MAX_FINANCE_LEDGER_NOTE_LENGTH"));
        assert!(!finance.contains("MAX_FINANCE_CATEGORY_LABEL_LENGTH"));
    }

    #[test]
    fn finance_risk_cockpit_is_native_forward_looking_and_actionable() {
        let finance = source("com/ofairyo/gridtimer/data/FinanceModels.kt");
        let bridge = source("com/ofairyo/gridtimer/core/NativeOptimizerBridge.kt");
        let screen = source("com/ofairyo/gridtimer/ui/GridTimerScreen.kt");
        let ledger = source("com/ofairyo/gridtimer/ui/FinanceLedgerSection.kt");
        assert!(bridge.contains("fun buildFinanceRiskCockpitJson("));
        assert!(bridge.contains("nativeBuildFinanceRiskCockpitJson("));
        assert!(finance.contains("data class FinanceRiskCockpitSnapshot("));
        assert!(finance.contains("val riskState: FinanceRiskState = FinanceRiskState.UNKNOWN"));
        assert!(finance.contains("val reasonCode: String = \"CASHFLOW_BASELINE_MISSING\""));
        assert!(finance.contains("enum class FinanceRiskState"));
        assert!(finance.contains("val pendingRecurringReserve: Long = 0L"));
        assert!(finance.contains("fun FinanceProfile.buildFinanceRiskCockpit("));
        assert!(finance.contains("!hasDetailedFinanceData() && !hasLegacyCashflowEstimates()"));
        assert!(screen.contains("FinanceOverviewPage.COCKPIT to \"驾驶舱\""));
        assert!(screen.contains("FinanceOverviewPage.BUDGET to \"预算余量\""));
        assert!(screen.contains("FinanceOverviewPage.FORECAST to \"预测与扫描\""));
        assert!(screen.contains("收入下降 20%、支出增加 15%"));
        assert!(screen.contains("并覆盖本周期 60%"));
        assert!(screen.contains("Text(\"查看日账\""));
        assert!(screen.contains("Text(\"查看记录\""));
        assert!(screen.contains("!hasCashflowEvidence || cockpit.budgetEnvelopes.isEmpty()"));
        assert!(screen.contains("financeListState.animateScrollToItem(3)"));
        assert!(screen.contains("coverage == null -> \"无法判断\""));
        assert!(!screen.contains("coverage == null -> \"已覆盖\""));
        assert!(screen.contains("缺少必要支出基线，不能把分母为零解释成已经覆盖。"));
        assert!(screen.contains("cockpit.riskState != FinanceRiskState.UNKNOWN"));
        assert!(screen.contains("规则 v${cockpit.policyVersion}"));
        assert!(finance.contains("val nativeCode: Int"));
        assert!(!finance.contains("bucket.ordinal"));
        assert!(!finance.contains("kind.ordinal"));
        assert!(bridge.contains("?.takeIf { amount -> amount >= 0L }"));
        assert!(ledger.contains("private const val MAX_FINANCE_AMOUNT = 999_999_999L"));
    }

    #[test]
    fn finance_entries_are_revisioned_soft_deleted_and_restored_safely() {
        let models = source("com/ofairyo/gridtimer/data/Models.kt");
        let finance = source("com/ofairyo/gridtimer/data/FinanceModels.kt");
        let ledger = source("com/ofairyo/gridtimer/ui/FinanceLedgerSection.kt");
        let screen = source("com/ofairyo/gridtimer/ui/GridTimerScreen.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let bridge = source("com/ofairyo/gridtimer/core/NativeOptimizerBridge.kt");
        let view_model = source("com/ofairyo/gridtimer/ui/TimerViewModel.kt");

        assert!(models.contains("const val APP_DATA_SCHEMA_VERSION = 15"));
        assert!(
            finance
                .matches("val updatedAtEpochMillis: Long = 0L")
                .count()
                >= 3
        );
        assert!(
            finance
                .matches("val deletedAtEpochMillis: Long = 0L")
                .count()
                >= 3
        );
        assert!(finance.contains("visibleIncomes()"));
        assert!(finance.contains("visibleLiabilities()"));
        assert!(ledger.contains("softDeleteIncomeAt"));
        assert!(ledger.contains("softDeleteExpenseAt"));
        assert!(ledger.contains("softDeleteNamedAmountAt"));
        assert!(!ledger.contains("removeIncomeAt"));
        assert!(!ledger.contains("removeExpenseAt"));
        assert!(!ledger.contains("removeNamedAmountAt"));
        assert_eq!(
            3,
            ledger
                .matches("return name.isNotBlank() && preciseAmount() > 0L")
                .count()
        );
        assert!(!ledger.contains("nativeHasContent ||"));
        assert!(repository.contains("revisionOf(remoteValue) > revisionOf(localValue)"));
        assert!(repository.contains(
            "deletedAtOf(localValue) > 0L && deletedAtOf(remoteValue) <= 0L -> localValue"
        ));
        assert!(repository.contains(
            "deletedAtOf(remoteValue) > 0L && deletedAtOf(localValue) <= 0L -> remoteValue"
        ));
        assert!(repository.contains("mergeFinanceDayLedger(localLedger, remoteLedger"));
        assert!(bridge.contains("fun mergeFinanceProfileAppDataJson("));
        assert!(bridge.contains("nativeMergeFinanceProfileAppDataJson("));
        assert!(repository.contains("suspend fun restoreFinanceProfileSafely("));
        assert!(repository.contains("withContext(NonCancellable)"));
        assert!(repository.contains("AtomicFileStore.writeText(outputFile, encodedBackup)"));
        assert!(repository.contains("activeWorkspaceKey != expectedWorkspaceKey"));
        assert!(repository.contains("persistImmediately = true"));
        assert!(repository.contains("expectedWorkspaceKey = expectedWorkspaceKey"));
        assert!(repository.contains("stateDatabase.readSnapshots(expectedWorkspaceKey)"));
        assert!(repository.contains("mirrorRepairPending = !fullyPersisted"));
        assert!(view_model
            .contains("repository.restoreFinanceProfileSafely(expectedWorkspaceKey, backup)"));
        assert!(
            view_model.contains("repository.updateFinanceProfile(expectedWorkspaceKey, profile)")
        );
        assert!(view_model.contains("private val financeProfileUpdateMutex = Mutex()"));
        assert!(view_model.contains("withContext(NonCancellable)"));
        assert!(view_model.contains("latestFinanceProfileRequestByWorkspace"));
        assert!(screen.contains("onRestoreProfile = viewModel::restoreFinanceProfileSafely"));
        assert!(screen.contains("workspaceKey = activeWorkspaceKey"));
        assert!(screen.contains("onRestoreProfile(workspaceKey, restoredProfile)"));
        assert!(
            screen.contains("commitState.complete(generation, durableCommitted, committedProfile)")
        );
        assert!(screen.contains("commitState.submit(updatedProfile)"));
        assert!(screen.contains("commitState.observeUpstream(profile)"));
        assert!(
            screen.contains("File(File(appContext.filesDir, \"finance_backups\"), workspaceKey)")
        );
        assert!(screen.contains("if (result.durableCommitted)"));
        assert!(!screen.contains("commitProfileChange(mergedProfile)"));
        assert!(screen.contains("File(appContext.filesDir, \"finance_backups\")"));
        assert!(screen.contains("分享最近恢复前快照"));
        assert!(screen.contains("mergeFinanceProfilesForRestore("));
        assert!(ledger.contains("if (knownIds.add(id)) merged += row"));
        assert!(ledger.contains("settings = current.settings"));
        assert!(!ledger.contains("current.settings == FinanceSettings()"));
        assert!(screen.contains("restoredRowCount"));
        assert!(screen.contains("readFinanceBackupUtf8Limited()"));
        assert!(screen.contains("length > MAX_FINANCE_BACKUP_BYTES.toLong()"));
        assert!(screen.contains("FinanceBackupImportFailure.TOO_MANY_RECORDS"));
        assert!(finance.contains("MAX_FINANCE_BACKUP_BYTES = 8 * 1024 * 1024"));
        assert!(finance.contains("MAX_FINANCE_BACKUP_ROWS = 50_000"));
        assert!(finance.contains("validateFinanceBackupRawComplexity(raw)"));
        assert!(finance.contains("validateFinanceBackupImportShape().sanitized()"));
        assert!(finance.contains("referenceDate = effectiveReference"));
        assert!(!finance.contains("referenceDate = month.atDay(1)"));
        assert!(!finance.contains("referenceDate = LocalDate.of(year, 1, 1)"));
        assert!(bridge
            .contains("yearNetWorthSummary(profileJson: String, year: Int, throughMonth: Int)"));
        assert!(bridge.contains("?.takeIf { it.size == 5 }"));
        assert!(finance.contains("val openingMonthCode: Int = 0"));
        assert!(finance.contains("val hasCalendarYearOpening: Boolean = false"));
        assert!(ledger.contains("if (netWorthSummary.hasCalendarYearOpening)"));
        assert!(ledger.contains("if (netWorthSummary.hasComparison)"));
        assert!(finance.contains("referenceMonth: YearMonth"));
        assert!(ledger.contains("profile.yearNetWorthSummary(year, YearMonth.from(it))"));
        assert!(ledger.contains("elapsedMonthDivisor"));
        assert!(!ledger.contains("aggregate.netCashflow / 12L"));
        assert!(!ledger.contains("aggregate.netCashflow / 3L"));
        assert!(!ledger.contains("\"12 \\u4e2a\\u6708\\u62c9\\u5e73\""));
        assert!(ledger.contains("if (aggregate.incomeTotal <= 0L && aggregate.expenseTotal <= 0L)"));
        assert!(ledger.contains("targetShare.takeIf { aggregate.incomeTotal > 0L }"));
        assert!(ledger.contains("FinanceExpenseBucket.values()"));
        assert!(ledger
            .contains("if (hasBalanceSnapshot) formatAssetLiabilityRatio(summary) else \"--\""));
        assert!(
            ledger.contains("visibleAssets.filter { (_, entry) -> entry.preciseAmount() > 0L }")
        );
        assert!(ledger
            .contains("visibleLiabilities.filter { (_, entry) -> entry.preciseAmount() > 0L }"));
        assert!(ledger.contains("val hasBalanceSnapshot = recordedAssets.isNotEmpty()"));
        assert!(ledger.contains("recordedAssets.forEach { (index, entry) ->"));
        assert!(ledger.contains("recordedLiabilities.forEach { (index, entry) ->"));
        assert!(ledger.contains("if (summary.assetTotal <= 0L && summary.liabilityTotal <= 0L)"));
        assert!(finance.contains("FINANCE_ALERT_KIND_BALANCE_SHEET_RISK"));
        assert!(finance.contains("FINANCE_ALERT_KIND_STALE_MONTH_SNAPSHOT"));
        assert!(
            finance
                .matches("FINANCE_ALERT_KIND_BALANCE_SHEET_RISK -> FinanceAlert")
                .count()
                >= 2
        );
        assert!(
            finance
                .matches("FINANCE_ALERT_KIND_STALE_MONTH_SNAPSHOT -> FinanceAlert")
                .count()
                >= 2
        );
        assert!(finance.contains("按月度净流出速度折算"));
        assert!(finance.contains("fun FinanceReportSnapshot.defensiveCoverageMonths("));
        assert!(finance.contains(
            "val expectedDays = expectedRecordedDays(period, referenceDate).coerceAtLeast(1)"
        ));
        assert!(finance.contains("val defensiveCoverageUsesElapsedPeriod: Boolean"));
        assert!(finance.contains("if (!defensiveCoverageUsesElapsedPeriod)"));
        assert!(finance.contains("return period.coverageToMonths(normalizedCoverage)"));
        assert_eq!(
            1,
            finance
                .matches("defensiveCoverageUsesElapsedPeriod = false")
                .count()
        );
        assert_eq!(
            1,
            finance
                .matches("defensiveCoverageUsesElapsedPeriod = true")
                .count()
        );
        assert!(ledger.contains("formatFinanceCoverageMonths(state.defensiveCoverageMonths)"));
        assert!(screen.contains("formatDefensiveCoverageMonths(defensiveCoverageMonths)"));
        assert!(screen.contains("import java.time.LocalDate"));
        assert!(screen.contains(
            "val defensiveCoverageMonths = report.defensiveCoverageMonths(referenceDate)"
        ));
        assert!(!ledger.contains("snapshot.defensiveCoveragePeriods >="));
        assert!(!screen
            .contains("formatDefensiveCoverage(report.defensiveCoveragePeriods, report.period)"));
        assert!(screen.contains("resolvedHealthScore?.toString() ?: \"--\""));
        assert!(screen.contains("if (trend.cashflowComparisonAvailable)"));
        assert!(screen.contains("if (trend.netWorthComparisonAvailable)"));
        assert!(screen.contains("workingProfile.usesDetailedCashflowForPeriod"));
        assert!(screen.contains("风险尚未评估"));
        assert!(!finance.contains("防御余量"));
        assert!(!screen.contains("财务"));
        assert!(!ledger.contains("\\u8d22\\u52a1"));
        assert!(!screen.contains("恢复时会直接覆盖当前财务数据"));
    }

    #[test]
    fn local_store_uses_fsync_atomic_rename_and_keystore_encryption() {
        let secure_store = source("com/ofairyo/gridtimer/data/SecureLocalStore.kt");
        assert!(secure_store.contains("output.fd.sync()"));
        assert!(secure_store.contains("Os.rename"));
        assert!(secure_store.contains("AndroidKeyStore"));
        assert!(secure_store.contains("AES/GCM/NoPadding"));
        assert!(secure_store.contains("SECURE_FILE_NAME = \"sync_account.secure\""));
        assert!(secure_store.contains("SecureSyncSessionPayload"));
        assert!(secure_store.contains("writeSecurePayload(context, json, payload)"));
        assert!(secure_store.contains("validateLoadedSession(decoded.session)"));
        assert!(secure_store.contains("session.tokenId == expectedTokenId"));
        assert!(secure_store.contains("Legacy account metadata has no token binding"));
        assert!(!secure_store.contains("File(context.filesDir, METADATA_FILE_NAME)"));
    }

    #[test]
    fn repository_isolates_workspaces_and_never_rotates_invalid_primary() {
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        assert!(repository.contains("state_workspaces"));
        assert!(repository.contains("GUEST_WORKSPACE_KEY"));
        assert!(repository.contains("account_${stableWorkspaceHash(userId)}"));
        assert!(repository.contains("val primary = readPersistedCandidate(files.state)"));
        assert!(repository.contains("if (primary != null)"));
        assert!(repository.contains("AtomicFileStore.writeText(files.backup, primary.raw)"));
        assert!(!repository.contains("stateFile.copyTo(backupFile"));
        assert!(repository.contains("switchWorkspaceForSession("));
    }

    #[test]
    fn auth_preserves_unbound_legacy_evidence_without_cross_server_copy() {
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        assert!(repository.contains(
            "if (register && !current.loggedIn && activeWorkspaceKey == GUEST_WORKSPACE_KEY)"
        ));
        assert!(repository.contains("seedNewAccountWorkspaceFromGuestIfAbsent(finalSession)"));
        assert!(repository.contains("stateDatabase.readSnapshots(targetWorkspaceKey).isNotEmpty()"));
        assert!(repository.contains("stateDatabase.readSnapshots(GUEST_WORKSPACE_KEY)"));
        assert!(repository.contains("val guestDurableBeforeSeed = writeMutex.withLock"));
        assert!(repository.contains("if (!flushPersistLocked(_appData.value))"));
        assert!(repository.contains("transitionWorkspaceAndSession(finalSession)"));
        assert!(repository.contains("syncNowLocked()"));
        assert!(!repository.contains("downloadAccountDataToPhoneLocked()"));
        assert!(repository.contains("private val accountSyncMutex = Mutex()"));
        assert!(!repository.contains("allowLegacyAccountMigration"));
        assert!(!repository.contains("copyLegacyAccountWorkspaceIfNeeded"));
        assert!(repository
            .contains("A userId-only legacy workspace has no proof of which server owned it."));
        assert!(repository.contains("email = requestedEmail"));
        assert!(repository.contains("val migrationWorkspaceKey = GUEST_WORKSPACE_KEY"));
        assert!(repository.contains("owner=unbound"));
        assert!(repository.contains("migration_version=2"));
        assert!(repository.contains("global_hashes=$legacyHashes"));
        assert!(!repository.contains("migrated_to=$activeWorkspaceKey"));
    }

    #[test]
    fn workspace_transition_is_prepare_durable_commit_and_missing_initialized_state_fails_closed() {
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        assert!(repository.contains("state_initialization_evidence"));
        assert!(repository.contains("writeWorkspaceInitializationEvidence(workspaceKey)"));
        assert!(repository.contains("workspaceWasPreviouslyInitialized(workspaceKey, files)"));
        assert!(repository
            .contains("检测到工作区曾经初始化，但当前快照与镜像均缺失，已禁止重建为空数据"));
        assert!(repository
            .contains("Do not manufacture an \"already initialized\" marker on a true first"));
        assert!(repository.contains("loadPersistedDataForWorkspace(targetWorkspaceKey)"));
        assert!(repository.contains("persistToWorkspace(targetWorkspaceKey, resolved)"));
        assert!(repository.contains("commitPreparedWorkspaceLocked(prepared)"));
        assert!(repository
            .contains("Identity-changing workspace switch requires an atomic session transition."));
        let transition = repository
            .find("private suspend fun transitionWorkspaceAndSession")
            .expect("atomic transition helper");
        let transition_body = &repository[transition..];
        let prepare = transition_body
            .find("prepareWorkspaceLocked(targetWorkspaceKey)")
            .expect("prepare target");
        let persist_session = transition_body
            .find("persistSyncSession(session)")
            .expect("persist matching session");
        let commit = transition_body
            .find("commitPreparedWorkspaceLocked(prepared)")
            .expect("commit target");
        assert!(prepare < persist_session && persist_session < commit);
        assert!(transition_body.contains("publishUndurableSyncFailure()"));
        let logout = repository
            .find("val localLogoutCommitted = writeMutex.withLock")
            .expect("logout transaction");
        let logout_body = &repository[logout..transition];
        assert!(
            logout_body
                .find("prepareWorkspaceLocked(guestWorkspaceKey)")
                .unwrap()
                < logout_body
                    .find("SecureSyncSessionStore.persistAfterLogout")
                    .unwrap()
        );
        assert!(
            logout_body
                .find("SecureSyncSessionStore.persistAfterLogout")
                .unwrap()
                < logout_body.find("commitPreparedWorkspaceLocked").unwrap()
        );
    }

    #[test]
    fn missing_initialized_workspace_recovers_only_from_valid_account_download() {
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        assert!(repository.contains("canRestoreMissingInitializedWorkspaceFromAccount"));
        assert!(repository.contains(
            "persistenceWriteBlockedReason == MISSING_INITIALIZED_WORKSPACE_SNAPSHOT_MESSAGE"
        ));

        let sync_start = repository
            .find("private suspend fun syncNowLocked(")
            .expect("normal account sync path");
        let sync_end = repository[sync_start..]
            .find("suspend fun uploadLocalDataToAccount()")
            .map(|offset| sync_start + offset)
            .expect("bounded normal account sync path");
        let sync_body = &repository[sync_start..sync_end];
        let recovery_route = sync_body
            .find("if (canRestoreMissingInitializedWorkspaceFromAccount())")
            .expect("missing local state must route to account download");
        let generic_read_only_gate = sync_body
            .find("if (reportPersistenceReadOnly())")
            .expect("normal read-only gate");
        assert!(recovery_route < generic_read_only_gate);
        assert!(
            sync_body.contains("downloadAccountDataToPhoneLocked(allowDestructiveReplace = false)")
        );

        let download_start = repository
            .find("private suspend fun downloadAccountDataToPhoneLocked(")
            .expect("account download path");
        let download_end = repository[download_start..]
            .find("fun flushNowBlocking(")
            .map(|offset| download_start + offset)
            .expect("bounded account download path");
        let download_body = &repository[download_start..download_end];
        assert!(download_body.contains(
            "val missingWorkspaceRecovery = canRestoreMissingInitializedWorkspaceFromAccount()"
        ));
        assert!(
            download_body.contains("if (!missingWorkspaceRecovery && reportPersistenceReadOnly())")
        );
        assert!(download_body.contains("if (!missingWorkspaceRecovery)"));
        assert!(download_body.contains("check(persistNow(\"account_download_before_request\"))"));
        assert!(download_body.contains("allowMissingWorkspaceRecovery = missingWorkspaceRecovery"));

        let apply_start = repository
            .find("private suspend fun applyAccountSnapshotIfVisible(")
            .expect("account snapshot application helper");
        let apply_end = repository[apply_start..]
            .find("private fun historyDeletionSummaryText(")
            .map(|offset| apply_start + offset)
            .expect("bounded account snapshot application helper");
        let apply_body = &repository[apply_start..apply_end];
        let decode = apply_body
            .find("val received = decodeResult.data?.sanitized()")
            .expect("validated remote decode");
        let durable_write = apply_body
            .find("persistToWorkspace(activeWorkspaceKey, applied)")
            .expect("durable recovered snapshot write");
        let clear_guard = apply_body
            .find("persistenceWriteBlockedReason = null")
            .expect("missing-snapshot guard clear");
        let publish_memory = apply_body
            .find("_appData.value = applied")
            .expect("recovered snapshot memory publish");
        assert!(decode < durable_write && durable_write < publish_memory);
        assert!(durable_write < clear_guard);
        assert!(apply_body
            .contains("val effectiveForceReplace = forceReplace || recoveringMissingWorkspace"));
        assert!(apply_body.contains("recoveredMissingWorkspace = true"));
        assert!(apply_body.contains(
            "Validated account snapshot could not be durably stored; fail-closed state remains active."
        ));
        assert!(repository.contains("已从账户恢复数据并重建本机安全快照"));
        assert!(repository.contains("private fun updateTerminalSyncSession"));
        assert!(repository.contains("private fun publishUndurableSyncFailure"));
        assert!(repository.contains("lastMessage = \"账户同步状态保存失败，请再次同步\""));
    }

    #[test]
    fn account_snapshot_capability_quota_and_baseline_contract_preserve_local_data() {
        let models = source("com/ofairyo/gridtimer/data/Models.kt");
        let bridge = source("com/ofairyo/gridtimer/core/NativeOptimizerBridge.kt");
        let secure = source("com/ofairyo/gridtimer/data/SecureLocalStore.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let media = source("com/ofairyo/gridtimer/data/AccountMediaSync.kt");
        assert!(models.contains("val baselineMergeRequired: Boolean = false"));
        assert!(models.contains("val currentCommitted: Boolean = false"));
        assert!(models.contains("val snapshotHistoryProjectedBytes: Long = 0L"));
        assert!(models.contains("val syncPayloadUsageBytes: Long = 0L"));
        assert!(models.contains("val appDataProjectedBytes: Long = 0L"));
        assert!(bridge.contains(
            "serverInstanceId: String,\n        accountNamespace: String,\n        workspaceId: String,\n        workspaceProof: String"
        ));
        assert!(secure.contains("AccountSyncCheckpoint"));
        assert!(secure.contains("val accountSyncCheckpoints: List<AccountSyncCheckpoint>"));
        assert!(secure.contains("restoreAccountCheckpoint("));
        assert!(secure.contains("SecureRandom().nextBytes(bytes)"));
        assert!(repository.contains("result.currentCommitted"));
        assert!(repository.contains("result.mode == \"baseline_required\""));
        assert!(repository.contains("result.currentGeneration == 0L"));
        assert!(repository.contains("forceReplace = exactRestoreRequired"));
        assert!(repository.contains("allowDestructiveReplace"));
        assert!(repository.contains("workspace_proof_invalid"));
        assert!(repository.contains("workspaceProof = \"\""));
        assert!(repository.contains("snapshot_history_quota_exceeded"));
        assert!(repository.contains("sync_payload_quota_exceeded"));
        assert!(repository.contains("app_data_quota_exceeded"));
        assert!(repository.contains("!result.retryable && !result.currentCommitted"));
        assert!(media.contains("status == 507"));
        assert!(media.contains("quotaRejected = true"));
        assert!(media.contains("!response.retryable && !response.currentCommitted"));
        assert!(repository.contains("return result.mode == \"restore_required\""));
        assert!(repository.contains("已合并工作区基线并保存恢复凭据，本机离线数据未被覆盖"));
    }

    #[test]
    fn media_sync_validates_hashes_and_preserves_conflicts() {
        let media = source("com/ofairyo/gridtimer/data/AccountMediaSync.kt");
        assert!(media.contains("/v1/media/manifest"));
        assert!(media.contains("/v1/media/upload"));
        assert!(media.contains("/v1/media/download"));
        assert!(media.contains("MAX_MEDIA_BYTES = 16L * 1024L * 1024L"));
        assert!(media.contains("Media digest mismatch"));
        assert!(media.contains("conflicts += 1"));
        assert!(media.contains("AtomicFileStore.writeBytes(target, bytes)"));
        assert!(media.contains("binding: AuthenticatedAccountBinding"));
        assert!(media.contains("requireBoundResponseIdentity("));
        assert!(media.contains("Media response token owner mismatch."));
        assert!(media.contains("Media response token id mismatch."));
        assert!(media.contains("Media response server instance mismatch."));
        assert!(media.contains("Media response account namespace mismatch."));
        let response_binding = media
            .find("val response = json.decodeFromString<MediaDownloadResponse>(raw)")
            .expect("media download response must be decoded");
        let local_publish = media
            .find("AtomicFileStore.writeBytes(target, bytes)")
            .expect("media download must publish atomically");
        assert!(response_binding < local_publish);
    }

    #[test]
    fn authenticated_account_identity_is_namespace_scoped_and_response_bound() {
        let models = source("com/ofairyo/gridtimer/data/Models.kt");
        let secure = source("com/ofairyo/gridtimer/data/SecureLocalStore.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let identity_contract =
            source("com/ofairyo/gridtimer/data/WorkspaceIdentityRebindContract.kt");
        let media = source("com/ofairyo/gridtimer/data/AccountMediaSync.kt");
        assert!(models.contains("val serverInstanceId: String = \"\""));
        assert!(models.contains("val accountNamespace: String = \"\""));
        assert!(models.contains("internal data class AuthenticatedAccountBinding("));
        assert!(models.contains("gridtimer-account-namespace-v1\\u0000"));
        assert!(models.contains("ByteOrder.LITTLE_ENDIAN"));
        assert!(models.contains("putLong(bytes.size.toLong())"));
        assert!(secure.contains("namespace binding is incomplete or malformed"));
        assert!(secure
            .contains("accountNamespace == accountNamespaceIdentifier(serverInstanceId, userId)"));
        assert!(models.contains("internal fun accountWorkspaceStorageKey("));
        assert!(repository
            .contains("accountWorkspaceStorageKey(serverInstanceId, accountNamespace, userId)"));
        assert!(repository.contains("private fun bindAuthenticatedResponse("));
        assert!(repository.contains("return authenticatedAccountBinding(session)"));
        assert!(repository.contains("WorkspaceIdentityRebindContract.bindAuthenticatedResponse("));
        assert!(identity_contract.contains("result.tokenId == expected.tokenId"));
        assert!(identity_contract.contains("responseServerInstanceId == expected.serverInstanceId"));
        assert!(identity_contract.contains("responseAccountNamespace == expected.accountNamespace"));
        assert!(
            identity_contract.contains("responseAccountNamespace == accountNamespaceIdentifier(")
        );
        assert!(repository.contains("authenticatedAccountNamespace == accountNamespaceIdentifier("));
        assert!(repository.contains("allowNamespaceBootstrap = true"));
        assert!(repository.contains("allowNamespaceBootstrap = false"));
        assert!(!repository.contains("result.userId.ifBlank"));
        assert!(!repository.contains("result.tokenId.ifBlank"));
        assert!(!repository.contains("result.token.ifBlank"));
        assert!(repository.contains("binding = binding"));
        assert!(repository.contains("workspaceKey == workspaceKeyForSession(session)"));
        assert!(media.contains("val tokenId: String = \"\""));
        assert!(media.contains("val serverInstanceId: String = \"\""));
        assert!(media.contains("val accountNamespace: String = \"\""));
        assert!(media.contains("Media response account namespace derivation mismatch."));
    }

    #[test]
    fn workspace_identity_rebind_pins_local_storage_and_commits_only_after_durable_merge() {
        let models = source("com/ofairyo/gridtimer/data/Models.kt");
        let secure = source("com/ofairyo/gridtimer/data/SecureLocalStore.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let identity_contract =
            source("com/ofairyo/gridtimer/data/WorkspaceIdentityRebindContract.kt");
        assert!(models.contains("val workspaceStorageKey: String = \"\""));
        assert!(models.contains("val workspaceIdentityRebound: Boolean = false"));
        assert!(secure.contains("workspaceStorageKey = checkpoint.workspaceStorageKey"));
        assert!(secure.contains("workspaceStorageKey = workspaceStorageKey"));
        assert!(secure.contains("checkpointWorkspaceStorageKey(checkpoint) == currentStorageKey"));
        assert!(secure.contains("validateWorkspaceStorageKey(session)"));
        assert!(secure.contains("accountWorkspaceKeyRegex.matches(session.workspaceStorageKey)"));
        assert_eq!(
            1,
            repository
                .matches("allowWorkspaceIdentityRebind = true")
                .count()
        );
        assert_eq!(
            2,
            repository
                .matches("allowWorkspaceIdentityRebind = false")
                .count()
        );
        assert!(
            identity_contract.contains("val validIdentityRebind = allowWorkspaceIdentityRebind")
        );
        assert!(identity_contract.contains("result.workspaceIdentityRebound"));
        assert!(identity_contract.contains("!result.retryable"));
        assert!(identity_contract
            .contains("workspaceIdentityNamespaceIdRegex.matches(working.workspaceProof)"));
        assert!(identity_contract
            .contains("workspaceIdentityNamespaceIdRegex.matches(result.restoreReceipt)"));
        assert!(identity_contract.contains("working.acknowledgedGeneration == 0L"));
        assert!(identity_contract.contains("working.restoreReceipt.isBlank()"));
        assert!(identity_contract.contains("workspaceStorageKey = if (validIdentityRebind)"));
        assert!(
            identity_contract.contains("activeWorkspaceKey == boundWorkspaceStorageKey(working)")
        );
        assert!(repository.contains("if (result.workspaceIdentityRebound && !snapshotDurable)"));
        assert!(repository.contains("工作区身份迁移未能安全写入，已保留原身份和本机数据"));
        assert!(repository
            .contains("accountRestoreApplied = result.restoreRequired && snapshotDurable"));
        assert!(repository.contains("internal object AccountSnapshotMerge"));
        assert!(repository.contains(
            "mergeAccountSnapshotWithCanonicalEngine(\n                    _appData.value,\n                    received"
        ));
        assert!(repository.contains("ACCOUNT_WORKSPACE_KEY_REGEX"));
        assert!(identity_contract.contains("\"workspace_binding_mismatch\""));
        assert!(identity_contract.contains("\"workspace_identity_rebind_invalid\""));
        assert!(identity_contract.contains(
            "服务器身份已变化，自动迁移仅适用于第0代安全工作区。本机数据已保留，请退出后重新登录，再使用“下载账户数据”。"
        ));
        assert_eq!(
            3,
            repository
                .matches("workspaceIdentityBoundaryStatusMessage(result.mode)")
                .count()
        );
    }

    #[test]
    fn app_export_contains_real_note_media() {
        let exporter = source("com/ofairyo/gridtimer/diagnostics/DiagnosticsExporter.kt");
        assert!(exporter.contains("note_media/manifest.tsv"));
        assert!(exporter.contains("writeZipFileEntry"));
        assert!(exporter.contains("database/app_state.db"));
        assert!(exporter.contains("createVerifiedBackup"));
        assert!(exporter.contains("readFrozenWorkspaceAttachmentReferences(databaseBackup)"));
        assert!(exporter.contains("FROM current_snapshot"));
        assert!(exporter.contains("FROM snapshot_history"));
        assert!(exporter.contains("FROM snapshot_quarantine"));
        assert!(exporter.contains("observed_sha256 AS sha256"));
        assert!(exporter.contains(
            "workspace_key\\tsnapshot_source\\trevision\\tnote_id\\tnote_revision_id\\tattachment_id"
        ));
        assert!(exporter.contains("capturedByCanonicalPath"));
        assert!(exporter.contains("capturedBySha256"));
        assert!(exporter.contains("private val strictPersistedJson = Json"));
        assert!(exporter.contains("if (schemaVersion == APP_DATA_SCHEMA_VERSION)"));
        assert!(exporter.contains("strictPersistedJson.decodeFromString<AppData>(raw)"));
        assert!(exporter.contains("conservativeWorkspaceKeys += workspaceKey"));
        assert!(exporter.contains("val bytes = validFile.readBytes()"));
        assert!(exporter.contains("val digest = sha256(bytes)"));
        assert!(exporter.contains("writeZipBytesEntry("));
        assert!(exporter.contains("entryName = \"note_media/blobs/$digest\""));
        assert!(!exporter.contains("sha256(validFile)"));
    }

    #[test]
    fn data_export_uses_unique_verified_atomic_zip_publication() {
        let exporter = source("com/ofairyo/gridtimer/diagnostics/DiagnosticsExporter.kt");
        assert!(exporter.contains("import com.ofairyo.gridtimer.data.AtomicFileStore"));
        assert!(exporter.contains("import java.util.UUID"));
        assert!(exporter.contains("DateTimeFormatter.ofPattern(\"yyyyMMdd_HHmmss\", Locale.ROOT)"));

        let export_start = exporter
            .find("fun exportAppData(")
            .expect("data export entry point");
        let export_end = exporter[export_start..]
            .find("fun recordDiagnosticLog(")
            .map(|offset| export_start + offset)
            .expect("bounded data export entry point");
        let export_body = &exporter[export_start..export_end];
        assert!(export_body.contains(
            "grid_timer_data_${fileTimestampFormatter.format(now)}_${UUID.randomUUID()}.zip"
        ));
        assert!(export_body.contains("check(!file.exists())"));
        assert!(
            export_body.contains("File.createTempFile(\".${file.name}.\", \".tmp\", directory)")
        );
        assert!(export_body.contains(
            "val databaseBackup = File(directory, \".${file.name}.app_state.db\")\n            try {\n                val eventLog"
        ));
        assert!(export_body.contains("ZipOutputStream(temporaryZip.outputStream().buffered()).use"));
        assert!(!export_body.contains("ZipOutputStream(file.outputStream()"));

        let zip_write = export_body
            .find("ZipOutputStream(temporaryZip.outputStream().buffered()).use")
            .expect("ZIP must be written only to its working file");
        let verification = export_body
            .find("verifyExportZip(\n                    file = temporaryZip")
            .expect("closed working ZIP must be verified");
        let collision_gate = export_body
            .find("Data export destination appeared before publication.")
            .expect("publication must not replace an existing export");
        let publication = export_body
            .find("AtomicFileStore.replaceWithSyncedFile(file, temporaryZip)")
            .expect("verified ZIP must be published atomically");
        assert!(zip_write < verification);
        assert!(verification < collision_gate && collision_gate < publication);
        assert!(export_body.contains(
            "                    }\n                }\n                verifyExportZip("
        ));

        let cleanup = &export_body[publication..];
        assert!(cleanup.contains("finally {"));
        assert!(cleanup.contains("temporaryZip.delete()"));
        assert!(cleanup.contains("databaseBackup.delete()"));
        assert!(cleanup.contains("${databaseBackup.path}-journal"));
        assert!(cleanup.contains("${databaseBackup.path}-wal"));
        assert!(cleanup.contains("${databaseBackup.path}-shm"));
    }

    #[test]
    fn malformed_pending_import_export_preserves_all_workspace_evidence() {
        let media_store = source("com/ofairyo/gridtimer/data/NoteMediaStore.kt");
        let exporter = source("com/ofairyo/gridtimer/diagnostics/DiagnosticsExporter.kt");

        let workspace_scan_start = media_store
            .find("internal fun exportEvidenceWorkspaceKeys(")
            .expect("read-only note-media workspace inventory");
        let workspace_scan_end = media_store[workspace_scan_start..]
            .find("internal fun <T> withWorkspaceExportEvidence(")
            .map(|offset| workspace_scan_start + offset)
            .expect("bounded note-media workspace inventory");
        let workspace_scan = &media_store[workspace_scan_start..workspace_scan_end];
        assert!(workspace_scan.contains("File(context.filesDir, NOTE_MEDIA_DIR).canonicalFile"));
        assert!(workspace_scan.contains("safeWorkspaceKey.matches(workspaceKey)"));
        assert!(workspace_scan.contains("canonical.parentFile == root"));
        assert!(workspace_scan.contains("root.listFiles()"));
        assert!(!workspace_scan.contains("mkdirs()"));

        let evidence_scan_start = workspace_scan_end;
        let evidence_scan_end = media_store[evidence_scan_start..]
            .find("fun mediaDirectory(")
            .map(|offset| evidence_scan_start + offset)
            .expect("bounded pending-journal evidence scan");
        let evidence_scan = &media_store[evidence_scan_start..evidence_scan_end];
        assert!(evidence_scan.contains("): T = withWorkspaceMediaLock(workspaceKey) {"));
        assert!(evidence_scan.contains("entry.name == PENDING_IMPORT_DIR"));
        assert!(evidence_scan.contains("rawPendingJournalFiles += NoteMediaExportFileEvidence("));
        assert!(evidence_scan.contains("pendingImportJournalIsWellFormedForExport("));
        assert!(evidence_scan.contains("malformedPendingJournalCount += 1"));
        assert!(evidence_scan.contains("if (malformedPendingJournalCount > 0)"));
        assert!(evidence_scan
            .contains(".filter { entry -> entry.name != PENDING_IMPORT_DIR && entry.isFile }"));
        assert!(evidence_scan.contains("canonicalBlob.parentFile != mediaDirectory"));
        assert!(evidence_scan.contains("directBlobFiles = directBlobFiles"));
        assert!(evidence_scan.contains("rawPendingJournalFiles = rawPendingJournalFiles.toList()"));
        assert!(!evidence_scan.contains("mkdirs()"));
        assert!(!evidence_scan.contains(".delete("));

        let validator_start = media_store
            .find("private fun pendingImportJournalIsWellFormedForExport(")
            .expect("bounded pending-journal validator");
        let validator_end = media_store[validator_start..]
            .find("private fun readPendingImports(")
            .map(|offset| validator_start + offset)
            .expect("normal pending-import scan remains separate");
        let validator = &media_store[validator_start..validator_end];
        assert!(validator.contains("journalFile.length() in 1L..MAX_PENDING_IMPORT_JOURNAL_BYTES"));
        assert!(validator.contains("pendingImportJson.decodeFromString<PendingNoteMediaImport>"));
        assert!(validator.contains("referencedBlob.parentFile == mediaDirectory"));
        assert!(validator.contains("journalFile.canonicalFile == expectedJournal.canonicalFile"));
        assert!(validator.contains("}.isSuccess"));

        let export_start = exporter
            .find("private fun writeWorkspaceMedia(")
            .expect("note-media export writer");
        let export_end = exporter[export_start..]
            .find("private fun StringBuilder.appendMediaManifestRow(")
            .map(|offset| export_start + offset)
            .expect("bounded note-media export writer");
        let export_body = &exporter[export_start..export_end];
        assert!(export_body.contains(
            "val referencesByWorkspace = inventory.references.groupBy(WorkspaceAttachmentReference::workspaceKey)"
        ));
        assert!(export_body.contains(
            "val evidenceWorkspaceKeys = NoteMediaStore.exportEvidenceWorkspaceKeys(context)"
        ));
        assert!(export_body.contains("inventory.conservativeWorkspaceKeys +"));
        assert!(export_body.contains("evidenceWorkspaceKeys\n                ).sorted()"));
        assert!(export_body.contains(
            "NoteMediaStore.withWorkspaceExportEvidence(context, workspaceKey) { exportEvidence ->"
        ));
        assert!(export_body.contains("snapshotSource = \"pending-journal-conservative\""));
        assert!(export_body.contains("mode=all-direct-blobs-and-raw-journals"));
        assert!(export_body.contains("exportEvidence.directBlobFiles.forEachIndexed"));
        assert!(export_body.contains("exportEvidence.rawPendingJournalFiles.forEachIndexed"));
        assert!(export_body.contains("snapshotSource = \"pending-journal-raw\""));
        assert!(export_body
            .contains("note_media/pending_journals/$workspaceKey/${index}_$journalDigest.journal"));
        assert!(export_body.contains("writeZipFileEvidenceEntry("));

        let add_all_blobs = export_body
            .find("exportEvidence.directBlobFiles.forEachIndexed")
            .expect("all direct blobs must join conservative references");
        let write_blobs = export_body
            .find("references.forEach referenceLoop@")
            .expect("normal blob inventory writer remains authoritative");
        let write_raw_journals = export_body
            .find("exportEvidence.rawPendingJournalFiles.forEachIndexed")
            .expect("raw pending journals must be exported");
        assert!(add_all_blobs < write_blobs && write_blobs < write_raw_journals);

        let evidence_writer_start = exporter
            .find("private fun writeZipFileEvidenceEntry(")
            .expect("streaming raw-evidence ZIP writer");
        let evidence_writer_end = exporter[evidence_writer_start..]
            .find("private fun requireSafeZipEntryName(")
            .map(|offset| evidence_writer_start + offset)
            .expect("bounded raw-evidence ZIP writer");
        let evidence_writer = &exporter[evidence_writer_start..evidence_writer_end];
        assert!(evidence_writer.contains("requireSafeZipEntryName(entryName)"));
        assert!(evidence_writer.contains("file.inputStream().buffered().use"));
        assert!(evidence_writer.contains("messageDigest.update(buffer, 0, read)"));
        assert!(evidence_writer.contains("zipStream.write(buffer, 0, read)"));
        assert!(evidence_writer.contains("size += read.toLong()"));
        assert!(!evidence_writer.contains("readBytes()"));

        let zip_safety_start = evidence_writer_end;
        let zip_safety_end = exporter[zip_safety_start..]
            .find("private fun verifyExportZip(")
            .map(|offset| zip_safety_start + offset)
            .expect("bounded ZIP path validator");
        let zip_safety = &exporter[zip_safety_start..zip_safety_end];
        assert!(zip_safety.contains("!entryName.startsWith('/')"));
        assert!(zip_safety.contains("'\\\\' !in entryName"));
        assert!(zip_safety.contains(
            "segments.all { segment -> segment.isNotBlank() && segment != \".\" && segment != \"..\" }"
        ));

        let verification = &exporter[zip_safety_end..];
        assert!(verification.contains("PENDING_JOURNAL_ZIP_ENTRY_REGEX.matches(entry.name)"));
        assert!(verification.contains("archive.getInputStream(entry).buffered().use"));
        assert!(verification.contains("messageDigest.update(buffer, 0, read)"));
        assert!(verification.contains("messageDigest.digest().toHexString() == expectedDigest"));
    }

    #[test]
    fn sqlite_is_authoritative_durable_and_has_verified_history_backups() {
        let database = source("com/ofairyo/gridtimer/data/AppStateDatabase.kt");
        assert!(database.contains("setWriteAheadLoggingEnabled(true)"));
        assert!(database.contains("setForeignKeyConstraintsEnabled(true)"));
        assert!(database.contains("PRAGMA synchronous=FULL"));
        assert!(database.contains("CREATE TABLE current_snapshot"));
        assert!(database.contains("CREATE TABLE snapshot_history"));
        assert!(database.contains("CREATE TABLE IF NOT EXISTS snapshot_quarantine"));
        assert!(database.contains("const val DATABASE_VERSION = 4"));
        assert!(database.contains("stored_sha256 TEXT NOT NULL"));
        assert!(database.contains("observed_sha256 TEXT NOT NULL"));
        assert!(database.contains("envelope_sha256 TEXT NOT NULL"));
        assert!(database.contains("stored_envelope_sha256 TEXT NOT NULL"));
        assert!(database.contains("snapshotEnvelopeSha256("));
        assert!(database.contains("legacy_envelope_unverified"));
        assert!(database.contains("quarantineUnverifiedCurrentInTransaction"));
        assert!(database.contains("readQuarantinedCurrentSnapshots"));
        assert!(database.contains("fun sealLegacyCurrentSnapshot("));
        assert!(database.contains("fun currentSnapshotMatches("));
        assert!(database.contains("legacy.raw != appDataJson"));
        assert!(database.contains("workspace_key = ? AND envelope_sha256 = ''"));
        assert!(database.contains("includeHistory = includeHistory"));
        let write_snapshot_start = database
            .find("fun writeSnapshot(")
            .expect("SQLite snapshot writer");
        let backup_start = database[write_snapshot_start..]
            .find("fun createVerifiedBackup(")
            .map(|offset| write_snapshot_start + offset)
            .expect("snapshot writer must be bounded by backup API");
        let write_snapshot = &database[write_snapshot_start..backup_start];
        assert!(write_snapshot.contains("includeHistory = false"));
        assert!(database.contains("if (includeHistory) {"));
        assert!(database.contains("Snapshot digest mismatch could not be preserved in quarantine."));
        assert!(database.contains("Quarantined snapshot source row was not removed atomically."));
        assert!(database.contains("cursor.toStoredSnapshot(\"sqlite-quarantine:$id\")"));
        assert!(database.contains("FROM main.snapshot_quarantine"));
        assert!(
            database.contains("Database backup contains an invalid quarantined snapshot digest.")
        );
        assert!(database.contains("MIN_HISTORY_SNAPSHOTS = 100"));
        assert!(database.contains("HISTORY_RETENTION_MILLIS = 90L"));
        assert!(database.contains("PRAGMA quick_check(1)"));
        assert!(database.contains("snapshot digest mismatch"));
        assert!(database.contains("ATTACH DATABASE"));
        assert!(database.contains("QuarantineDatabaseErrorHandler"));
        assert!(database.contains("database_quarantine"));
        assert!(database.contains("quarantine_manifest.tsv"));
        assert!(database.contains("sha256(source)"));
        assert!(!database.contains("deleteDatabase"));
        assert!(!database.contains("DefaultDatabaseErrorHandler"));
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        assert!(repository.contains("stateDatabase.writeSnapshot("));
        assert!(
            repository.contains("private fun loadPersistedDataForWorkspace(workspaceKey: String)")
        );
        assert!(repository.contains("stateDatabase.readSnapshots(workspaceKey)"));
        assert!(repository.contains("loadPersistedDataForWorkspace(activeWorkspaceKey)"));
        assert!(repository.contains("stateDatabase.workspaceKeys()"));
        assert!(repository.contains("stateDatabase.hasQuarantinedCurrentSnapshot(workspaceKey)"));
        assert!(repository.contains("canSelfHealQuarantinedCurrent"));
        assert!(repository.contains("stateDatabase.sealLegacyCurrentSnapshot("));
        assert!(repository.contains("selectedMatchesCorroboratedUnverifiedCurrent"));
        assert!(repository.contains("selected.raw == databaseUnverifiedCurrent.raw"));
        assert!(repository.contains("private fun repairVerifiedRecoveryCandidate("));
        assert!(repository.contains("Recovery snapshot did not verify after SQLite repair."));
        assert!(repository.contains("val recoveryBarrierDetected ="));
        assert!(repository.contains("repairVerifiedRecoveryCandidate(workspaceKey, selected)"));
        let persist_start = repository
            .find("private suspend fun persistToWorkspace(")
            .expect("workspace persistence helper");
        let repair_start = repository[persist_start..]
            .find("private fun repairVerifiedRecoveryCandidate(")
            .map(|offset| persist_start + offset)
            .expect("recovery repair helper must bound workspace persistence");
        let persist_body = &repository[persist_start..repair_start];
        let sqlite_commit = persist_body
            .find("stateDatabase.writeSnapshot(")
            .expect("authoritative SQLite commit");
        let mirror_refresh = persist_body
            .find("runCatching {")
            .expect("best-effort recovery mirror refresh");
        assert!(sqlite_commit < mirror_refresh);
        assert!(persist_body.contains("SQLite committed but a recovery mirror refresh failed."));
        assert!(persist_body
            .contains("Primary SQLite snapshot committed; recovery mirror refresh is deferred."));
        assert!(!repository.contains("unverifiedCurrentOwnershipCorroborated"));
        let chooser_start = repository
            .find("private fun chooseAuthoritativeOrRecoveryCandidate(")
            .expect("candidate chooser");
        let safer_start = repository[chooser_start..]
            .find("private fun chooseSaferPersistedCandidate(")
            .map(|offset| chooser_start + offset)
            .expect("safer candidate comparator");
        let chooser = &repository[chooser_start..safer_start];
        assert!(chooser.contains("source == \"sqlite-current\""));
        assert!(!chooser.contains("source.startsWith(\"json-primary:\")"));
        assert!(repository.contains("stateDatabase.hasUntrustedQuarantineEvidence()"));
        assert!(repository.contains("persistNow(\"slot_start\")"));
        assert!(repository.contains("persistNow(\"session_delete\")"));
        assert!(repository.contains("persistNow(\"archive_delete\")"));
        let restore = repository
            .split("    suspend fun restoreArchivedTask(")
            .nth(1)
            .unwrap()
            .split("    suspend fun deleteSession(")
            .next()
            .unwrap();
        assert!(restore.contains("persistImmediately = true"));
        assert!(restore.contains("publishAfterDurable = true"));
        assert!(restore.contains("expectedWorkspaceKey = expectedWorkspaceKey"));
        assert!(restore.contains("archive.restore.result"));
        assert!(!repository.contains("persistNow(\"note_folder_delete\")"));
        assert!(!repository.contains("persistNow(\"note_restore\")"));
        assert!(repository.contains("reason: String = \"note_delete_permanent\""));
        assert!(repository.contains("expectedWorkspaceKey = expectedWorkspaceKey,\n                persistImmediately = true"));
        assert!(!repository.contains("persistNow(\"note_trash_empty\")"));
        assert!(!repository.contains("maxCount = MAX_NOTE_REVISION_COUNT"));
        assert!(!repository.contains("base.take(MAX_NOTE_REVISION_COUNT)"));
    }

    #[test]
    fn legacy_migration_failure_does_not_block_verified_snapshot_load() {
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let load_start = repository
            .find("private suspend fun loadFromDisk()")
            .expect("repository startup loader");
        let load_end = repository[load_start..]
            .find("private fun workspaceFiles(workspaceKey: String)")
            .map(|offset| load_start + offset)
            .expect("bounded repository startup loader");
        let load_body = &repository[load_start..load_end];
        let migration = load_body
            .find("migrateLegacyStateOnce()")
            .expect("legacy migration call");
        let verified_load = load_body
            .find("loadPersistedData() ?: AppData.default()")
            .expect("verified snapshot load call");
        assert!(migration < verified_load);
        assert!(load_body
            .contains("Legacy state migration failed; continuing with verified snapshot loading."));
        assert!(!load_body.contains(
            "migrateLegacyStateOnce()\n                    loadPersistedData() ?: AppData.default()"
        ));
        assert!(repository.contains("loadVerifiedFileRecoveryAfterReadFailure()"));
        assert!(repository.contains("本地数据库读取异常，已使用经过校验的恢复副本，写入暂缓"));
    }

    #[test]
    fn stable_timer_sessions_preserve_fact_times_and_use_logical_revisions() {
        let models = source("com/ofairyo/gridtimer/data/Models.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        assert!(models.contains("val activeRunId: String = \"\""));
        assert!(models.contains("gridtimer-run-v1\\u0000$slotId\\u0000$runningSinceEpochMillis"));
        assert!(models.contains("$activeRunId-focus-${cycleIndex.coerceAtLeast(0)}"));
        assert!(models.contains("val updatedAtEpochMillis: Long = 0L"));
        assert!(models.contains("matching.maxByOrNull(TimerSession::updatedAtEpochMillis)"));
        assert!(repository.contains("TimerSession::updatedAtEpochMillis"));
        assert!(repository.contains("updatedAtEpochMillis = nextLogicalRevision("));
        assert!(!repository.contains(
            "session.copy(\n                    endedAtEpochMillis = nextLogicalRevision("
        ));
        assert!(repository.contains("NoteRevisionSnapshot::updatedAtEpochMillis"));
        assert!(repository.contains("ArchivedTask::updatedAtEpochMillis"));
        assert!(!repository.contains("capturedAtEpochMillis = nextLogicalRevision("));
        assert!(!repository.contains("archivedAtEpochMillis = nextLogicalRevision("));
        assert!(!repository.contains("maxOf(deletedAt, updatedRevision)"));
    }

    #[test]
    fn restore_generation_barrier_is_durable_before_media_or_follow_up() {
        let media = source("com/ofairyo/gridtimer/data/AccountMediaSync.kt");
        let models = source("com/ofairyo/gridtimer/data/Models.kt");
        let bridge = source("com/ofairyo/gridtimer/core/NativeOptimizerBridge.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        assert!(models.contains("val restoreReceipt: String = \"\""));
        assert!(models.contains("val workspaceId: String = \"\""));
        assert!(models.contains("val workspaceProof: String = \"\""));
        assert!(models.contains("val baselineMergeRequired: Boolean = false"));
        assert!(bridge.contains(
            "workspaceId: String,\n        workspaceProof: String,\n        appDataJson: String"
        ));
        assert!(media.contains("val acknowledgedGeneration: Long"));
        assert!(media.contains("val restoreReceipt: String"));
        assert!(media.contains("status == HttpURLConnection.HTTP_CONFLICT"));
        assert!(media.contains("if (deleteResult.restoreRequired)"));
        assert!(media.contains("if (uploadResult.restoreRequired)"));
        assert!(repository.contains("if (snapshotDurable && !result.restoreRequired)"));
        assert!(repository
            .contains("accountRestoreApplied = result.restoreRequired && snapshotDurable"));
        assert!(repository
            .contains("(!decodedSnapshot.hasVisibleData || result.restoreReceipt.isBlank())"));
        assert!(repository.contains("if (result.restoreRequired) result.restoreReceipt else \"\""));
        assert!(repository.contains("if (!updateTerminalSyncSession(finalSession))"));
        let terminal_update = repository
            .find("private fun updateTerminalSyncSession")
            .expect("terminal sync-session commit helper");
        let terminal_body = &repository[terminal_update..];
        assert!(terminal_body.contains("if (updateSyncSession(terminal))"));
        assert!(terminal_body.contains("publishUndurableSyncFailure()"));
        assert!(repository.contains("workspaceProofRejected"));
        assert!(repository
            .contains("accountRestoreApplied || mediaRestoreRequired || workspaceProofRejected"));
        assert!(repository.contains(
            "result.currentGeneration.coerceAtLeast(0L) < working.acknowledgedGeneration"
        ));
        assert!(repository.contains("sync.account.server_generation_rollback"));
        let apply_start = repository
            .find("private suspend fun applyAccountSnapshotIfVisible(")
            .expect("account snapshot application helper must exist");
        let apply_end = repository[apply_start..]
            .find("private fun historyDeletionSummaryText(")
            .map(|offset| apply_start + offset)
            .expect("account snapshot application helper must have a bounded body");
        let apply_body = &repository[apply_start..apply_end];
        let flush_barrier = apply_body
            .find("flushPersistLocked(_appData.value)")
            .expect("exact restore must flush the local snapshot first");
        let replacement = apply_body
            .find("applied = if (effectiveForceReplace)")
            .expect("exact restore must replace the local snapshot");
        assert!(apply_body.contains("if (effectiveForceReplace)"));
        assert!(apply_body
            .contains("if (!recoveringMissingWorkspace && !flushPersistLocked(_appData.value))"));
        assert!(apply_body.contains("exactRestoreBarrierFailed = true"));
        assert!(flush_barrier < replacement);
    }

    #[test]
    fn restore_protocol_same_generation_is_exact_without_proof_and_rejects_proven_replay() {
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let contract_start = repository
            .find("private fun requireCommittedAccountSnapshotResult(")
            .expect("account snapshot contract must exist");
        let contract_end = repository[contract_start..]
            .find("private fun isAccountQuotaMode(")
            .map(|offset| contract_start + offset)
            .expect("account snapshot contract must have a bounded body");
        let contract = &repository[contract_start..contract_end];
        assert!(contract.contains("result.currentGeneration >= durableGeneration"));
        assert!(contract.contains(
            "requestWorkspaceProof.isBlank() || isValidNamespaceId(requestWorkspaceProof)"
        ));
        assert!(contract.contains(
            "result.currentGeneration == durableGeneration &&\n                    isValidNamespaceId(requestWorkspaceProof)"
        ));
        assert!(contract.contains("check(!replayedForProvenGeneration)"));
        assert!(contract.contains("result.workspaceProof.isBlank()"));
        assert!(contract.contains("result.currentGeneration == 0L"));
        assert!(contract.contains("durableGeneration == 0L"));
        assert!(contract.contains("return result.mode == \"restore_required\""));
        assert!(!contract.contains("result.currentGeneration > durableGeneration"));
        assert_eq!(
            repository
                .matches("requestWorkspaceProof = working.workspaceProof")
                .count(),
            3
        );
        assert_eq!(
            repository
                .matches("forceReplace = exactRestoreRequired")
                .count(),
            2
        );
        assert!(repository.contains(
            "forceReplace = if (result.restoreRequired) {\n                        exactRestoreRequired"
        ));
    }

    #[test]
    fn history_transitions_and_all_media_gc_roots_are_retained() {
        let database = source("com/ofairyo/gridtimer/data/AppStateDatabase.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        assert!(database.contains("fun forEachRetainedSnapshot("));
        assert!(!database.contains("historyContainsDigest"));
        assert!(database.contains("database.insertOrThrow(\n                    HISTORY_TABLE"));
        assert!(repository.contains("stateDatabase.forEachRetainedSnapshot(workspaceKey)"));
        assert!(repository.contains("copyReferencedAttachments("));
        assert!(repository.contains("hydrateMissingAttachmentHashes("));
    }

    #[test]
    fn guest_account_seed_fails_closed_until_every_referenced_blob_is_verified() {
        let media = source("com/ofairyo/gridtimer/data/NoteMediaStore.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");

        let copy_start = media
            .find("fun copyReferencedAttachments(")
            .expect("workspace media copy helper");
        let copy_end = media[copy_start..]
            .find("fun resolvedAttachmentHashes(")
            .map(|offset| copy_start + offset)
            .expect("bounded workspace media copy helper");
        let copy_body = &media[copy_start..copy_end];
        let source_preflight = copy_body
            .find("role = \"Source\"")
            .expect("every source reference must be preflighted");
        let first_publish = copy_body
            .find("AtomicFileStore.replaceWithSyncedFile(target, temporary)")
            .expect("verified target publication");
        let final_target_verification = copy_body
            .rfind("role = \"Final target\"")
            .expect("all target references must be re-verified");
        assert!(source_preflight < first_publish && first_publish < final_target_verification);
        assert!(copy_body.contains("val referencedAttachments = attachments.toList()"));
        assert!(!copy_body.contains("if (!source.isFile)"));
        assert!(copy_body.contains("temporary.length() == attachment.sizeBytes"));
        assert!(copy_body.contains("sha256(temporary) == expectedDigest"));

        let verifier_start = copy_body
            .find("private fun requireVerifiedWorkspaceSeedAttachment(")
            .expect("strict workspace seed verifier");
        let verifier = &copy_body[verifier_start..];
        assert!(verifier.contains("attachment.fileName.isNotBlank()"));
        assert!(verifier.contains("attachment.sizeBytes > 0L"));
        assert!(verifier.contains("sha256Regex.matches(expectedDigest)"));
        assert!(verifier.contains("file.isFile"));
        assert!(verifier.contains("file.length() == attachment.sizeBytes"));
        assert!(verifier.contains("sha256(file) == expectedDigest"));

        let seed_start = repository
            .find("private fun seedNewAccountWorkspaceFromGuestIfAbsent(")
            .expect("guest-to-account seed helper");
        let seed_end = repository[seed_start..]
            .find("private suspend fun switchWorkspaceForSession(")
            .map(|offset| seed_start + offset)
            .expect("bounded guest-to-account seed helper");
        let seed_body = &repository[seed_start..seed_end];
        assert!(!seed_body.contains("runCatching"));
        let verified_copy = seed_body
            .find("NoteMediaStore.copyReferencedAttachments(")
            .expect("verified media copy must gate the seed");
        for durable_commit in [
            "stateDatabase.writeSnapshot(",
            "writeWorkspaceInitializationEvidence(targetWorkspaceKey)",
            "AtomicFileStore.writeText(target.state, selected.raw)",
            "AtomicFileStore.writeText(target.backup, selected.raw)",
        ] {
            assert!(
                verified_copy
                    < seed_body
                        .find(durable_commit)
                        .unwrap_or_else(|| panic!("missing target seed commit: {durable_commit}"))
            );
        }
        let retry_gate = &seed_body[..verified_copy];
        assert!(retry_gate.contains("stateDatabase.readSnapshots(targetWorkspaceKey)"));
        assert!(retry_gate.contains("readPersistedCandidate(target.state)"));
        assert!(retry_gate.contains("readPersistedCandidate(target.backup)"));
        assert!(!retry_gate.contains("mediaDirectory("));

        let auth_seed = repository[..seed_start]
            .rfind("seedNewAccountWorkspaceFromGuestIfAbsent(finalSession)")
            .expect("registration seed call");
        let auth_failure_gate = &repository[auth_seed..seed_start];
        assert!(auth_failure_gate.contains("}.isSuccess"));
        assert!(auth_failure_gate.contains("if (!guestDurableBeforeSeed)"));
    }

    #[test]
    fn image_import_is_journaled_before_publish_and_workspace_bound() {
        let media = source("com/ofairyo/gridtimer/data/NoteMediaStore.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let callback = media
            .find("beforePublish(attachment)")
            .expect("image import must invoke its durable journal callback");
        let publish = media
            .find("AtomicFileStore.replaceWithSyncedFile(targetFile, temporary)")
            .expect("image import must publish atomically");
        assert!(callback < publish);
        assert!(media.contains("PENDING_IMPORT_DIR = \".pending_imports_v1\""));
        assert!(media.contains("Pending image-import journal verification failed."));
        assert!(media.contains("recoverablePendingImports("));
        assert!(media.contains("finalizeDurableImports("));
        assert!(media.contains("referencedFileNames + pendingFileNames"));
        assert!(media.contains("malformedRecordCount += 1"));
        assert!(media.contains("if (pendingScan.malformedRecordCount > 0)"));
        assert!(media.contains("MAX_IMPORTED_IMAGE_BYTES = 16L * 1024L * 1024L"));
        assert!(media.contains("totalBytes <= MAX_IMPORTED_IMAGE_BYTES"));
        assert!(media.contains("MAX_IMPORTED_IMAGE_PIXELS"));
        assert!(media.contains("retireDeletedTargetImport("));
        assert!(media.contains("maxOf(noteDeletion, tombstoneDeletion) < retirementFloor"));
        assert!(repository.contains("if (activeWorkspaceKey != workspaceKey)"));
        assert!(repository.contains("val workspaceKey = expectedWorkspaceKey"));
        assert!(repository.contains("if (activeWorkspaceKey != expectedWorkspaceKey)"));
        assert!(repository.contains("workspaceChanged = true"));
        assert!(repository.contains("flushPersistLocked(updated)"));
        assert!(repository.contains("recoverPendingNoteMediaImports("));
        assert!(repository.contains("durableData = persisted"));
        assert!(repository.contains("missing_blob=${recovery.missingBlobRecordCount}"));
        assert!(repository.contains("reportedPendingImportEvidence.add(evidenceSignature)"));
    }

    #[test]
    fn secure_session_has_one_authoritative_ciphertext_and_rejects_hybrid_identity() {
        let secure = source("com/ofairyo/gridtimer/data/SecureLocalStore.kt");
        assert!(secure.contains("SECURE_FILE_NAME = \"sync_account.secure\""));
        assert!(secure.contains("SecureSyncSessionPayload("));
        assert!(secure.contains("Authoritative encrypted sync session verification failed."));
        assert!(secure
            .contains("Never fall back to a legacy pair once the authoritative record exists."));
        assert!(secure.contains("Sync session token id does not match its bearer token."));
        assert!(secure.contains("Legacy sync session files contain different bearer tokens."));
        assert!(secure.contains("Legacy account metadata has no token binding"));
        assert!(secure.contains("metadataClaimsAccount"));
    }

    #[test]
    fn sqlite_envelope_covers_metadata_and_unverified_legacy_rows_are_not_authoritative() {
        let database = source("com/ofairyo/gridtimer/data/AppStateDatabase.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let exporter = source("com/ofairyo/gridtimer/diagnostics/DiagnosticsExporter.kt");
        assert!(database.contains("gridtimer-snapshot-envelope-v1"));
        assert!(database.contains("sourceTable"));
        assert!(database.contains("sourceRowId"));
        assert!(database.contains("workspaceKey"));
        assert!(database.contains("schemaVersion.toString()"));
        assert!(database.contains("revision.toString()"));
        assert!(database.contains("itemCount.toString()"));
        assert!(database.contains("timestamp.toString()"));
        assert!(database.contains("appDataJson"));
        assert!(database.contains("envelopeMismatch"));
        assert!(database.contains("reason = \"legacy_envelope_unverified\""));
        assert!(repository.contains("sqlite-current-unverified"));
        assert!(repository.contains("stored.schemaVersion.takeIf { stored.envelopeVerified }"));
        assert!(repository.contains("stored.revision.takeIf { stored.envelopeVerified }"));
        assert!(repository.contains("stored.itemCount.takeIf { stored.envelopeVerified }"));
        assert!(exporter.contains("Frozen database snapshot envelope mismatch"));
    }

    #[test]
    fn discovery_requires_token_bound_proof_before_bearer_use() {
        let route = source("com/ofairyo/gridtimer/data/SyncNetworkRoute.kt");
        assert!(route.contains("/v1/discovery-proof"));
        assert!(route.contains("HmacSHA256"));
        assert!(route.contains("gridtimer.discovery.pending-recovery.v1"));
        assert!(route.contains("val clientProof: String = \"\""));
        assert!(route.contains("clientProof = clientProof"));
        assert!(route.contains("val attemptCount = if (isPublicProof) 3 else 1"));
        assert!(route.contains("$nonce\\n$publicUrl"));
        assert!(route.contains("response.userId == userId"));
        assert!(route.contains("response.nonce == nonce"));
        assert!(route.contains("response.mode == \"discovery_proof\""));
        assert!(route.contains("instanceFollowRedirects = false"));
        assert!(route.contains("Desktop beacon advertised an HTTPS discovery-proof candidate"));
        assert!(!route.contains("Authorization"));
    }

    #[test]
    fn unauthenticated_discovery_uses_signed_protocol_compatible_public_endpoints() {
        let route = source("com/ofairyo/gridtimer/data/SyncNetworkRoute.kt");
        let bridge = source("com/ofairyo/gridtimer/core/NativeOptimizerBridge.kt");
        assert!(route.contains("SyncRemoteRendezvous.candidates(log)"));
        assert!(route.contains("verifiedSignedPublicServerUrlOrNull("));
        assert!(route.contains("reachable.syncProtocolVersion != SYNC_PROTOCOL_VERSION"));
        assert!(route.contains("reachable.serverBuildId != candidate.serverBuildId"));
        assert!(route.contains(
            "Ignored a remembered temporary endpoint until an authenticated proof is available."
        ));
        assert!(route.contains("if (discoveryIdentity != null) {\n                verifiedRememberedPublicServerUrlOrNull"));
        assert!(route.contains(
            "Rejected unsigned discovery while no authenticated account proof was available."
        ));
        assert!(!route.contains("reachable.serverBuildId != BuildConfig.VERSION_NAME"));
        assert!(bridge.contains("fun verifySyncRendezvousSignature("));
        assert!(bridge.contains("nativeVerifySyncRendezvousSignature("));
    }

    #[test]
    fn automatic_account_sync_uses_normal_sync_with_bounded_nonqueueing_retries() {
        let models = source("com/ofairyo/gridtimer/data/Models.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let screen = source("com/ofairyo/gridtimer/ui/GridTimerScreen.kt");
        let view_model = source("com/ofairyo/gridtimer/ui/TimerViewModel.kt");

        assert!(models.contains("val lastAutomaticSyncAttemptAtEpochMillis: Long = 0L"));
        let bootstrap_start = repository
            .find("private val accountBootstrapJob = scope.launch")
            .expect("account bootstrap job");
        let bootstrap_end = repository[bootstrap_start..]
            .find("private val pendingRevocationRetryJob")
            .map(|offset| bootstrap_start + offset)
            .expect("bounded account bootstrap job");
        let bootstrap = &repository[bootstrap_start..bootstrap_end];
        assert!(bootstrap.contains("syncAutomaticallyIfDue(AutomaticAccountSyncTrigger.STARTUP)"));
        assert!(!bootstrap.contains("downloadAccountDataToPhoneLocked"));
        assert!(!bootstrap.contains("hasVisibleAccountData"));

        let automatic_start = repository
            .find("suspend fun syncAutomaticallyIfDue(")
            .expect("automatic normal sync entry");
        let automatic_end = repository[automatic_start..]
            .find("private suspend fun syncNowLocked(")
            .map(|offset| automatic_start + offset)
            .expect("bounded automatic normal sync entry");
        let automatic = &repository[automatic_start..automatic_end];
        let try_lock = automatic
            .find("accountSyncMutex.tryLock()")
            .expect("automatic sync must not queue behind another account operation");
        let durable_attempt = automatic
            .find("session.copy(lastAutomaticSyncAttemptAtEpochMillis = wallNow)")
            .expect("automatic sync must durably mark its attempt");
        let normal_sync = automatic
            .find("syncNowLocked()")
            .expect("automatic entry must use ordinary merge sync");
        assert!(try_lock < durable_attempt && durable_attempt < normal_sync);
        assert!(automatic.contains("accountSyncMutex.unlock()"));
        assert!(automatic.contains("session.lastSyncAtEpochMillis"));
        assert!(automatic.contains("session.restoreReceipt.isBlank()"));
        assert!(
            repository.contains("private const val AUTOMATIC_SYNC_RETRY_COOLDOWN_MILLIS = 30_000L")
        );
        assert!(repository
            .contains("private const val AUTOMATIC_SYNC_SUCCESS_INTERVAL_MILLIS = 5 * 60_000L"));
        assert!(repository.contains("private const val MAX_NORMAL_SYNC_CONTINUATIONS = 2"));
        assert!(repository.contains("continueNormalSyncLocked(remainingContinuations)"));
        assert!(repository.contains("scheduleNormalSyncRetryAfterCooldown(remainingContinuations)"));
        assert!(repository.contains("syncNowLocked(remainingContinuations - 1)"));
        assert!(repository.contains("normalSyncRetryRequired = !snapshotDurable"));
        assert!(repository.contains("lastSyncAtEpochMillis = if (snapshotDurable) now() else 0L"));

        let root_start = screen.find("fun GridTimerRoot(").expect("root screen");
        let root_end = screen[root_start..]
            .find("private fun AmbientBackdrop(")
            .map(|offset| root_start + offset)
            .expect("bounded root screen");
        let root = &screen[root_start..root_end];
        assert!(
            root.contains("Lifecycle.Event.ON_START -> latestViewModel.syncAutomaticallyIfDue(")
        );
        assert!(!root.contains("Lifecycle.Event.ON_RESUME"));
        assert!(root.contains("AutomaticAccountSyncTrigger.FOREGROUND"));
        assert!(root.contains("if (selectedDestination == HomeNavigationDestination.MY)"));
        assert!(root.contains("while (isActive)"));
        assert!(root.contains("AutomaticAccountSyncTrigger.MY_PAGE"));
        assert!(root.contains("delay(30_000L)"));
        assert!(
            view_model.contains("fun syncAutomaticallyIfDue(trigger: AutomaticAccountSyncTrigger)")
        );
    }

    #[test]
    fn account_baseline_commit_uses_locked_bounded_continuation() {
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let continuation_start = repository
            .find("private suspend fun continueNormalSyncLocked(")
            .expect("locked continuation");
        let retry_start = repository[continuation_start..]
            .find("private fun scheduleNormalSyncRetryAfterCooldown(")
            .map(|offset| continuation_start + offset)
            .expect("delayed retry");
        let continuation = &repository[continuation_start..retry_start];
        assert!(continuation.contains("remainingContinuations <= 0"));
        assert!(continuation.contains("syncNowLocked(remainingContinuations - 1)"));
        assert!(!continuation.contains("scope.launch"));
        assert!(!continuation.contains("accountSyncMutex.withLock"));
        let retry_end = repository[retry_start..]
            .find("private suspend fun syncNowLocked(")
            .map(|offset| retry_start + offset)
            .expect("delayed retry body");
        let retry = &repository[retry_start..retry_end];
        assert!(retry.contains("delay(AUTOMATIC_SYNC_RETRY_COOLDOWN_MILLIS)"));
        assert!(retry.contains("accountSyncMutex.tryLock()"));
        assert!(retry.contains("accountSyncMutex.unlock()"));
        assert!(retry.contains("syncNowLocked(remainingContinuations - 1)"));
    }

    #[test]
    fn equal_revision_fallback_prefers_the_server_snapshot_consistently() {
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let merge_start = repository
            .find("internal object AccountSnapshotMerge")
            .expect("account snapshot merge");
        let merge_end = repository[merge_start..]
            .find("private suspend fun applyAccountSnapshotIfVisible")
            .map(|offset| merge_start + offset)
            .expect("bounded account snapshot merge");
        let merge = &repository[merge_start..merge_end];

        assert!(merge.contains("else -> remoteValue to remoteRevision"));
        assert!(merge.contains("else -> true"));
        assert!(merge.contains("rightRevision >= leftRevision -> right"));
        assert!(merge.contains("revisionOf(remoteValue) >= revisionOf(localValue) -> remoteValue"));
        assert!(merge.contains("localRevision > remoteRevision -> localValue to localRevision"));
    }

    #[test]
    fn account_snapshot_application_uses_the_shared_merger_and_rejects_stale_replacements() {
        let bridge = source("com/ofairyo/gridtimer/core/NativeOptimizerBridge.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        assert!(bridge.contains("fun mergeSyncAppDataJson("));
        assert!(bridge.contains("nativeMergeSyncAppDataJson("));
        assert!(bridge.contains("private external fun nativeMergeSyncAppDataJson("));
        assert!(repository.contains("mergeAccountSnapshotWithCanonicalEngine("));
        assert!(repository.contains("NativeOptimizerBridge.mergeSyncAppDataJson("));
        assert_eq!(
            repository.matches("val requestApplyExpectation =").count(),
            3
        );
        assert_eq!(
            repository
                .matches("forceReplaceExpectation = applyExpectation")
                .count(),
            3
        );
        assert_eq!(
            repository
                .matches("!accountSnapshot.supersededByLocalChange")
                .count(),
            3
        );
        for (start_marker, end_marker) in [
            (
                "private suspend fun syncNowLocked(",
                "suspend fun uploadLocalDataToAccount()",
            ),
            (
                "private suspend fun uploadLocalDataToAccountLocked()",
                "suspend fun downloadAccountDataToPhone()",
            ),
            (
                "private suspend fun downloadAccountDataToPhoneLocked(",
                "fun flushNowBlocking(",
            ),
        ] {
            let start = repository
                .find(start_marker)
                .unwrap_or_else(|| panic!("missing account request body: {start_marker}"));
            let end = repository[start..]
                .find(end_marker)
                .map(|offset| start + offset)
                .unwrap_or_else(|| panic!("unbounded account request body: {start_marker}"));
            let body = &repository[start..end];
            let capture = body
                .find("val requestApplyExpectation = AccountSnapshotApplyExpectation(")
                .expect("request snapshot expectation");
            let network = body
                .find("val resultJson = withContext(Dispatchers.IO)")
                .expect("account network request");
            let apply = body
                .find("forceReplaceExpectation = applyExpectation")
                .expect("response apply expectation");
            assert!(capture < network && network < apply);
            assert!(body.contains("!decodedSnapshot.supersededByLocalChange"));
            assert!(body.contains("!accountSnapshot.supersededByLocalChange"));
        }
        let normal_sync_start = repository
            .find("private suspend fun syncNowLocked(")
            .expect("normal sync body");
        let normal_sync_end = repository[normal_sync_start..]
            .find("suspend fun uploadLocalDataToAccount()")
            .map(|offset| normal_sync_start + offset)
            .expect("bounded normal sync body");
        assert!(repository[normal_sync_start..normal_sync_end]
            .contains("normalSyncRetryRequired = !snapshotDurable"));
        let apply_start = repository
            .find("private suspend fun applyAccountSnapshotIfVisible(")
            .expect("account snapshot application helper");
        let apply_end = repository[apply_start..]
            .find("private fun historyDeletionSummaryText(")
            .map(|offset| apply_start + offset)
            .expect("bounded account snapshot application helper");
        let apply = &repository[apply_start..apply_end];
        let compare_and_swap = apply
            .find("_appData.value != forceReplaceExpectation.appData")
            .expect("force replacement compare-and-swap guard");
        let cancel_pending_write = apply
            .find("pendingPersistJob?.cancel()")
            .expect("pending write cancellation");
        assert!(compare_and_swap < cancel_pending_write);
        assert!(
            apply.contains("effectiveForceReplace &&\n                !recoveringMissingWorkspace")
        );
        assert!(apply.contains("activeWorkspaceKey != forceReplaceExpectation.workspaceKey"));
        assert!(apply.contains("supersededByLocalChange = true"));
        let superseded_return = apply
            .find("if (supersededByLocalChange)")
            .expect("superseded replacement return");
        let generic_persist_failure = apply
            .find("if (!persisted)")
            .expect("generic persist failure handling");
        let media_prune = apply
            .find("pruneNoteMedia(applied)")
            .expect("media pruning after durable apply");
        assert!(
            superseded_return < generic_persist_failure && generic_persist_failure < media_prune
        );
        assert!(
            !apply[superseded_return..generic_persist_failure].contains("schedulePersistRetry()")
        );
        let non_force_merge = apply
            .find("mergeAccountSnapshotWithCanonicalEngine(\n                    _appData.value,\n                    received")
            .expect("shared merger in non-force branch");
        assert!(cancel_pending_write < non_force_merge);
        assert!(repository.contains("同步期间本机数据已更新，已取消覆盖，请再次同步"));
    }

    #[test]
    fn credential_posts_are_single_attempt_and_do_not_follow_redirects() {
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        assert!(repository.contains("runSyncRequestOnResolvedRoute"));
        assert!(!repository.contains("runSyncRequestWithRouteFallback"));
        assert!(!repository.contains("shouldRetrySyncRequestOnDefaultRoute"));
        assert!(!repository.contains("Retrying sync request on Android default network route"));
        let media = source("com/ofairyo/gridtimer/data/AccountMediaSync.kt");
        let logout = source("com/ofairyo/gridtimer/data/AccountLogoutClient.kt");
        assert!(media.contains("instanceFollowRedirects = false"));
        assert!(logout.contains("instanceFollowRedirects = false"));
        assert!(logout.contains("connection.responseCode == HttpURLConnection.HTTP_OK"));
    }

    #[test]
    fn automatic_sync_prefers_public_discovery_and_preserves_last_good_route() {
        let route = source("com/ofairyo/gridtimer/data/SyncNetworkRoute.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let resolver_start = route
            .find("fun resolveServerUrl(")
            .expect("automatic route resolver must exist");
        let resolver_end = route[resolver_start..]
            .find("fun storedServerUrlForAutomaticMode(")
            .map(|offset| resolver_start + offset)
            .expect("automatic route resolver must have a bounded body");
        let resolver = &route[resolver_start..resolver_end];
        let remembered_public = resolver
            .find("verifiedRememberedPublicServerUrlOrNull(lastResolved")
            .expect("remembered public route must be attempted");
        let signed_public = resolver
            .find("SyncRemoteRendezvous.candidates(log)")
            .expect("signed remote rendezvous must be attempted");
        let packaged_public = resolver
            .find("publicServerUrlOrNull(BOOTSTRAP_PUBLIC_SYNC_SERVER_URL)")
            .expect("packaged public route must remain a fallback");
        let beacon = resolver
            .find("beaconReachableServerUrlOrNull(context, log)")
            .expect("LAN beacon must remain a fallback");
        let scan = resolver
            .find("discoverLocalServerUrl(context, log)")
            .expect("LAN subnet scan must remain a fallback");
        assert!(signed_public < packaged_public);
        assert!(packaged_public < remembered_public);
        assert!(remembered_public < beacon);
        assert!(beacon < scan);
        assert!(resolver.contains("if (discoveryIdentity != null)"));
        assert!(route.contains("手机无需与电脑连接同一局域网"));
        assert!(route.contains("newFixedThreadPool(minOf(64, candidates.size))"));
        assert!(route.contains("fastLocalProbe -> 350"));
        assert!(route.contains("connection.instanceFollowRedirects = false"));
        assert!(route.contains("readBoundedResponseBody(connection, HEALTH_RESPONSE_MAX_BYTES)"));
        assert!(route.contains("val attemptCount = if (publicProbe) 3 else 1"));
        assert!(route.contains("Thread.sleep(150L * (attempt + 1))"));
        assert!(route
            .contains("readBoundedResponseBody(connection, DISCOVERY_PROOF_RESPONSE_MAX_BYTES)"));
        assert!(route.contains("prefixLength.takeIf { it in 24..30 } ?: 24"));
        assert!(!repository.contains("withoutStaleAutomaticRoute"));
        assert!(!repository.contains("session.copy(lastResolvedServerUrl = \"\")"));
        assert!(repository.contains("routeFailureSession(session, message)"));
    }

    #[test]
    fn durable_note_upsert_updates_and_persists_in_one_repository_transaction() {
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let regular_start = repository
            .find("suspend fun upsertNote(note: NoteEntry, expectedWorkspaceKey: String): Boolean")
            .expect("regular note upsert must report whether the mutation was accepted");
        let durable_start = repository
            .find("suspend fun upsertNoteDurably(")
            .expect("durable note upsert must exist");
        let helper_start = repository
            .find("private fun upsertNoteInData(")
            .expect("note upserts must share one data transform");
        let next_api = repository[helper_start..]
            .find("suspend fun setNotePinned(")
            .map(|offset| helper_start + offset)
            .expect("durable upsert section must be bounded by the next repository API");

        let regular = &repository[regular_start..durable_start];
        let durable = &repository[durable_start..helper_start];
        let helper = &repository[helper_start..next_api];

        assert!(regular
            .contains("return updateData(expectedWorkspaceKey = expectedWorkspaceKey) { data ->"));
        assert!(regular.contains("upsertNoteInData(data = data, note = note, timestamp = now())"));
        assert!(durable.contains("val updateAttempt = withContext(NonCancellable)"));
        assert!(durable.contains("updateDataDetailed("));
        assert!(durable.contains("expectedWorkspaceKey = workspaceKey"));
        assert!(durable.contains("persistImmediately = true"));
        assert!(durable.contains("upsertNoteInData(data = data, note = note, timestamp = now())"));
        assert!(durable.contains("draftCheckpoint: NoteDraftJournalCheckpoint? = null"));
        assert!(durable.contains("committedNote = committedNote"));
        assert!(durable.contains("checkpoint = draftCheckpoint"));
        assert!(durable.contains("NoteSaveResult.journaled"));
        assert!(durable.contains("restoreJournaledNoteForCurrentSession"));
        assert!(!durable.contains("flushNow("));
        assert!(helper.contains("NativeOptimizerBridge.upsertNoteAppDataJson("));
        assert!(helper.contains("normalizeNoteForSave("));
    }

    #[test]
    fn note_save_failures_are_typed_and_read_only_drafts_remain_recoverable() {
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let view_model = source("com/ofairyo/gridtimer/ui/TimerViewModel.kt");
        let editor = source("com/ofairyo/gridtimer/ui/SmartisanNoteUi.kt");
        let document_editor = source("com/ofairyo/gridtimer/ui/NoteDocumentEditor.kt");

        assert!(repository.contains("enum class NoteSaveFailure"));
        assert!(repository.contains("data class NoteSaveResult("));
        assert!(repository.contains("NoteSaveFailure.SCHEMA_MISMATCH"));
        assert!(repository.contains("NoteSaveFailure.READ_ONLY_PROTECTION"));
        assert!(repository.contains("NoteSaveFailure.STORAGE_FULL"));
        assert!(repository
            .contains("draftCheckpoint.draftFingerprint == NoteDraftJournal.fingerprint(note)"));
        assert!(
            repository.contains("expectedDraftFingerprint = NoteDraftJournal.fingerprint(note)")
        );
        assert!(repository.contains("NoteDraftRecoveryPolicy.priority("));
        assert!(repository.contains("NoteDraftRecoveryPriority.AUTHENTICATED_CIPHERTEXT"));
        assert!(repository.contains("draftProtection < existingProtection"));
        assert!(repository.contains("expectedWorkspaceKey: String\n    ): Boolean"));
        assert!(repository.contains("catch (cancellation: CancellationException)"));
        assert!(repository.contains("val succeeded = withContext(NonCancellable)"));
        assert!(repository
            .contains("recoverJournaledNoteDrafts(activeWorkspaceKey, resolvedMicroBreaks)"));
        assert!(repository
            .contains("recoverJournaledNoteDrafts(targetWorkspaceKey, resolvedMicroBreaks)"));
        assert!(repository.contains("includeUnmigratedLegacy: Boolean = false"));
        assert!(repository.contains("includeUnmigratedLegacy = true"));
        assert!(
            repository.contains("val futureSchema = futureSchemaVersionOnAnySurface(workspaceKey)")
        );
        assert!(repository.contains("recoveredDraftRecords = recoveredDraftRecords"));
        assert!(repository.contains("category = \"notes.upsert.durable.recovery\""));
        assert!(view_model.contains("fun upsertNoteAndFlushResult("));
        assert!(view_model.contains("expectedWorkspaceKey: String = currentWorkspaceKey()"));
        assert!(repository.contains("suspend fun upsertNoteAndCaptureRevisionDurably("));
        assert!(view_model.contains(
            "repository.upsertNoteAndCaptureRevisionDurably(note, expectedWorkspaceKey)"
        ));
        assert!(view_model.contains("NoteSaveFailure.QUEUE_UNAVAILABLE"));
        assert!(editor.contains("completePersistence(result.savedLocally)"));
        assert!(editor.contains("completeNotePersistence"));
        assert!(editor.contains("latestJournalCheckpoint = null"));
        assert!(editor.contains("val checkpointForAttempt = journalLatestDraft("));
        assert!(editor.contains("expectedWorkspaceKey = editorWorkspaceKey"));
        assert!(
            document_editor.contains("val editorWorkspaceKey = remember(note.id) { workspaceKey }")
        );
        assert!(document_editor.contains("expectedWorkspaceKey = editorWorkspaceKey"));
    }

    #[test]
    fn encrypted_note_fixed_metadata_is_encoded_even_in_compact_json() {
        let models = source("com/ofairyo/gridtimer/data/Models.kt");
        let view_model = source("com/ofairyo/gridtimer/ui/TimerViewModel.kt");
        let note_ui = source("com/ofairyo/gridtimer/ui/SmartisanNoteUi.kt");
        let bridge = source("com/ofairyo/gridtimer/core/NativeOptimizerBridge.kt");
        assert!(models.contains("import kotlinx.serialization.EncodeDefault"));
        assert!(models.contains("@OptIn(ExperimentalSerializationApi::class)\n@Serializable\ndata class NoteEncryptionEnvelope("));
        assert!(models
            .contains("@EncodeDefault(EncodeDefault.Mode.ALWAYS)\n    val formatVersion: Int = 1"));
        assert!(models.contains(
            "@EncodeDefault(EncodeDefault.Mode.ALWAYS)\n    val cipherSuite: String = \"AES-256-GCM\""
        ));
        assert!(models.contains(
            "@EncodeDefault(EncodeDefault.Mode.ALWAYS)\n    val kdf: String = \"Argon2id\""
        ));
        assert_eq!(
            3,
            models
                .matches("@EncodeDefault(EncodeDefault.Mode.ALWAYS)")
                .count()
        );
        assert!(models.contains("val protectionStateRevision: Long = 0L"));
        assert!(models.contains("fun NoteEntry.effectiveProtectionStateRevision()"));
        assert!(models.contains("fun NoteEntry.hasAeadCiphertextRecoveryEnvelope()"));
        assert!(view_model.contains("protectionStateRevision = previousProtectionRevision + 1L"));
        assert!(view_model.contains("password.codePointCount(0, password.length) !in 8..128"));
        assert!(view_model.contains("newPassword.codePointCount(0, newPassword.length) !in 8..128"));
        assert!(note_ui.contains("password.codePointCount(0, password.length) < 8"));
        assert!(note_ui.contains("password.codePointCount(0, password.length) >= 8"));

        let password_change_start = view_model
            .find("fun changeEncryptedNotePassword(")
            .expect("password-change flow must exist");
        let disable_start = view_model[password_change_start..]
            .find("fun disableNoteEncryption(")
            .map(|offset| password_change_start + offset)
            .expect("password-change flow must be bounded");
        let password_change = &view_model[password_change_start..disable_start];
        let durable_save = password_change
            .find("repository.upsertNoteDurably(")
            .expect("password candidate must be durably saved");
        let commit = password_change
            .find("commitEncryptedNotePasswordChange(")
            .expect("durable password candidate must be committed");
        assert!(durable_save < commit);
        assert!(password_change.contains("val candidateResolved = AtomicBoolean(false)"));
        assert!(password_change.contains("fun abortPreparedCandidate()"));
        assert!(password_change.contains("if (!persisted) abortPreparedCandidate()"));
        assert!(password_change.contains("catch (throwable: Throwable)"));
        assert!(password_change.contains("noteEncryptionSessions.remove(sessionKey)"));
        assert!(bridge.contains("fun commitEncryptedNotePasswordChange("));
        assert!(bridge.contains("fun abortEncryptedNotePasswordChange("));
        assert!(bridge.contains("private external fun nativeCommitEncryptedNotePasswordChange("));
        assert!(bridge.contains("private external fun nativeAbortEncryptedNotePasswordChange("));
    }

    #[test]
    fn encrypted_note_commit_redacts_note_scoped_plaintext_recovery_copies() {
        let database = source("com/ofairyo/gridtimer/data/AppStateDatabase.kt");
        let local_store = source("com/ofairyo/gridtimer/data/SecureLocalStore.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");

        assert!(database.contains("PRAGMA secure_delete=ON"));
        assert!(database.contains("fun redactEncryptedNoteFromRetainedSnapshots("));
        assert!(database.contains("PRAGMA wal_checkpoint(TRUNCATE)"));
        assert!(database.contains("database.update(\n                    HISTORY_TABLE"));
        assert!(database.contains("database.delete(QUARANTINE_TABLE"));
        assert!(!database.contains("DELETE FROM snapshot_history"));
        assert!(!database.contains("DELETE FROM current_snapshot"));

        assert!(repository.contains("redactEncryptedNoteRecoveryCopies("));
        assert!(repository.contains("rewriteSnapshotForEncryptedNote(raw, protectedNote)"));
        assert!(repository.contains("candidate.data.notes[existingIndex].encryption != null"));
        assert!(repository.contains("rewriteEncryptedNoteJsonCopy(files.state"));
        assert!(repository.contains("rewriteEncryptedNoteJsonCopy(files.backup"));
        assert!(repository.contains("rewriteEncryptedNoteJsonCopy(legacyStateFile"));
        assert!(repository.contains("rewriteEncryptedNoteJsonCopy(legacyBackupFile"));
        assert!(repository.contains("rewriteEncryptedNoteJsonCopy(legacyTempFile"));
        assert!(repository.contains("if (updateAttempt.succeeded)"));
        assert!(repository.contains("enqueueEncryptedNoteRedactionRetry("));
        assert!(repository.contains("postCommitCleanupPending = !privacyRedactionCompleted"));
        assert!(local_store.contains("fun removeExactIfCurrent("));
        assert!(repository
            .contains("NoteDraftJournal.removeExactIfCurrent(appContext, draftCheckpoint)"));
    }

    #[test]
    fn note_draft_journal_tracks_lineage_and_only_clears_the_exact_committed_record() {
        let local_store = source("com/ofairyo/gridtimer/data/SecureLocalStore.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let editor = source("com/ofairyo/gridtimer/ui/SmartisanNoteUi.kt");
        let view_model = source("com/ofairyo/gridtimer/ui/TimerViewModel.kt");

        assert!(local_store.contains("val formatVersion: Int = 2"));
        assert!(local_store.contains("val editorSessionId: String"));
        assert!(local_store.contains("val sequence: Long"));
        assert!(local_store.contains("val ancestorFingerprints: List<String>"));
        assert!(local_store.contains("check(sequence > continuingSession.sequence)"));
        assert!(local_store.contains("continuingSession?.draftFingerprint?.let(::add)"));
        assert!(local_store.contains("add(currentBaseFingerprint)"));
        assert!(local_store.contains("MAX_ANCESTOR_FINGERPRINTS"));
        assert!(local_store.contains("current.editorSessionId == checkpoint.editorSessionId"));
        assert!(local_store.contains("current.sequence == checkpoint.sequence"));
        assert!(local_store.contains("current.draftFingerprint == checkpoint.draftFingerprint"));
        assert!(local_store.contains("if (!stillExact)"));
        assert!(local_store.contains("checkpoint.draftFingerprint != fingerprint(committedNote)"));
        assert!(repository.contains("existingFingerprint !in record.ancestorFingerprints"));
        assert!(repository.contains("NoteDraftRecoveryPriority.AUTHENTICATED_CIPHERTEXT"));
        assert!(repository.contains("draftProtection < existingProtection"));
        assert!(repository.contains("versions = existing?.versions ?: record.note.versions"));
        assert!(repository.contains(
            "latestVersionId = existing?.latestVersionId ?: record.note.latestVersionId"
        ));

        let draft_recovery = repository
            .find("recoverJournaledNoteDrafts(activeWorkspaceKey, resolvedMicroBreaks)")
            .expect("draft recovery must run from the decoded note state");
        let media_recovery = repository
            .find("recoverPendingNoteMediaImports(activeWorkspaceKey, recoveredDrafts.data, now())")
            .expect("media recovery must merge onto recovered drafts");
        assert!(draft_recovery < media_recovery);
        assert!(repository.contains("checkpoint = NoteDraftJournal.checkpoint(record)"));
        assert!(repository.contains("committedNote = committedNote"));

        assert!(editor.contains("val editorSessionId = rememberSaveable(note.id)"));
        assert!(editor.contains("var nextJournalSequence by rememberSaveable(note.id)"));
        assert!(editor.contains("sequence = nextJournalSequence"));
        assert!(editor.contains("latestJournalCheckpoint = checkpoint"));
        assert!(editor.contains("titleOverride = candidate.title"));
        assert!(
            editor.contains("richBodyHtmlOverride = committedRichSnapshot?.html ?: richBodyHtml")
        );
        assert!(editor.contains("draftCheckpoint = latestJournalCheckpoint"));
        assert!(view_model.contains("draftCheckpoint: NoteDraftJournalCheckpoint? = null"));
        assert!(view_model.contains("draftCheckpoint = draftCheckpoint"));
    }

    #[test]
    fn note_creation_keeps_a_pending_draft_until_durable_upsert_is_visible() {
        let studio = source("com/ofairyo/gridtimer/ui/NoteStudioSheet.kt");
        let document_start = studio
            .find("internal fun NoteStudioSheet(")
            .expect("document note studio");
        let sticky_start = studio
            .find("internal fun StickyNoteStudioSheet(")
            .expect("sticky note studio");
        let builders_start = studio
            .find("internal fun buildPresetNote(")
            .expect("note preset builders");
        let document_studio = &studio[document_start..sticky_start];
        let sticky_studio = &studio[sticky_start..builders_start];

        for (label, body) in [("document", document_studio), ("sticky", sticky_studio)] {
            assert!(
                body.contains(
                    "var pendingCreatedNote by remember { mutableStateOf<NoteEntry?>(null) }"
                ),
                "{label} studio must retain a just-created note locally"
            );
            assert!(
                body.contains("?: pendingCreatedNote?.takeIf"),
                "{label} editor must resolve the pending note before repository publication"
            );
            assert!(
                body.contains("if (appData.notes.any { note -> note.id == pendingId })"),
                "{label} studio must clear the pending note after repository publication"
            );
            assert!(body.contains("LaunchedEffect(selectedNoteId, selectedNote)"));

            let create_start = body
                .find("onCreateNote = { preset ->")
                .unwrap_or_else(|| panic!("missing {label} create callback"));
            let create_body = &body[create_start..];
            let pending = create_body
                .find("pendingCreatedNote = freshNote")
                .expect("pending draft assignment");
            let selected = create_body
                .find("selectedNoteId = freshNote.id")
                .expect("editor selection assignment");
            let upsert = create_body
                .find("viewModel.upsertNoteAndFlushResult(")
                .expect("durable note upsert");
            assert!(
                pending < selected && selected < upsert,
                "{label} studio must retain the draft while its first durable write completes"
            );
        }
    }

    #[test]
    fn agent_source_navigation_opens_sticky_notes_in_preview() {
        let studio = source("com/ofairyo/gridtimer/ui/NoteStudioSheet.kt");
        let start = studio
            .find("if (knowledgeDialogVisible) {")
            .expect("knowledge AI dialog");
        let end = studio[start..]
            .find("if (folderManagerVisible) {")
            .map(|offset| start + offset)
            .expect("folder manager after knowledge AI dialog");
        let callback = &studio[start..end];

        assert!(callback.contains("onOpenSource = { source ->"));
        assert!(callback.contains("if (source.note.kind == NoteEntryKind.STICKY)"));
        assert!(callback.contains("stickySourcePreview = source.note"));
        assert!(callback.contains("selectedNoteId = source.note.id"));
        assert!(studio.contains("StickySourcePreviewDialog("));
        assert!(studio.contains("onDismiss = { stickySourcePreview = null }"));
    }

    #[test]
    fn product_note_version_stack_is_explicit_durable_and_history_safe() {
        let models = source("com/ofairyo/gridtimer/data/Models.kt");
        let documents = source("com/ofairyo/gridtimer/data/NoteDocuments.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let editor = source("com/ofairyo/gridtimer/ui/SmartisanNoteUi.kt");
        let studio = source("com/ofairyo/gridtimer/ui/NoteStudioSheet.kt");
        let rich_editor = source("com/ofairyo/gridtimer/ui/NoteRichTextUi.kt");
        let media = source("com/ofairyo/gridtimer/ui/NoteMediaUi.kt");
        let view_model = source("com/ofairyo/gridtimer/ui/TimerViewModel.kt");

        assert!(documents.contains("data class NoteVersionSnapshot("));
        assert!(models.contains("val versions: List<NoteVersionSnapshot> = emptyList()"));
        assert!(models.contains("val latestVersionId: String = \"\""));
        assert!(documents.contains("internal fun NoteEntry.repairVersionStack("));
        assert!(documents.contains("internal fun NoteEntry.createNextProductVersion("));
        assert!(documents.contains("val nextSequence = (current.versions.maxOfOrNull"));

        assert!(view_model.contains("noteVersionCreationKeys = ConcurrentHashMap.newKeySet"));
        assert!(view_model
            .contains("val noteToPersist = if (created.encryption != null) created else current"));
        assert!(view_model.contains("repository.createNextNoteVersionDurably("));
        assert!(repository.contains("suspend fun createNextNoteVersionDurably("));
        let durable_start = repository
            .find("suspend fun createNextNoteVersionDurably(")
            .expect("durable version creation");
        let durable_body = &repository[durable_start..];
        let persist = durable_body
            .find("if (!persistSafely(updated))")
            .expect("durable persistence before publication");
        let publish = durable_body
            .find("_appData.value = updated")
            .expect("repository publication");
        assert!(persist < publish);

        assert!(
            editor.contains("var selectedVersionId by remember(note.id, initialSelectedVersionId)")
        );
        assert!(!editor.contains("var selectedVersionId by rememberSaveable(note.id)"));
        assert!(editor.contains("if (!showingLatestVersion) {\n            return@LaunchedEffect"));
        assert!(editor.contains("label = if (latest) \"最新\" else \"历史版本\""));
        assert!(editor.contains("latest -> \"下一个版本\""));
        assert!(editor.contains("else -> \"基于此版本创建新版本\""));
        assert!(editor.contains("horizontalDrag <= -swipeThreshold"));
        assert!(editor.contains("horizontalDrag >= swipeThreshold"));
        assert!(editor.contains("HistoricalNoteVersionCard("));
        assert!(editor.contains("internal fun isSmartisanDraftDirty("));
        assert!(editor
            .contains("initialVersionedNote.versionIdForSearchQuery(highlightQuery.orEmpty())"));
        assert!(editor.contains("internal fun NoteEntry.versionIdForSearchQuery("));
        assert!(editor.contains("latest?.searchableText()?.contains(query, ignoreCase = true)"));
        assert!(editor.contains("return this\n    }\n    val inlineAttachmentIds"));
        assert!(editor.contains("?: \"$id:editor:text\""));
        assert!(editor.contains("NoteVersionStackHandle("));
        assert!(editor.contains("imeBottomPx == 0"));
        assert!(editor.contains("readOnly = true"));
        assert!(editor.contains("internal fun NoteVersionSnapshot.historicalDisplayHtml()"));
        assert!(studio.contains("val versionId: String? = null"));
        assert!(studio.contains("internal fun NoteEntry.attachmentPreviewProjection("));
        assert!(studio.contains("readOnly = preview.versionId != null"));
        assert!(studio.contains("if (preview.versionId == null)"));
        assert!(media.contains("if (!readOnly)"));
        assert!(rich_editor.contains("function setReadOnly(readOnly)"));
        assert!(rich_editor.contains("if (isReadOnly || suppressPush)"));
        assert!(rich_editor.contains("aria-readonly=\"true\""));
    }

    #[test]
    fn document_editor_is_a_single_canvas_with_deferred_controls() {
        let editor = source("com/ofairyo/gridtimer/ui/NoteDocumentEditor.kt");
        let main_start = editor
            .find("internal fun NoteEditorContent(")
            .expect("document editor entrypoint");
        let main_end = editor[main_start..]
            .find("private fun NoteDocument.ensureEditableBlocks()")
            .map(|offset| main_start + offset)
            .expect("document editor helper boundary");
        let main = &editor[main_start..main_end];

        assert!(main.contains("DocumentEditorTopBar("));
        assert!(main.contains("DocumentCanvasTitleField("));
        assert!(main.contains("DocumentPropertyStrip("));
        assert!(main.contains("DocumentCanvasBlock("));
        assert!(main.contains("DocumentEditorBottomBar("));
        assert!(main.contains("DocumentInsertCommandDialog("));
        assert!(main.contains("DocumentMoreDialog("));
        assert!(main.contains("DocumentShareExportDialog("));
        assert!(main.contains("DocumentBlockActionDialog("));
        assert!(main.contains("titleFocusRequester.requestFocus()"));
        assert!(main.contains(".imePadding()"));
        assert!(main.contains("val newlineEdit = committedSingleNewlineEdit(previous, updated)"));
        assert!(main.contains("previous.text.all { it == '\\n' } && updated.text.all { it == '\\n' }"));
        assert!(main.contains("committedText = newlineEdit.first"));
        assert!(main.contains("onMergeBackward = { mergeTextBlockBackward(block.id) }"));
        assert!(main.contains("now - lastTextEditAtMillis > 800L"));
        assert!(main.contains("DocumentEditorSaveState.SAVING"));
        assert!(!main.contains("NoteEditorHeader("));
        assert!(!main.contains("NoteEditorProperties("));
        assert!(!main.contains("NoteInsertBar("));
        assert!(!main.contains("NoteTextToolbarCard("));
        assert!(!main.contains("NoteActionPanel("));
        assert!(!main.contains("maxLength = 8_000"));

        let remove_start = main.find("fun removeBlock(block: NoteBlock)").unwrap();
        let remove_end = main[remove_start..]
            .find("val imagePicker")
            .map(|offset| remove_start + offset)
            .unwrap();
        assert!(!main[remove_start..remove_end].contains("deleteNoteAttachment"));
    }

    #[test]
    fn sticky_note_editor_keeps_one_paper_surface_and_compact_chrome() {
        let editor = source("com/ofairyo/gridtimer/ui/SmartisanNoteUi.kt");
        let layout_start = editor
            .find("val editorBottomClearance = if (imeBottomPx > 0)")
            .expect("simplified sticky-note editor layout");
        let layout_end = editor[layout_start..]
            .find("if (moreActionsVisible)")
            .map(|offset| layout_start + offset)
            .expect("sticky-note dialogs after the main editor layout");
        let layout = &editor[layout_start..layout_end];

        assert!(layout.contains("SimpleNoteEditorTopBar("));
        assert!(layout.contains("SimpleNoteMetadataRow("));
        assert!(layout.contains("NoteEditorKeyboardToolbar("));
        assert!(layout.contains(".align(Alignment.BottomCenter)"));
        assert!(layout.contains(".navigationBarsPadding()"));
        assert!(layout.contains(
            "val scrollEditorChrome = imeBottomPx > 0 && configuration.screenHeightDp < 400"
        ));
        assert!(layout.contains("bottom = editorBottomClearance + formattingToolbarReserve"));
        assert!(layout.contains("compact = compactFormattingToolbar"));
        assert!(layout.contains(
            "defaultMinSize(minHeight = if (compactFormattingToolbar) 180.dp else 480.dp)"
        ));
        assert!(layout.contains("drawLine("));
        assert!(!layout.contains("SectionCard(title = \"下笔更快\")"));
        assert!(!layout.contains("SectionCard(title = \"整理与纸张\")"));
        assert!(!layout.contains("SmartisanNoteEditingControls("));
        assert!(editor.contains("NotePaperSettingsDialog("));
        assert!(editor.contains("label = \"删除便签\""));
    }

    #[test]
    fn sticky_note_toolbar_keeps_the_six_requested_actions_and_adapts_to_small_widths() {
        let screen = source("com/ofairyo/gridtimer/ui/GridTimerScreen.kt");
        let toolbar_start = screen
            .find("internal fun NoteEditorKeyboardToolbar(")
            .expect("note keyboard toolbar");
        let toolbar_end = screen[toolbar_start..]
            .find("internal fun NoteEditorToolbarButton(")
            .map(|offset| toolbar_start + offset)
            .expect("toolbar button after toolbar");
        let toolbar = &screen[toolbar_start..toolbar_end];

        let labels = ["标题", "居中", "列表", "粗体", "引用", "待办"];
        let mut last_position = 0;
        for label in labels {
            let position = toolbar
                .find(&format!("\"{label}\""))
                .unwrap_or_else(|| panic!("missing toolbar action: {label}"));
            assert!(
                position >= last_position,
                "toolbar actions must keep their requested order"
            );
            last_position = position;
        }
        assert!(toolbar.contains("val scrollActions = fontScale >= 1.5f || maxWidth < 320.dp"));
        assert!(toolbar.contains("LazyRow("));
        assert!(toolbar.contains("horizontal = true"));
        assert!(toolbar.contains("modifier = Modifier.weight(1f)"));
    }

    #[test]
    fn note_dialogs_remain_reachable_and_templates_are_available_for_existing_notes() {
        let editor = source("com/ofairyo/gridtimer/ui/SmartisanNoteUi.kt");
        let paper_start = editor
            .find("private fun NotePaperSettingsDialog(")
            .expect("paper settings dialog");
        let paper_end = editor[paper_start..]
            .find("private tailrec fun Context.noteProtectionActivity")
            .map(|offset| paper_start + offset)
            .expect("paper settings dialog end");
        let paper_dialog = &editor[paper_start..paper_end];
        assert!(paper_dialog.contains("LazyColumn("));
        assert!(paper_dialog.contains("noteWritingTemplates().forEach"));
        assert!(!paper_dialog.contains("showTemplates"));

        let more_start = editor
            .find("private fun NoteMoreActionsDialog(")
            .expect("more-actions dialog");
        let more_end = editor[more_start..]
            .find("private fun NoteShareDialog(")
            .map(|offset| more_start + offset)
            .expect("share dialog after more-actions dialog");
        let more_dialog = &editor[more_start..more_end];
        assert!(more_dialog.contains("LazyColumn("));
        assert!(more_dialog.contains("WindowInsets.safeDrawing"));
        assert!(more_dialog.contains("label = \"删除便签\""));
        assert!(more_dialog.contains("label = \"关闭\""));
    }

    #[test]
    fn sticky_note_history_survives_configuration_changes_and_mutations_are_journaled() {
        let editor = source("com/ofairyo/gridtimer/ui/SmartisanNoteUi.kt");
        assert!(editor.contains("internal class SmartisanNoteEditHistoryViewModel"));
        assert!(editor.contains("val editHistory = remember(editorSessionId)"));
        assert!(editor.contains("LaunchedEffect(note.id, editorSessionId)"));
        assert!(editor.contains("val retainedSnapshot = editHistory.currentSnapshot"));
        assert!(editor.contains("editHistory.currentSnapshot = latestEditSnapshot"));
        assert!(editor.contains("isChangingConfigurations != true"));
        assert!(editor.contains("SMARTISAN_NOTE_EDIT_HISTORY_LIMIT = 60"));

        let mutation_start = editor
            .find("fun applyBodyMutation(")
            .expect("body mutation helper");
        let mutation_end = editor[mutation_start..]
            .find("fun requestEditorTitleVisible()")
            .map(|offset| mutation_start + offset)
            .expect("body visibility helper after mutation helper");
        let mutation = &editor[mutation_start..mutation_end];
        assert!(mutation.contains("pushUndoSnapshot()"));
        assert!(mutation.contains("journalLatestDraft(plainBodyOverride = updated.text)"));
    }

    #[test]
    fn note_exit_serializes_writes_and_commits_lifecycle_drafts() {
        let editor = source("com/ofairyo/gridtimer/ui/SmartisanNoteUi.kt");
        let document_editor = source("com/ofairyo/gridtimer/ui/NoteDocumentEditor.kt");
        let view_model = source("com/ofairyo/gridtimer/ui/TimerViewModel.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");

        assert!(editor.contains("DisposableEffect(lifecycleOwner, note.id)"));
        assert!(editor.contains("Lifecycle.Event.ON_STOP"));
        assert!(editor.contains("latestExitPersistence(\"note_editor_stopped\")"));
        assert!(editor.contains("latestExitPersistence(\"note_editor_disposed\")"));
        assert!(editor.contains(
            "reason = \"note_editor_back\",\n            deleteBlankDraft = true,\n            richSnapshot = richSnapshot"
        ));
        assert!(editor.contains("busyLabel = \"正在保存…\""));
        assert!(editor.contains("if (isSavingDraft)"));
        assert!(editor.contains("lastDurableExitDraft"));
        assert!(!editor.contains("val candidate = latestPreviewNote"));

        assert!(document_editor.contains("DisposableEffect(lifecycleOwner, note.id)"));
        assert!(document_editor.contains("latestExitPersistence(\"document_note_editor_stopped\")"));
        assert!(document_editor.contains(
            "reason = \"document_note_editor_back\",\n            deleteBlankDraft = true"
        ));
        assert!(document_editor.contains("isSavingDraft -> \"正在保存…\""));
        assert!(document_editor.contains("val document = NoteDocument("));
        assert!(!document_editor.contains("val candidate = latestPreviewNote"));
        assert!(document_editor.contains("if (!requestedRevision.matches(note))"));

        assert!(view_model.contains("internal class NoteMutationDrainController("));
        assert!(view_model.contains("Channel<QueuedNoteMutation>(capacity = Channel.BUFFERED)"));
        assert!(view_model
            .contains("noteMutationScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)"));
        assert!(view_model.contains("for (mutation in queue)"));
        assert!(view_model.contains("queue.close()\n            drainAbandonedMutations()"));
        assert!(view_model.contains("queue.trySend("));
        assert!(view_model.contains("shutdownRequested.compareAndSet(false, true)"));
        assert!(
            view_model.contains("queue.send(QueuedNoteMutation(flushOperation, flushCompletion))")
        );
        assert!(view_model.contains("noteMutationController.shutdownAfterDrain"));
        assert!(
            view_model.contains("repository.flushNow(\"viewmodel_cleared\", expectedWorkspaceKey)")
        );
        assert!(view_model.contains("Queued note mutation failed."));
        assert!(!view_model.contains("runNoteMutationBlocking"));
        assert!(!view_model.contains("withTimeoutOrNull(10_000L)"));
        assert!(!view_model.contains("runBlocking"));
        assert!(!view_model.contains("flushNowBlocking(reason = \"viewmodel_cleared\")"));
        assert!(view_model.contains("draftCheckpoint = draftCheckpoint"));
        assert!(view_model.contains("repository.deleteNotePermanently("));
        assert!(view_model.contains("expectedWorkspaceKey = expectedWorkspaceKey"));
        assert!(!view_model.contains("repository.deleteNotePermanently(noteId)\n            repository.flushNow(reason = reason)"));
        assert!(repository.contains("suspend fun upsertNoteDurably("));
        assert!(repository.contains("expectedWorkspaceKey: String? = null"));
    }

    #[test]
    fn rich_text_exit_waits_for_a_correlated_final_snapshot() {
        let editor = source("com/ofairyo/gridtimer/ui/SmartisanNoteUi.kt");
        let rich_editor = source("com/ofairyo/gridtimer/ui/NoteRichTextUi.kt");

        assert!(
            rich_editor.contains("fun onCommitSnapshot(requestId: String, payloadJson: String)")
        );
        assert!(rich_editor.contains("onCommitSnapshotResult(resolvedRequestId, snapshot)"));
        assert!(rich_editor.contains("function requestCommitSnapshot(requestId)"));
        assert!(rich_editor.contains(
            "window.AndroidRichText.onCommitSnapshot(String(requestId), JSON.stringify(payload));"
        ));
        assert!(rich_editor.contains("focusEditor,\n                        requestCommitSnapshot,\n                        setHtml"));
        assert!(
            rich_editor.contains("LaunchedEffect(webView, commitRequestId, controller.pageReady)")
        );
        assert!(rich_editor.contains("window.SmartisanRichText.requestCommitSnapshot(${JSONObject.quote(requestId.toString())});"));

        assert!(editor.contains("var richCommitRequestId by remember(note.id)"));
        assert!(editor.contains("commitRequestId = richCommitRequestId"));
        assert!(editor.contains("fun beginRichCommit(action: (RichTextEditorSnapshot) -> Unit) {\n        pendingRichCommitAction = action\n        nextRichCommitRequestId += 1L\n        richCommitRequestId = nextRichCommitRequestId\n    }"));
        assert!(editor.contains("if (richTextEnabled && showingLatestVersion) {\n            pendingRichCommitAction = { snapshot -> persistAndFinishBack(snapshot) }\n            nextRichCommitRequestId += 1L\n            richCommitRequestId = nextRichCommitRequestId\n            return\n        }\n        persistAndFinishBack()"));
        assert!(editor.contains("if (richCommitRequestId == requestId) {\n                                        richCommitRequestId = null\n                                        val action = pendingRichCommitAction\n                                        pendingRichCommitAction = null\n                                        action?.invoke(snapshot)"));

        let timeout_start = editor
            .find("LaunchedEffect(richCommitRequestId)")
            .expect("rich commit timeout guard");
        let timeout_end = editor[timeout_start..]
            .find("BackHandler(")
            .map(|offset| timeout_start + offset)
            .expect("back handler after timeout guard");
        let timeout_guard = &editor[timeout_start..timeout_end];
        assert!(timeout_guard.contains("delay(1_500L)"));
        assert!(timeout_guard.contains("富文本仍在同步，请稍后再试。"));
        assert!(!timeout_guard.contains("onBack()"));
        assert!(!timeout_guard.contains("persistAndFinishBack"));
    }

    #[test]
    fn rich_text_webviews_and_snapshots_fail_closed() {
        let bridge = source("com/ofairyo/gridtimer/core/NativeOptimizerBridge.kt");
        let rich_editor = source("com/ofairyo/gridtimer/ui/NoteRichTextUi.kt");
        let html_preview = source("com/ofairyo/gridtimer/ui/NoteHtmlUi.kt");
        let media_transcriber = source("com/ofairyo/gridtimer/data/NoteMediaTranscription.kt");

        assert!(bridge.contains("fun sanitizeRichTextHtml(content: String): String?"));
        assert!(!rich_editor.contains("sanitizeRichTextHtml(html).orEmpty()"));
        assert!(rich_editor.contains("val editorHtml = nativeSafeHtml ?: html"));
        assert!(rich_editor.contains("nativeSafeHtml.contains(RICH_TEXT_SECURITY_BLOCK_MARKER)"));
        assert!(
            rich_editor.contains("val effectiveReadOnly = readOnly || controller.securityBlocked")
        );
        assert!(rich_editor.contains("if (controller.securityBlocked) return"));
        assert!(rich_editor.contains("NativeOptimizerBridge.sanitizeRichTextHtml(snapshot.html)"));
        assert!(rich_editor.contains("function sanitizedIncomingFragment(html)"));
        assert!(rich_editor.contains("sanitizeMarkupTree(template.content)"));
        assert!(rich_editor.contains("editor.replaceChildren(sanitizedIncomingFragment(html))"));
        assert!(rich_editor.contains("settings.blockNetworkLoads = true"));
        assert!(rich_editor.contains("MIXED_CONTENT_NEVER_ALLOW"));
        assert!(rich_editor.contains("?: blockedRichTextResourceResponse()"));
        assert!(rich_editor.contains("script-src 'nonce-gridtimer-editor-v22135'"));
        assert!(rich_editor.contains("editor.addEventListener('drop'"));
        assert!(html_preview.contains("settings.blockNetworkLoads = true"));
        assert!(html_preview.contains("script-src 'none'"));
        assert!(media_transcriber.contains("sourceDurationMillis > MAX_SOURCE_DURATION_MILLIS"));
        assert!(media_transcriber.contains("outputSampleCount > MAX_OUTPUT_SAMPLE_COUNT"));
        assert!(!rich_editor.contains("?: super.shouldInterceptRequest"));
    }

    #[test]
    fn archive_restore_opens_only_the_durable_target_and_blocks_repeated_taps() {
        let screen = source("com/ofairyo/gridtimer/ui/GridTimerScreen.kt");
        let model = source("com/ofairyo/gridtimer/ui/TimerViewModel.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        let restore = repository
            .split("    suspend fun restoreArchivedTask(")
            .nth(1)
            .unwrap()
            .split("    suspend fun deleteSession(")
            .next()
            .unwrap();
        assert!(restore.contains("publishAfterDurable = true"));
        assert!(restore.contains("target.accumulatedMillis == archivedTask.accumulatedMillis"));
        assert!(restore.contains("attempt.succeeded && targetSlotId != null"));
        assert!(restore.contains("attempt.snapshot!!.orderedSlots()"));
        assert!(model.contains("_archiveRestoreInProgress.compareAndSet(false, true)"));
        assert!(
            model.contains("repository.restoreArchivedTask(archivedTaskId, expectedWorkspaceKey)")
        );
        assert!(model.contains("currentWorkspaceKey() == expectedWorkspaceKey"));
        assert!(
            model.contains("finally {\n                _archiveRestoreInProgress.value = false")
        );
        assert!(
            screen.contains("viewModel.restoreArchivedTask(archivedTaskId) { slotId, message ->")
        );
        assert!(screen.contains(
            "if (slotId != null) {\n                                historyVisible = false"
        ));
        assert!(screen.contains("viewModel.openSlot(slotId)"));
        assert!(screen.contains("enabled = restoreTargetSlotId != null && !restoreInProgress"));
        assert!(screen.contains("restoreTargetDisplayNumber.toString().padStart(2, '0')"));
    }

    #[test]
    fn logout_revocation_queue_keeps_every_unconfirmed_token_and_is_keystore_encrypted() {
        let secure_store = source("com/ofairyo/gridtimer/data/SecureLocalStore.kt");
        let repository = source("com/ofairyo/gridtimer/data/TimerRepository.kt");
        assert!(secure_store.contains("val pendingRevocations: List<PendingTokenRevocation>"));
        let sanitize_start = secure_store
            .find("private fun sanitizePendingRevocations(")
            .expect("pending revocation sanitizer");
        let sanitize_end = secure_store[sanitize_start..]
            .find("private fun upsertAccountSyncCheckpoint(")
            .map(|offset| sanitize_start + offset)
            .expect("bounded pending revocation sanitizer");
        let sanitize = &secure_store[sanitize_start..sanitize_end];
        assert!(sanitize
            .contains("distinctBy { revocation -> revocation.userId to revocation.tokenId }"));
        assert!(sanitize.contains("sortedBy(PendingTokenRevocation::createdAtEpochMillis)"));
        assert!(!sanitize.contains("takeLast("));
        assert!(!secure_store.contains("MAX_PENDING_REVOCATIONS"));
        assert!(repository.contains("account_logout_before_request"));
        assert!(repository.contains("本机已退出，服务器会话未确认撤销"));
        assert!(repository.contains("SecureSyncSessionStore.persistAfterLogout"));
        assert!(repository.contains("retryPendingLogoutRevocations"));
    }
}
