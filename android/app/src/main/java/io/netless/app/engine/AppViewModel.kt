package io.netless.app.engine

import android.app.Application
import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import io.netless.app.ui.Language
import kotlinx.coroutines.launch

data class ServerUi(
    val host: String = "",
    val port: String = "22",
    val user: String = "root",
    val password: String = "",
    val output: String = "",
    val busy: Boolean = false,
    val installed: Boolean = false,
)

data class ServerUser(val name: String, val secret: String)

class AppViewModel(application: Application) : AndroidViewModel(application) {
    private val prefs = application.getSharedPreferences("netless", Context.MODE_PRIVATE)

    var language by mutableStateOf(if (prefs.getString("language", "ru") == "en") Language.EN else Language.RU)
        private set

    var wdttPort by mutableStateOf(prefs.getInt("wdtt_port", 1082))
    var engineMode by mutableStateOf(prefs.getString("engine_mode", "wdtt") ?: "wdtt")
    var openfluxTransport by mutableStateOf(prefs.getString("openflux_transport", "yandex") ?: "yandex")
    var openfluxUrl by mutableStateOf(prefs.getString("openflux_url", "") ?: "")
    var openfluxPort by mutableStateOf(prefs.getInt("openflux_port", 1083))
    var csqttLink by mutableStateOf(prefs.getString("csqtt_link", "") ?: "")
    var csqttWorkers by mutableStateOf(prefs.getString("csqtt_workers", "4") ?: "4")
    var lteServer by mutableStateOf(prefs.getString("lte_server", "") ?: "")
    var ltePort by mutableStateOf(prefs.getString("lte_port", "443") ?: "443")
    var ltePassword by mutableStateOf(prefs.getString("lte_password", "") ?: "")
    var vkHashes by mutableStateOf(prefs.getString("vk_hashes", "") ?: "")
    var vkToken by mutableStateOf(prefs.getString("vk_token", "") ?: "")
    var workers by mutableStateOf(prefs.getString("workers", "18") ?: "18")

    var logs by mutableStateOf(EngineLog.lines.value)
        private set

    var server by mutableStateOf(
        ServerUi(
            host = prefs.getString("srv_host", "") ?: "",
            user = prefs.getString("srv_user", "root") ?: "root",
        ),
    )
    var updateStatus by mutableStateOf("")
    var users by mutableStateOf(listOf(ServerUser("owner", "")))
        private set

    var importedProfiles by mutableStateOf(loadImported())
        private set
    var importStatus by mutableStateOf("")

    init {
        viewModelScope.launch {
            EngineLog.lines.collect { logs = it }
        }
    }

    fun updateLanguage(value: Language) {
        language = value
        prefs.edit().putString("language", if (value == Language.RU) "ru" else "en").apply()
    }

    fun save() {
        prefs.edit()
            .putInt("wdtt_port", wdttPort)
            .putString("engine_mode", engineMode)
            .putString("openflux_transport", openfluxTransport)
            .putString("openflux_url", openfluxUrl)
            .putInt("openflux_port", openfluxPort)
            .putString("csqtt_link", csqttLink)
            .putString("csqtt_workers", csqttWorkers)
            .putString("vk_hashes", vkHashes)
            .putString("vk_token", vkToken)
            .putString("workers", workers)
            .putString("lte_server", lteServer)
            .putString("lte_port", ltePort)
            .putString("lte_password", ltePassword)
            .putString("srv_host", server.host)
            .putString("srv_user", server.user)
            .apply()
    }

    fun importKey(raw: String) {
        val result = KeyImporter.parse(raw)
        if (!result.ok || result.profile == null) {
            importStatus = result.error ?: "invalid link"
            return
        }
        val profile = result.profile
        importedProfiles = importedProfiles.filterNot { it.link == profile.link } + profile
        persistImported()
        importStatus = "ok: ${profile.kind} ${profile.host}:${profile.port}"
        when (profile.kind) {
            "wdtt", "qwdtt", "wireguard", "csqtt", "openflux", "turn" -> {
                lteServer = profile.host
                if (profile.port > 0) ltePort = profile.port.toString()
                ltePassword = profile.password
                if (profile.kind == "csqtt") {
                    csqttLink = profile.link
                }
                if (profile.kind == "qwdtt") {
                    profile.extra.split(';').forEach { part ->
                        when {
                            part.startsWith("hashes=") -> vkHashes = part.removePrefix("hashes=")
                            part.startsWith("workers=") -> workers = part.removePrefix("workers=")
                        }
                    }
                }
            }
            else -> {}
        }
        save()
    }

    fun useImported(profile: ImportedProfile) = importKey(profile.link)

    fun removeImported(profile: ImportedProfile) {
        importedProfiles = importedProfiles.filterNot { it.id == profile.id }
        persistImported()
    }

    private fun persistImported() {
        val array = org.json.JSONArray()
        importedProfiles.forEach {
            array.put(
                org.json.JSONObject()
                    .put("id", it.id).put("kind", it.kind).put("name", it.name)
                    .put("link", it.link).put("host", it.host).put("port", it.port)
                    .put("password", it.password).put("extra", it.extra),
            )
        }
        prefs.edit().putString("imported_profiles", array.toString()).apply()
    }

    private fun loadImported(): List<ImportedProfile> {
        val raw = prefs.getString("imported_profiles", "[]") ?: "[]"
        return runCatching {
            val array = org.json.JSONArray(raw)
            (0 until array.length()).map { index ->
                val item = array.getJSONObject(index)
                ImportedProfile(
                    id = item.optString("id"), kind = item.optString("kind"),
                    name = item.optString("name"), link = item.optString("link"),
                    host = item.optString("host"), port = item.optInt("port"),
                    password = item.optString("password"), extra = item.optString("extra"),
                )
            }
        }.getOrDefault(emptyList())
    }

    fun runServerAction(action: String) {
        viewModelScope.launch {
            server = server.copy(busy = true, output = "")
            if (action == "install") {
                deployServer()
                return@launch
            }
            val command = when (action) {
                "restart" -> "sudo systemctl restart wdtt"
                "update" -> "sudo systemctl restart wdtt"
                "remove" -> "sudo bash -c 'systemctl disable --now wdtt 2>/dev/null; rm -f /etc/systemd/system/wdtt.service /usr/local/bin/wdtt-server; systemctl daemon-reload'"
                "status" -> "systemctl status wdtt --no-pager"
                else -> "journalctl -u wdtt -n 80 --no-pager"
            }
            val result = SshRunner.run(
                host = server.host,
                port = server.port.toIntOrNull() ?: 22,
                user = server.user,
                password = server.password,
                command = command,
            )
            server = result.fold(
                onSuccess = { server.copy(busy = false, output = it) },
                onFailure = { server.copy(busy = false, output = "error: ${it.message}") },
            )
        }
    }

    private suspend fun deployServer() {
        try {
            val context = getApplication<android.app.Application>()
            val port = server.port.toIntOrNull() ?: 22
            val cache = context.cacheDir
            val binary = java.io.File(cache, "wdtt-server")
            val script = java.io.File(cache, "deploy.sh")
            val passwordFile = java.io.File(cache, "wdtt-main.password")
            val tokenFile = java.io.File(cache, "wdtt-admin.token")
            context.assets.open("wdtt-server").use { input -> binary.outputStream().use { input.copyTo(it) } }
            context.assets.open("deploy.sh").use { input -> script.outputStream().use { input.copyTo(it) } }
            val ownerPassword = randomSecret()
            passwordFile.writeText(ownerPassword)
            tokenFile.writeText(randomSecret())
            val files = listOf(
                binary to "/tmp/wdtt-server",
                script to "/tmp/deploy.sh",
                passwordFile to "/tmp/wdtt-main.password",
                tokenFile to "/tmp/wdtt-admin.token",
            )
            for ((local, remote) in files) {
                val uploaded = SshRunner.upload(server.host, port, server.user, server.password, local, remote)
                if (uploaded.isFailure) {
                    server = server.copy(busy = false, output = "upload $remote failed: ${uploaded.exceptionOrNull()?.message}")
                    return
                }
                EngineLog.add("PUSH: uploaded $remote")
            }
            val result = SshRunner.run(
                host = server.host,
                port = port,
                user = server.user,
                password = server.password,
                command = "sudo bash /tmp/deploy.sh",
                timeoutMs = 300_000,
            )
            result.onSuccess { output ->
                server = server.copy(
                    busy = false,
                    installed = true,
                    output = "$output\n\nOWNER PASSWORD: $ownerPassword\nADMIN TOKEN: ${tokenFile.readText()}",
                )
                EngineLog.add("PUSH: WDTT server installed")
            }.onFailure {
                server = server.copy(busy = false, output = "install failed: ${it.message}")
            }
            binary.delete()
            script.delete()
            passwordFile.delete()
            tokenFile.delete()
        } catch (error: Throwable) {
            server = server.copy(busy = false, output = "install failed: ${error.message}")
        }
    }

    fun installScript(): String = FALLBACK_SCRIPT

    fun addUser(name: String) {
        val clean = name.trim()
        if (clean.isEmpty() || users.any { it.name == clean }) return
        users = users + ServerUser(clean, randomSecret())
    }

    fun removeUser(name: String) {
        users = users.filterNot { it.name == name }
    }

    fun rotateUser(name: String) {
        users = users.map { if (it.name == name) it.copy(secret = randomSecret()) else it }
    }

    private fun randomSecret(): String {
        val bytes = ByteArray(24).also(java.security.SecureRandom()::nextBytes)
        return bytes.joinToString("") { "%02x".format(it) }
    }

    companion object {
        private val FALLBACK_SCRIPT = """
            #!/usr/bin/env bash
            # Netless relay installer placeholder. The canonical script lives in scripts/install-server.sh.
            set -euo pipefail
            echo "Netless relay: use scripts/install-server.sh on Ubuntu 22.04"
        """.trimIndent()
    }
}
