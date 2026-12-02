package io.netless.app.service

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.LocalSocket
import android.net.LocalSocketAddress
import android.net.VpnService
import android.os.Build
import android.os.ParcelFileDescriptor
import io.netless.app.MainActivity
import io.netless.app.engine.ConnectionState
import io.netless.app.engine.EngineLog
import java.io.BufferedReader
import java.io.File

/**
 * CSQTT runs as a Go process. The process authenticates, receives TUNCONF from
 * the server, then we build the Android TUN from that address and hand the fd
 * over a unix socket.
 */
class CsqttService : VpnService() {
    private var process: Process? = null
    private var tun: ParcelFileDescriptor? = null
    private var socket: LocalSocket? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_STOP) {
            shutdown()
            return START_NOT_STICKY
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            getSystemService(NotificationManager::class.java).createNotificationChannel(
                NotificationChannel(CHANNEL, "Netless CSQTT", NotificationManager.IMPORTANCE_LOW),
            )
        }
        val note = notification("Starting CSQTT")
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startForeground(NOTIFICATION_ID, note, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
        } else {
            startForeground(NOTIFICATION_ID, note)
        }
        ConnectionState.update { it.copy(starting = true, running = false, mode = "csqtt") }
        Thread { runTunnel() }.start()
        return START_STICKY
    }

    private fun runTunnel() {
        try {
            val prefs = getSharedPreferences("netless", MODE_PRIVATE)
            val link = prefs.getString("csqtt_link", "") ?: ""
            if (link.isBlank()) error("CSQTT: вставь csqtt:// ключ")
            val vk = prefs.getString("vk_hashes", "") ?: ""
            val workers = prefs.getString("csqtt_workers", "4") ?: "4"
            val binary = File(applicationInfo.nativeLibraryDir, "libcsqtt.so")
            if (!binary.exists()) error("CSQTT: libcsqtt.so отсутствует в сборке")
            val sock = File(filesDir, "csqtt-fd.sock").absolutePath
            File(sock).delete()
            val args = mutableListOf(
                binary.absolutePath,
                "-link", link,
                "-workers", workers,
                "-sock", sock,
            )
            if (vk.isNotBlank()) args += listOf("-vk", vk)
            val proc = ProcessBuilder(args)
                .directory(filesDir)
                .redirectErrorStream(true)
                .start()
            process = proc
            val reader = proc.inputStream.bufferedReader()
            var config: Pair<String, String>? = null
            var line: String?
            while (reader.readLine().also { line = it } != null) {
                val text = line ?: continue
                EngineLog.add("CSQTT: $text")
                if (text.startsWith("TUNCONF:")) {
                    val parts = text.removePrefix("TUNCONF:").split(':')
                    if (parts.size >= 2) config = parts[0] to parts[1]
                    break
                }
            }
            val (ip, dns) = config ?: error("CSQTT: сервер не выдал TUNCONF")
            val builder = Builder()
                .setSession("Netless CSQTT")
                .setMtu(1300)
                .addAddress(ip, 24)
                .addRoute("0.0.0.0", 0)
                .addDnsServer(dns)
            runCatching { builder.addDisallowedApplication(packageName) }
            tun = builder.establish() ?: error("CSQTT: VPN permission denied")
            val local = LocalSocket()
            local.connect(LocalSocketAddress(sock, LocalSocketAddress.Namespace.FILESYSTEM))
            local.setFileDescriptorsForSend(arrayOf(tun!!.fileDescriptor))
            local.outputStream.write(1)
            local.outputStream.flush()
            socket = local
            EngineLog.add("CSQTT: TUN $ip, DNS $dns")
            ConnectionState.update {
                it.copy(running = true, starting = false, mode = "csqtt", detail = "$ip · $dns", sinceMs = System.currentTimeMillis())
            }
            getSystemService(NotificationManager::class.java).notify(NOTIFICATION_ID, notification("CSQTT · $ip"))
            // Keep reading logs until the process ends.
            while (reader.readLine().also { line = it } != null) {
                EngineLog.add("CSQTT: ${line}")
            }
            shutdown()
        } catch (error: Throwable) {
            EngineLog.add("CSQTT failed: ${error.message}")
            ConnectionState.update { it.copy(starting = false, running = false, detail = error.message ?: "failed") }
            shutdown()
        }
    }

    private fun shutdown() {
        runCatching { socket?.close() }
        socket = null
        runCatching { tun?.close() }
        tun = null
        runCatching { process?.destroy() }
        process = null
        ConnectionState.update { ConnectionState.Value() }
        stopForeground(STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    override fun onDestroy() {
        runCatching { socket?.close() }
        runCatching { tun?.close() }
        runCatching { process?.destroy() }
        ConnectionState.update { ConnectionState.Value() }
        super.onDestroy()
    }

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

    companion object {
        private const val CHANNEL = "netless_csqtt"
        private const val NOTIFICATION_ID = 46
        const val ACTION_STOP = "io.netless.app.STOP_CSQTT"

        fun start(context: Context) {
            val intent = Intent(context, CsqttService::class.java)
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) context.startForegroundService(intent)
            else context.startService(intent)
        }

        fun stop(context: Context) {
            context.startService(Intent(context, CsqttService::class.java).setAction(ACTION_STOP))
        }
    }
}
