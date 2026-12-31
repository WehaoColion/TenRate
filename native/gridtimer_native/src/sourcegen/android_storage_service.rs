// 3.0.3.151 - 手动整理期间的 Android 前台通知与资源释放。
// A short-lived bridge around the existing repository operation. It does
// not create a second writer, resume from boot or start a new maintenance
// pass from an intent. Each notification action belongs to one invocation.
pub const SOURCE: &str = r####"

class StorageMaintenanceService : android.app.Service() {
    companion object {
        private const val CHANNEL = "storage_maintenance_v1"
        private const val NOTICE = 0x54724d
        private const val TOKEN = "invocation"
        private const val PAUSE = "com.ofairyo.gridtimer.PAUSE_STORAGE"
        private const val WATCH = "com.ofairyo.gridtimer.WATCH_STORAGE"

        fun watch(context: android.content.Context, token: Long) {
            val request = android.content.Intent(context, StorageMaintenanceService::class.java)
                .setAction(WATCH).putExtra(TOKEN, token)
            // A denied foreground launch leaves the normal in-app path usable.
            runCatching { context.startForegroundService(request) }
        }
    }

    private val main = android.os.Handler(android.os.Looper.getMainLooper())
    private val repository by lazy { com.ofairyo.gridtimer.GridTimerApplication.timerRepository(this) }
    private val manager by lazy {
        getSystemService(android.content.Context.NOTIFICATION_SERVICE) as android.app.NotificationManager
    }
    private var invocation = 0L
    private var lock: android.os.PowerManager.WakeLock? = null
    private var renewal = 0L
    private var notifiedAt = 0L
    private var notifiedPhase: StorageMaintenancePhase? = null
    private val chinese get() = resources.configuration.locales[0]?.language == "zh"
    private val tick = Runnable { updateNotice() }

    override fun onBind(intent: android.content.Intent): android.os.IBinder? = null

    override fun onStartCommand(intent: android.content.Intent?, flags: Int, startId: Int): Int {
        val id = intent?.getLongExtra(TOKEN, 0L) ?: 0L
        if (intent?.action == PAUSE) {
            if (id != 0L && id == invocation && id == repository.storageInvocation) {
                repository.pauseStorageMaintenance()
            }
            if (invocation == 0L) stopSelfResult(startId)
            return START_NOT_STICKY
        }
        if (intent?.action != WATCH || id == 0L) {
            if (invocation == 0L) stopSelfResult(startId)
            return START_NOT_STICKY
        }
        try {
            manager.createNotificationChannel(android.app.NotificationChannel(
                CHANNEL, if (chinese) "存储整理" else "Storage maintenance",
                android.app.NotificationManager.IMPORTANCE_LOW
            ).apply { setShowBadge(false) })
            val initial = notice(StorageMaintenanceState(StorageMaintenancePhase.WAITING), id)
            if (android.os.Build.VERSION.SDK_INT >= 29) {
                startForeground(NOTICE, initial, android.content.pm.ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
            } else startForeground(NOTICE, initial)
            main.removeCallbacks(tick)
            invocation = id
            notifiedPhase = null
            updateNotice()
        } catch (_: RuntimeException) {
            finishWatching()
        }
        return START_NOT_STICKY
    }

    private fun updateNotice() {
        val state = repository.storageMaintenanceState.value
        if (invocation == 0L || repository.storageInvocation != invocation || !state.phase.running) {
            finishWatching()
            return
        }
        val now = android.os.SystemClock.elapsedRealtime()
        // Only the user-requested operation holds a CPU lease. Each lease
        // expires independently, even if the process fails to run cleanup.
        if (now >= renewal) {
            runCatching {
                if (lock == null) {
                    val power = getSystemService(android.content.Context.POWER_SERVICE) as android.os.PowerManager
                    lock = power.newWakeLock(android.os.PowerManager.PARTIAL_WAKE_LOCK,
                        "tenfold:StorageMaintenance").apply { setReferenceCounted(false) }
                }
                lock?.acquire(240_000L)
            }
            renewal = now + 120_000L
        }
        repository.reportStorageService(invocation, lock?.isHeld == true)
        if (state.phase != notifiedPhase || now - notifiedAt >= 5000L) {
            // Notification permission is optional. Do not prompt or change any
            // permission for maintenance. Android still manages the service.
            if (android.os.Build.VERSION.SDK_INT < 33 ||
                checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS) ==
                    android.content.pm.PackageManager.PERMISSION_GRANTED) {
                runCatching { manager.notify(NOTICE, notice(state, invocation)) }
            }
            notifiedAt = now
            notifiedPhase = state.phase
        }
        main.postDelayed(tick, 1000L)
    }

    private fun notice(state: StorageMaintenanceState, id: Long): android.app.Notification {
        val zh = chinese
        val progress = state.progress
        val converting = state.phase == StorageMaintenancePhase.HISTORY && progress != null
        val text = when {
            converting && progress != null -> if (zh)
                "已检查 " + progress.examined + " / " + progress.total + " 条"
                else "Checked " + progress.examined + " / " + progress.total
            state.phase == StorageMaintenancePhase.COOLING ->
                if (zh) "正在等手机降温，稍后自动继续" else "Waiting for the device to cool"
            state.phase == StorageMaintenancePhase.WAITING ->
                if (zh) "正在核对历史记录和附件" else "Checking history and attachments"
            state.phase == StorageMaintenancePhase.VERIFYING ->
                if (zh) "正在复核整理结果" else "Verifying stored records"
            else -> if (zh) "正在回收数据库空间" else "Reclaiming database space"
        }
        val immutable = android.app.PendingIntent.FLAG_IMMUTABLE or android.app.PendingIntent.FLAG_UPDATE_CURRENT
        val launch = android.content.Intent(this, com.ofairyo.gridtimer.MainActivity::class.java)
            .addFlags(android.content.Intent.FLAG_ACTIVITY_SINGLE_TOP or android.content.Intent.FLAG_ACTIVITY_REORDER_TO_FRONT)
        return android.app.Notification.Builder(this, CHANNEL)
            .setSmallIcon(com.ofairyo.gridtimer.R.drawable.ic_notification_timer)
            .setContentTitle(if (zh) "十倍率 · 存储整理" else "tenfold · Storage maintenance")
            .setContentText(text)
            .setOnlyAlertOnce(true)
            .setOngoing(true)
            .setShowWhen(false)
            .setVisibility(android.app.Notification.VISIBILITY_PRIVATE)
            .setCategory(android.app.Notification.CATEGORY_PROGRESS)
            .setContentIntent(android.app.PendingIntent.getActivity(this, NOTICE, launch, immutable))
            .apply {
                if (converting && progress != null && progress.total > 0L) {
                    setProgress(1000, ((progress.examined * 1000L) / progress.total).coerceIn(0L, 1000L).toInt(), false)
                } else setProgress(0, 0, true)
                if (converting || state.phase == StorageMaintenancePhase.COOLING) {
                    val pause = android.content.Intent(this@StorageMaintenanceService, StorageMaintenanceService::class.java)
                        .setAction(PAUSE).setData(android.net.Uri.fromParts("tenfold-maintenance", id.toString(), null))
                        .putExtra(TOKEN, id)
                    val action = android.app.PendingIntent.getService(this@StorageMaintenanceService, NOTICE, pause, immutable)
                    addAction(android.app.Notification.Action.Builder(
                        android.graphics.drawable.Icon.createWithResource(this@StorageMaintenanceService, android.R.drawable.ic_media_pause),
                        if (zh) "暂停" else "Pause", action).build())
                }
                if (android.os.Build.VERSION.SDK_INT >= 31) {
                    setForegroundServiceBehavior(android.app.Notification.FOREGROUND_SERVICE_IMMEDIATE)
                }
            }.build()
    }

    private fun releaseResources() {
        main.removeCallbacks(tick)
        val token = invocation
        invocation = 0L
        val held = lock
        lock = null
        renewal = 0L
        runCatching { if (held?.isHeld == true) held.release() }
        if (token != 0L) repository.reportStorageService(token, false)
    }

    private fun finishWatching() {
        releaseResources()
        try { stopForeground(STOP_FOREGROUND_REMOVE) } finally { stopSelf() }
    }

    override fun onTimeout(startId: Int, fgsType: Int) {
        if (invocation != 0L && invocation == repository.storageInvocation) repository.pauseStorageMaintenance()
        finishWatching()
    }

    override fun onDestroy() {
        releaseResources()
        super.onDestroy()
    }

    // Aggregate progress only. No identifiers, filenames, text or credentials.
    override fun dump(fd: java.io.FileDescriptor, writer: java.io.PrintWriter, args: Array<out String>) {
        val state = repository.storageMaintenanceState.value
        val p = state.progress
        writer.println("storage phase=" + state.phase + " checked=" + (p?.examined ?: 0L) +
            " total=" + (p?.total ?: 0L) + " converted=" + (p?.rewritten ?: 0L) +
            " bytes=" + (p?.bytes ?: 0L) + " awake=" + (lock?.isHeld == true))
    }
}

"####;
