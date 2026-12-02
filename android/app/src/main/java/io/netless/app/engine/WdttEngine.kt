package io.netless.app.engine

import android.content.Context
import java.io.File
import java.util.concurrent.TimeUnit

/**
 * Runs the vendored Go WDTT client as a separate process in SOCKS5 mode.
 * The binary is shipped as libclient.so so Android extracts it into
 * nativeLibraryDir with the executable bit set.
 */
object WdttEngine {
    @Volatile private var process: Process? = null
    @Volatile private var reader: Thread? = null

    fun isRunning(): Boolean = process?.isAlive == true

    fun start(context: Context): Result<String> {
        if (isRunning()) return Result.success("already running")
        val prefs = context.getSharedPreferences("netless", Context.MODE_PRIVATE)
        val host = prefs.getString("lte_server", "") ?: ""
        val port = prefs.getString("lte_port", "443") ?: "443"
        if (host.isBlank()) return Result.failure(IllegalArgumentException("WDTT: укажи сервер"))
        val binary = File(context.applicationInfo.nativeLibraryDir, "libclient.so")
        if (!binary.exists()) {
            return Result.failure(IllegalStateException("WDTT: libclient.so отсутствует в этой сборке"))
        }
        val listenPort = prefs.getInt("wdtt_port", 1082)
        val args = mutableListOf(
            binary.absolutePath,
            "-peer", "$host:$port",
            "-n", (prefs.getString("workers", "18") ?: "18"),
            "-listen", "127.0.0.1:$listenPort",
            "-mode", "socks",
            "-socks", "127.0.0.1:$listenPort",
            "-password", prefs.getString("lte_password", "") ?: "",
        )
        val hashes = prefs.getString("vk_hashes", "") ?: ""
        if (hashes.isNotBlank()) args += listOf("-vk", hashes)
        val token = prefs.getString("vk_token", "") ?: ""
        if (token.isNotBlank()) {
            // Token is written to the credentials file expected by the Go client.
            runCatching { File(context.filesDir, "vk-creds.txt").writeText(token) }
            args += listOf("-vk-auth", "account", "-vk-creds-file", File(context.filesDir, "vk-creds.txt").absolutePath)
        }
        val pb = ProcessBuilder(args)
        pb.directory(context.filesDir)
        pb.redirectErrorStream(true)
        pb.environment()["LD_LIBRARY_PATH"] = context.applicationInfo.nativeLibraryDir
        val proc = pb.start()
        process = proc
        reader = Thread {
            runCatching {
                proc.inputStream.bufferedReader().forEachLine { line ->
                    if (line.isNotBlank()) EngineLog.add("WDTT: $line")
                }
            }
            EngineLog.add("WDTT process exited")
        }.also { it.isDaemon = true; it.start() }
        return Result.success("127.0.0.1:$listenPort")
    }

    fun stop() {
        process?.let {
            runCatching { it.outputStream.write("STOP\n".toByteArray()); it.outputStream.flush() }
            runCatching { it.waitFor(2, TimeUnit.SECONDS) }
            runCatching { it.destroy() }
        }
        process = null
        reader = null
    }
}
