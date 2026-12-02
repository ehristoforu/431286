package io.netless.app.engine

import android.content.Context
import java.io.File
import java.util.concurrent.TimeUnit

/** Runs the vendored Go OpenFlux client as a SOCKS5 process. */
object OpenFluxEngine {
    @Volatile private var process: Process? = null

    fun isRunning(): Boolean = process?.isAlive == true

    fun start(context: Context): Result<String> {
        if (isRunning()) return Result.success("already running")
        val prefs = context.getSharedPreferences("netless", Context.MODE_PRIVATE)
        val port = prefs.getInt("openflux_port", 1083)
        val transport = prefs.getString("openflux_transport", "yandex") ?: "yandex"
        val url = prefs.getString("openflux_url", "") ?: ""
        val binary = File(context.applicationInfo.nativeLibraryDir, "libopenflux.so")
        if (!binary.exists()) return Result.failure(IllegalStateException("OpenFlux: libopenflux.so отсутствует"))
        val args = mutableListOf(
            binary.absolutePath,
            "-role", "client",
            "-inbound", "socks5",
            "-socks5", "127.0.0.1:$port",
            "-transport", transport,
        )
        if (url.isNotBlank()) args += listOf("-url", url)
        val pb = ProcessBuilder(args)
        pb.directory(context.filesDir)
        pb.redirectErrorStream(true)
        pb.environment()["LD_LIBRARY_PATH"] = context.applicationInfo.nativeLibraryDir
        val proc = pb.start()
        process = proc
        Thread {
            runCatching {
                proc.inputStream.bufferedReader().forEachLine { line ->
                    if (line.isNotBlank()) EngineLog.add("OPENFLUX: $line")
                }
            }
            EngineLog.add("OpenFlux process exited")
        }.also { it.isDaemon = true; it.start() }
        return Result.success("127.0.0.1:$port")
    }

    fun stop() {
        process?.let {
            runCatching { it.destroy() }
            runCatching { it.waitFor(2, TimeUnit.SECONDS) }
            if (it.isAlive) runCatching { it.destroyForcibly() }
        }
        process = null
    }
}
