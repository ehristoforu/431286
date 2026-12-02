package io.netless.app.service

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import io.netless.app.MainActivity
import io.netless.app.engine.ConnectionState
import io.netless.app.engine.DpiConfig
import io.netless.app.engine.EngineLog
import io.netless.app.engine.Extras
import io.netless.app.engine.NativeEngine
import java.util.concurrent.atomic.AtomicBoolean

/** Foreground service that keeps the loopback SOCKS5 shaper alive off-screen. */
class ProxyService : Service() {
    private var token: String? = null
    private var extras: List<String> = emptyList()
    private val started = AtomicBoolean(false)

    override fun onCreate() {
        super.onCreate()
        ensureChannel()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_STOP) {
            stopEverything()
            return START_NOT_STICKY
        }
        if (started.getAndSet(true)) return START_STICKY
        startForegroundCompat()
        ConnectionState.update { it.copy(starting = true, running = false, mode = "socks") }
        val prefs = getSharedPreferences("netless", MODE_PRIVATE)
        val port = prefs.getInt("socks_port", 1081)
        val preset = prefs.getString("dpi_preset", "general") ?: "general"
        val result = NativeEngine.start("dpi.local", DpiConfig.fromPrefs(this))
        if (!result.ok || result.token == null) {
            EngineLog.add("SOCKS start failed: ${result.error ?: "unknown"}")
            ConnectionState.update {
                it.copy(starting = false, running = false, detail = result.error ?: "failed")
            }
            stopEverything()
            return START_NOT_STICKY
        }
        token = result.token
        EngineLog.add("SOCKS5 listening on 127.0.0.1:$port ($preset)")
        // DNS/TG/DPI extras are temporarily disabled. Re-enable with Extras.start(this).
        extras = emptyList()
        ConnectionState.update {
            it.copy(
                running = true,
                starting = false,
                mode = "socks",
                detail = "127.0.0.1:$port" + if (extras.isNotEmpty()) " · +${extras.size}" else "",
                sinceMs = System.currentTimeMillis(),
                socksPort = port,
            )
        }
        updateNotification("SOCKS5 127.0.0.1:$port")
        return START_STICKY
    }

    private fun stopEverything() {
        Extras.stop(extras)
        extras = emptyList()
        token?.let(NativeEngine::stop)
        token = null
        started.set(false)
        ConnectionState.update { ConnectionState.Value() }
        EngineLog.add("SOCKS stopped")
        stopForeground(STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    override fun onDestroy() {
        Extras.stop(extras)
        extras = emptyList()
        token?.let(NativeEngine::stop)
        token = null
        ConnectionState.update { ConnectionState.Value() }
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null

    private fun ensureChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val manager = getSystemService(NotificationManager::class.java)
            manager.createNotificationChannel(
                NotificationChannel(CHANNEL, "Netless proxy", NotificationManager.IMPORTANCE_LOW),
            )
        }
    }

    private fun startForegroundCompat() {
        val note = notification("Starting local proxy")
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startForeground(NOTIFICATION_ID, note, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
        } else {
            startForeground(NOTIFICATION_ID, note)
        }
    }

    private fun notification(text: String): Notification {
        val open = PendingIntent.getActivity(
            this,
            0,
            Intent(this, MainActivity::class.java),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            Notification.Builder(this, CHANNEL)
        } else {
            Notification.Builder(this)
        }
        return builder
            .setContentTitle("Netless")
            .setContentText(text)
            .setSmallIcon(android.R.drawable.stat_sys_upload)
            .setOngoing(true)
            .setContentIntent(open)
            .build()
    }

    private fun updateNotification(text: String) {
        val manager = getSystemService(NotificationManager::class.java)
        manager.notify(NOTIFICATION_ID, notification(text))
    }

    companion object {
        private const val CHANNEL = "netless_proxy"
        private const val NOTIFICATION_ID = 42
        const val ACTION_STOP = "io.netless.app.STOP_PROXY"

        fun start(context: Context) {
            val intent = Intent(context, ProxyService::class.java)
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                context.startForegroundService(intent)
            } else {
                context.startService(intent)
            }
        }

        fun stop(context: Context) {
            context.startService(Intent(context, ProxyService::class.java).setAction(ACTION_STOP))
        }
    }
}
