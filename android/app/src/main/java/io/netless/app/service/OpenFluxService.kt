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
import io.netless.app.engine.EngineLog
import io.netless.app.engine.OpenFluxEngine

class OpenFluxService : Service() {
    override fun onCreate() {
        super.onCreate()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            getSystemService(NotificationManager::class.java).createNotificationChannel(
                NotificationChannel(CHANNEL, "Netless OpenFlux", NotificationManager.IMPORTANCE_LOW),
            )
        }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_STOP) {
            shutdown()
            return START_NOT_STICKY
        }
        val note = notification("Starting OpenFlux")
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startForeground(NOTIFICATION_ID, note, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
        } else {
            startForeground(NOTIFICATION_ID, note)
        }
        ConnectionState.update { it.copy(starting = true, running = false, mode = "openflux") }
        val result = OpenFluxEngine.start(this)
        if (result.isFailure) {
            val error = result.exceptionOrNull()?.message ?: "OpenFlux failed"
            EngineLog.add(error)
            ConnectionState.update { it.copy(starting = false, running = false, detail = error) }
            shutdown()
            return START_NOT_STICKY
        }
        val address = result.getOrDefault("127.0.0.1:1083")
        EngineLog.add("OpenFlux SOCKS5 on $address")
        ConnectionState.update {
            it.copy(running = true, starting = false, mode = "openflux", detail = address, sinceMs = System.currentTimeMillis())
        }
        updateNotification("OpenFlux · $address")
        return START_STICKY
    }

    private fun shutdown() {
        OpenFluxEngine.stop()
        ConnectionState.update { ConnectionState.Value() }
        stopForeground(STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    override fun onDestroy() {
        OpenFluxEngine.stop()
        ConnectionState.update { ConnectionState.Value() }
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null

    private fun notification(text: String): Notification {
        val open = PendingIntent.getActivity(
            this, 0, Intent(this, MainActivity::class.java),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) Notification.Builder(this, CHANNEL)
        else Notification.Builder(this)
        return builder.setContentTitle("Netless").setContentText(text)
            .setSmallIcon(android.R.drawable.ic_dialog_info).setOngoing(true).setContentIntent(open).build()
    }

    private fun updateNotification(text: String) {
        getSystemService(NotificationManager::class.java).notify(NOTIFICATION_ID, notification(text))
    }

    companion object {
        private const val CHANNEL = "netless_openflux"
        private const val NOTIFICATION_ID = 45
        const val ACTION_STOP = "io.netless.app.STOP_OPENFLUX"

        fun start(context: Context) {
            val intent = Intent(context, OpenFluxService::class.java)
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) context.startForegroundService(intent)
            else context.startService(intent)
        }

        fun stop(context: Context) {
            context.startService(Intent(context, OpenFluxService::class.java).setAction(ACTION_STOP))
        }
    }
}
