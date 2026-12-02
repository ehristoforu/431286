package io.netless.app.service

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.VpnService
import android.os.Build
import android.os.ParcelFileDescriptor
import hev.htproxy.TProxyService
import io.netless.app.MainActivity
import io.netless.app.engine.ConnectionState
import io.netless.app.engine.DpiConfig
import io.netless.app.engine.EngineLog
import io.netless.app.engine.Extras
import io.netless.app.engine.NativeEngine
import java.io.File

/**
 * System VPN: Android TUN -> hev-socks5-tunnel -> local Socks5 (DPI shaper) ->
 * the destination chosen by the app. Our own process is excluded from the VPN
 * route so the upstream Socks5 socket does not loop back into the tunnel.
 */
class NetlessVpnService : VpnService() {
    private var tun: ParcelFileDescriptor? = null
    private var token: String? = null
    private var extras: List<String> = emptyList()
    private var configFile: File? = null

    override fun onCreate() {
        super.onCreate()
        ensureChannel()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_STOP) {
            shutdown()
            return START_NOT_STICKY
        }
        startForegroundCompat()
        ConnectionState.update { it.copy(starting = true, running = false, mode = "vpn") }
        return try {
            startTunnel()
            START_STICKY
        } catch (error: Throwable) {
            EngineLog.add("VPN start failed: ${error.message}")
            ConnectionState.update {
                it.copy(starting = false, running = false, detail = error.message ?: "failed")
            }
            shutdown()
            START_NOT_STICKY
        }
    }

    private fun startTunnel() {
        val prefs = getSharedPreferences("netless", MODE_PRIVATE)
        val port = prefs.getInt("socks_port", 1081)
        val preset = prefs.getString("dpi_preset", "general") ?: "general"
        val dns1 = prefs.getString("vpn_dns1", "1.1.1.1") ?: "1.1.1.1"
        val dns2 = prefs.getString("vpn_dns2", "9.9.9.9") ?: "9.9.9.9"
        val mtu = prefs.getInt("vpn_mtu", 1500).coerceIn(1280, 8500)

        val engine = NativeEngine.start("dpi.local", DpiConfig.fromPrefs(this))
        if (!engine.ok || engine.token == null) {
            throw IllegalStateException(engine.error ?: "local shaper did not start")
        }
        token = engine.token
        EngineLog.add("VPN: local SOCKS5 on 127.0.0.1:$port ($preset)")

        val builder = Builder()
            .setSession("Netless")
            .setMtu(mtu)
            .addAddress("10.111.0.2", 32)
            .addRoute("0.0.0.0", 0)
            .addDnsServer(dns1)
            .addDnsServer(dns2)
        runCatching {
            builder.addAddress("fd00:1111::2", 128)
            builder.addRoute("::", 0)
        }
        // The tunnel engine itself must not be routed back into the tunnel.
        runCatching { builder.addDisallowedApplication(packageName) }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            builder.setMetered(false)
        }
        tun = builder.establish() ?: throw IllegalStateException("VPN permission was not granted")

        val config = File(filesDir, "hev-socks5.yaml").apply {
            writeText(
                """
                tunnel:
                  name: tun0
                  mtu: $mtu
                  ipv4: 10.111.0.2
                  ipv6: 'fd00:1111::2'
                  icmp: 'off'
                socks5:
                  address: 127.0.0.1
                  port: $port
                  udp: 'udp'
                misc:
                  log-level: 'warn'
                  task-stack-size: 86016
                  tcp-buffer-size: 65536
                """.trimIndent(),
            )
        }
        configFile = config
        if (!TProxyService.TProxyStartService(config.absolutePath, tun!!.fd)) {
            throw IllegalStateException("hev-socks5-tunnel refused to start")
        }
        // DNS/TG/DPI extras are temporarily disabled. Re-enable with Extras.start(this).
        extras = emptyList()
        EngineLog.add("VPN established: 10.111.0.2, DNS $dns1/$dns2")
        ConnectionState.update {
            it.copy(
                running = true,
                starting = false,
                mode = "vpn",
                detail = "10.111.0.2 · DNS $dns1",
                sinceMs = System.currentTimeMillis(),
                socksPort = port,
            )
        }
        updateNotification("VPN active · 10.111.0.2")
    }

    override fun onRevoke() {
        EngineLog.add("VPN permission revoked by the system")
        shutdown()
        super.onRevoke()
    }

    private fun shutdown() {
        runCatching { TProxyService.TProxyStopService() }
        runCatching { tun?.close() }
        tun = null
        Extras.stop(extras)
        extras = emptyList()
        token?.let(NativeEngine::stop)
        token = null
        configFile?.delete()
        configFile = null
        ConnectionState.update { ConnectionState.Value() }
        EngineLog.add("VPN stopped")
        stopForeground(STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    override fun onDestroy() {
        runCatching { TProxyService.TProxyStopService() }
        runCatching { tun?.close() }
        Extras.stop(extras)
        extras = emptyList()
        token?.let(NativeEngine::stop)
        token = null
        ConnectionState.update { ConnectionState.Value() }
        super.onDestroy()
    }

    private fun startForegroundCompat() {
        val notification = notification("Preparing VPN")
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startForeground(
                NOTIFICATION_ID,
                notification,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE,
            )
        } else {
            startForeground(NOTIFICATION_ID, notification)
        }
    }

    private fun ensureChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            getSystemService(NotificationManager::class.java).createNotificationChannel(
                NotificationChannel(CHANNEL, "Netless VPN", NotificationManager.IMPORTANCE_LOW),
            )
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
            .setSmallIcon(android.R.drawable.ic_dialog_info)
            .setOngoing(true)
            .setContentIntent(open)
            .build()
    }

    private fun updateNotification(text: String) {
        getSystemService(NotificationManager::class.java).notify(NOTIFICATION_ID, notification(text))
    }

    companion object {
        private const val CHANNEL = "netless_vpn"
        private const val NOTIFICATION_ID = 43
        const val ACTION_STOP = "io.netless.app.STOP_VPN"

        fun start(context: Context) {
            val intent = Intent(context, NetlessVpnService::class.java)
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                context.startForegroundService(intent)
            } else {
                context.startService(intent)
            }
        }

        fun stop(context: Context) {
            context.startService(Intent(context, NetlessVpnService::class.java).setAction(ACTION_STOP))
        }

        /** [txPackets, txBytes, rxPackets, rxBytes] or zeros when stopped. */
        fun stats(): LongArray = runCatching { TProxyService.TProxyGetStats() }
            .getOrElse { longArrayOf(0, 0, 0, 0) }

        fun isRunning(): Boolean = runCatching { TProxyService.TProxyIsRunning() }.getOrDefault(false)
    }
}
