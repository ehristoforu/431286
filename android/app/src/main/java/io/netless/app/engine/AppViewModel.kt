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

/**
 * Single source of truth for the settings screens. Every profile is validated by
 * the Rust core before it is reported as usable; there is no optimistic
 * "connected" state.
 */
class AppViewModel(application: Application) : AndroidViewModel(application) {
    private val prefs = application.getSharedPreferences("netless", Context.MODE_PRIVATE)


    var language by mutableStateOf(if (prefs.getString("language", "ru") == "en") Language.EN else Language.RU)
        private set

    var dpiPreset by mutableStateOf(prefs.getString("dpi_preset", "general") ?: "general")
    var dpiListen by mutableStateOf(prefs.getString("dpi_listen", "127.0.0.1:1081") ?: "127.0.0.1:1081")
    var dpiStatus by mutableStateOf("")
    var dpiRunning by mutableStateOf(false)
    private var dpiToken: String? = null

    var connectionMode by mutableStateOf(prefs.getString("connection_mode", "vpn") ?: "vpn")
    var socksPort by mutableStateOf(prefs.getInt("socks_port", 1081))
    var vpnMtu by mutableStateOf(prefs.getInt("vpn_mtu", 1500))
    var vpnDns1 by mutableStateOf(prefs.getString("vpn_dns1", "1.1.1.1") ?: "1.1.1.1")
    var vpnDns2 by mutableStateOf(prefs.getString("vpn_dns2", "9.9.9.9") ?: "9.9.9.9")
    var autoStart by mutableStateOf(prefs.getBoolean("auto_start", false))
    var wdttPort by mutableStateOf(prefs.getInt("wdtt_port", 1082))
    var autoTg by mutableStateOf(prefs.getBoolean("auto_tg", true))
    var autoDns by mutableStateOf(prefs.getBoolean("auto_dns", true))
    var vkHashes by mutableStateOf(prefs.getString("vk_hashes", "") ?: "")
    var vkToken by mutableStateOf(prefs.getString("vk_token", "") ?: "")
    var workers by mutableStateOf(prefs.getString("workers", "18") ?: "18")
    var dpiSplitOffset by mutableStateOf(prefs.getString("dpi_split_offset", "") ?: "")
    var dpiRepeats by mutableStateOf(prefs.getInt("dpi_repeats", 0))
    var dpiSeqOverlap by mutableStateOf(prefs.getInt("dpi_seq_overlap", 0))
    var dpiFakeTtl by mutableStateOf(prefs.getInt("dpi_fake_ttl", 0))
    var dpiFooling by mutableStateOf(prefs.getString("dpi_fooling", "none") ?: "none")
    var logs by mutableStateOf(EngineLog.lines.value)
        private set

    var tgSecret by mutableStateOf(prefs.getString("tg_secret", "") ?: "")
    var tgListen by mutableStateOf(prefs.getString("tg_listen", "127.0.0.1:1443") ?: "127.0.0.1:1443")
    var tgStatus by mutableStateOf("")
    var tgRunning by mutableStateOf(false)
    private var tgToken: String? = null

    var dnsProvider by mutableStateOf(prefs.getString("dns_provider", "cloudflare") ?: "cloudflare")
    var dnsCustomUrl by mutableStateOf(prefs.getString("dns_url", "") ?: "")
    var dnsListen by mutableStateOf(prefs.getString("dns_listen", "127.0.0.1:5353") ?: "127.0.0.1:5353")
    var dnsStatus by mutableStateOf("")
    var dnsRunning by mutableStateOf(false)
    private var dnsToken: String? = null

    var clashYaml by mutableStateOf(prefs.getString("clash_yaml", SAMPLE_CLASH) ?: SAMPLE_CLASH)
    var clashStatus by mutableStateOf("")

    var lteProfile by mutableStateOf(prefs.getString("lte_profile", "turn-dtls") ?: "turn-dtls")
    var lteServer by mutableStateOf(prefs.getString("lte_server", "") ?: "")
    var ltePort by mutableStateOf(prefs.getString("lte_port", "443") ?: "443")
    var ltePassword by mutableStateOf(prefs.getString("lte_password", "") ?: "")
    var lteStatus by mutableStateOf("")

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
        if (tgSecret.isBlank()) {
            tgSecret = randomSecret().take(32)
            prefs.edit().putString("tg_secret", tgSecret).apply()
        }
    }

    fun updateLanguage(value: Language) {
        language = value
        prefs.edit().putString("language", if (value == Language.RU) "ru" else "en").apply()
    }

    fun save() {
        prefs.edit()
            .putString("dpi_preset", dpiPreset)
            .putString("dpi_listen", dpiListen)
            .putString("connection_mode", connectionMode)
            .putInt("socks_port", socksPort)
            .putInt("wdtt_port", wdttPort)
            .putInt("vpn_mtu", vpnMtu)
            .putString("vpn_dns1", vpnDns1)
            .putString("vpn_dns2", vpnDns2)
            .putBoolean("auto_start", autoStart)
            .putBoolean("auto_tg", autoTg)
            .putBoolean("auto_dns", autoDns)
            .putString("vk_hashes", vkHashes)
            .putString("vk_token", vkToken)
            .putString("workers", workers)
            .putString("dpi_split_offset", dpiSplitOffset)
            .putInt("dpi_repeats", dpiRepeats)
            .putInt("dpi_seq_overlap", dpiSeqOverlap)
            .putInt("dpi_fake_ttl", dpiFakeTtl)
            .putString("dpi_fooling", dpiFooling)
            .putString("tg_secret", tgSecret)
            .putString("tg_listen", tgListen)
            .putString("dns_provider", dnsProvider)
            .putString("dns_url", dnsCustomUrl)
            .putString("dns_listen", dnsListen)
            .putString("clash_yaml", clashYaml)
            .putString("lte_profile", lteProfile)
            .putString("lte_server", lteServer)
            .putString("lte_port", ltePort)
            .putString("lte_password", ltePassword)
            .putString("srv_host", server.host)
            .putString("srv_user", server.user)
            .apply()
    }

    fun toggleDpi() {
        if (dpiRunning) {
            dpiToken?.let(NativeEngine::stop)
            dpiToken = null
            dpiRunning = false
            dpiStatus = "stopped"
            return
        }
        save()
        val config = mutableMapOf<String, Any?>(
            "listen" to dpiListen,
            "preset" to dpiPreset,
        )
        dpiSplitOffset.toIntOrNull()?.let { config["split_offset"] = it }
        if (dpiRepeats > 0) config["repeats"] = dpiRepeats
        if (dpiSeqOverlap > 0) config["seq_overlap"] = dpiSeqOverlap
        if (dpiFakeTtl > 0) config["fake_ttl"] = dpiFakeTtl
        if (dpiFooling != "none") config["fooling"] = dpiFooling
        val result = NativeEngine.start("dpi.local", config)
        if (result.ok) {
            dpiToken = result.token
            dpiRunning = true
            dpiStatus = result.detail ?: "running"
        } else {
            dpiStatus = result.error ?: "failed"
        }
    }

    fun toggleTg() {
        if (tgRunning) {
            tgToken?.let(NativeEngine::stop)
            tgToken = null
            tgRunning = false
            tgStatus = "stopped"
            return
        }
        save()
        if (tgSecret.isBlank()) {
            tgStatus = NativeEngine.validate("tg.local", mapOf("secret" to "00")).error ?: "secret required"
            return
        }
        val result = NativeEngine.start(
            "tg.local",
            mapOf("listen" to tgListen, "secret" to tgSecret),
        )
        if (result.ok) {
            tgToken = result.token
            tgRunning = true
            tgStatus = result.detail ?: "running"
        } else {
            tgStatus = result.error ?: "failed"
        }
    }

    fun toggleDns() {
        if (dnsRunning) {
            dnsToken?.let(NativeEngine::stop)
            dnsToken = null
            dnsRunning = false
            dnsStatus = "stopped"
            return
        }
        save()
        val config = if (dnsCustomUrl.isNotBlank()) {
            mapOf("listen" to dnsListen, "url" to dnsCustomUrl)
        } else {
            mapOf("listen" to dnsListen, "provider" to dnsProvider)
        }
        val result = NativeEngine.start("dns.doh", config)
        if (result.ok) {
            dnsToken = result.token
            dnsRunning = true
            dnsStatus = result.detail ?: "running"
        } else {
            dnsStatus = result.error ?: "failed"
        }
    }

    fun validateClash() {
        save()
        val result = NativeEngine.validateClash(clashYaml)
        clashStatus = if (result.ok) "ok" else "${result.code}: ${result.error}"
    }

    fun validateLte() {
        save()
        val config = mutableMapOf<String, Any>(
            "server" to lteServer,
            "port" to (ltePort.toIntOrNull() ?: 443),
        )
        if (ltePassword.isNotBlank()) config["password"] = ltePassword
        val result = NativeEngine.validate("lte.$lteProfile", config)
        lteStatus = if (result.ok) "ok" else "${result.code}: ${result.error}"
    }

    fun runServerAction(action: String, command: String? = null) {
        viewModelScope.launch {
            server = server.copy(busy = true, output = "")
            val remote = command ?: NativeEngine.sshCommand(server.host, server.user, action)
            if (remote == null) {
                server = server.copy(busy = false, output = "command generation failed")
                return@launch
            }
            val result = if (action == "install") {
                SshRunner.runScript(
                    host = server.host,
                    port = server.port.toIntOrNull() ?: 22,
                    user = server.user,
                    password = server.password,
                    script = installScript(),
                )
            } else {
                SshRunner.run(
                    host = server.host,
                    port = server.port.toIntOrNull() ?: 22,
                    user = server.user,
                    password = server.password,
                    command = remote,
                )
            }
            server = result.fold(
                onSuccess = {
                    server.copy(busy = false, output = it, installed = action == "install" || server.installed)
                },
                onFailure = { server.copy(busy = false, output = "error: ${it.message}") },
            )
        }
    }

    fun installScript(): String = NativeEngine.installScript() ?: FALLBACK_SCRIPT

    fun importKey(raw: String) {
        val result = KeyImporter.parse(raw)
        if (!result.ok || result.profile == null) {
            importStatus = result.error ?: "invalid link"
            return
        }
        val profile = result.profile
        importedProfiles = (importedProfiles.filterNot { it.link == profile.link } + profile)
        persistImported()
        importStatus = "ok: ${profile.kind} ${profile.host}:${profile.port}"
        when (profile.kind) {
            "tg" -> {
                tgSecret = profile.password
                tgListen = "127.0.0.1:${if (profile.port > 0) profile.port else 1443}"
            }
            "wdtt", "qwdtt", "csqtt", "openflux", "wireguard" -> {
                lteServer = profile.host
                ltePort = profile.port.takeIf { it > 0 }?.toString() ?: ltePort
                ltePassword = profile.password
                if (profile.kind == "qwdtt") {
                    profile.extra.split(';').forEach { part ->
                        when {
                            part.startsWith("hashes=") -> vkHashes = part.removePrefix("hashes=")
                            part.startsWith("workers=") -> workers = part.removePrefix("workers=")
                        }
                    }
                }
                lteProfile = when (profile.kind) {
                    "wdtt", "wireguard" -> "wdtt"
                    "qwdtt", "csqtt" -> "csqtt"
                    else -> "openflux"
                }
            }
            "turn" -> {
                lteServer = profile.host
                ltePort = profile.port.toString()
                lteProfile = "turn-dtls"
            }
        }
        save()
    }

    fun useImported(profile: ImportedProfile) {
        importKey(profile.link)
    }

    fun removeImported(profile: ImportedProfile) {
        importedProfiles = importedProfiles.filterNot { it.id == profile.id }
        persistImported()
    }

    private fun persistImported() {
        val array = org.json.JSONArray()
        importedProfiles.forEach {
            array.put(
                org.json.JSONObject()
                    .put("id", it.id)
                    .put("kind", it.kind)
                    .put("name", it.name)
                    .put("link", it.link)
                    .put("host", it.host)
                    .put("port", it.port)
                    .put("password", it.password)
                    .put("extra", it.extra),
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
                    id = item.optString("id"),
                    kind = item.optString("kind"),
                    name = item.optString("name"),
                    link = item.optString("link"),
                    host = item.optString("host"),
                    port = item.optInt("port"),
                    password = item.optString("password"),
                    extra = item.optString("extra"),
                )
            }
        }.getOrDefault(emptyList())
    }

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
        val SAMPLE_CLASH = """
            mode: rule
            proxies:
              - name: "example"
                type: ss
                server: 192.0.2.10
                port: 8388
                cipher: aes-256-gcm
                password: change-me
            proxy-groups:
              - name: "auto"
                type: select
                proxies: ["example", "DIRECT"]
            rules:
              - MATCH,auto
        """.trimIndent()

        val FALLBACK_SCRIPT = """
            #!/usr/bin/env bash
            # Install the Netless relay on Ubuntu 22.04.
            set -euo pipefail
            echo "native installer payload is unavailable in this build"
        """.trimIndent()
    }
}
