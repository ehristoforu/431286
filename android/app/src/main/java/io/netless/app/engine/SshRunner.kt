package io.netless.app.engine

import com.jcraft.jsch.ChannelExec
import com.jcraft.jsch.JSch
import com.jcraft.jsch.Session
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.ByteArrayOutputStream
import java.util.Properties

/**
 * Minimal SSH command runner used by the PUSH tab. It runs one fixed command per
 * action; callers must obtain it from [NativeEngine.sshCommand] so host and user
 * validation happens in Rust before anything is sent.
 */
object SshRunner {
    suspend fun run(
        host: String,
        port: Int,
        user: String,
        password: String,
        command: String,
        timeoutMs: Int = 20_000,
        stdin: String? = null,
    ): Result<String> = withContext(Dispatchers.IO) {
        var session: Session? = null
        try {
            val jsch = JSch()
            session = jsch.getSession(user, host, port)
            session.setPassword(password)
            session.setConfig(
                Properties().apply {
                    put("StrictHostKeyChecking", "accept-new")
                    put("PreferredAuthentications", "password,keyboard-interactive")
                },
            )
            session.setTimeout(timeoutMs)
            session.connect(timeoutMs)
            val channel = session.openChannel("exec") as ChannelExec
            channel.setCommand(command)
            val stderr = ByteArrayOutputStream()
            channel.setErrStream(stderr)
            val input = channel.inputStream
            channel.connect(timeoutMs)
            if (stdin != null) {
                channel.outputStream.use { it.write(stdin.toByteArray()) }
            }
            val output = input.bufferedReader().use { it.readText() }
            channel.disconnect()
            val errors = stderr.toString().trim()
            if (errors.isNotEmpty()) Result.success("$output\n$errors".trim()) else Result.success(output.trim())
        } catch (error: Throwable) {
            Result.failure(error)
        } finally {
            runCatching { session?.disconnect() }
        }
    }

    /** Run a reviewed script as root through `sudo bash -s` (stdin, not argv). */
    suspend fun runScript(
        host: String,
        port: Int,
        user: String,
        password: String,
        script: String,
        timeoutMs: Int = 120_000,
    ): Result<String> = run(host, port, user, password, "sudo bash -s", timeoutMs, script)

    /** Upload one file over SFTP before running an installer. */
    suspend fun upload(
        host: String,
        port: Int,
        user: String,
        password: String,
        local: java.io.File,
        remote: String,
    ): Result<Unit> = withContext(Dispatchers.IO) {
        var session: Session? = null
        try {
            val jsch = JSch()
            session = jsch.getSession(user, host, port)
            session.setPassword(password)
            session.setConfig(
                Properties().apply {
                    put("StrictHostKeyChecking", "accept-new")
                    put("PreferredAuthentications", "password,keyboard-interactive")
                },
            )
            session.connect(20_000)
            val channel = session.openChannel("sftp") as com.jcraft.jsch.ChannelSftp
            channel.connect(20_000)
            channel.put(local.absolutePath, remote)
            channel.disconnect()
            Result.success(Unit)
        } catch (error: Throwable) {
            Result.failure(error)
        } finally {
            runCatching { session?.disconnect() }
        }
    }
}
