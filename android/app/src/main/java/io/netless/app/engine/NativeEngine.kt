package io.netless.app.engine

import org.json.JSONArray
import org.json.JSONObject

data class TransportInfo(
    val id: String,
    val name: String,
    val family: String,
    val summary: String,
    val experimental: Boolean,
    val usageNote: String,
)

data class DpiPreset(
    val id: String,
    val name: String,
    val description: String,
    val repeats: Int,
    val split: String,
)

data class DnsProvider(
    val id: String,
    val name: String,
    val url: String,
    val operator: String,
)

data class LteProfile(
    val id: String,
    val name: String,
    val summary: String,
    val needsServer: Boolean,
    val experimental: Boolean,
    val usageNote: String,
)

data class ValidationResult(val ok: Boolean, val code: String?, val error: String?)

/**
 * Thin, defensive wrapper around the Rust library. If the JNI library is not
 * packaged (for example in a preview build), callers get the built-in catalogue
 * instead of a crash.
 */
object NativeEngine {
    private var loaded = false

    init {
        loaded = try {
            System.loadLibrary("netless_jni")
            true
        } catch (_: Throwable) {
            false
        }
    }

    val isNativeAvailable: Boolean get() = loaded

    private external fun nativeVersion(): String
    private external fun nativeTransports(): String
    private external fun nativeValidate(transportId: String, configJson: String): String
    private external fun nativeDpiPresets(): String
    private external fun nativeDnsProviders(): String
    private external fun nativeLteProfiles(): String
    private external fun nativeClashValidate(yaml: String): String
    private external fun nativeInstallScript(): String
    private external fun nativeSshCommand(host: String, user: String, action: String): String
    private external fun nativeStart(transportId: String, configJson: String): String
    private external fun nativeStatus(token: String): String
    private external fun nativeStop(token: String): String

    fun versionJson(): JSONObject? = runCatching { JSONObject(nativeVersion()) }.getOrNull()

    fun transports(): List<TransportInfo> {
        val json = runCatching { JSONObject(nativeTransports()) }.getOrNull() ?: return BuiltinData.transports
        return runCatching {
            json.getJSONArray("transports").mapObjects { item ->
                TransportInfo(
                    id = item.getString("id"),
                    name = item.getString("name"),
                    family = item.getString("family"),
                    summary = item.getString("summary"),
                    experimental = item.optBoolean("experimental", false),
                    usageNote = item.optString("usage_note", ""),
                )
            }
        }.getOrDefault(BuiltinData.transports)
    }

    fun dpiPresets(): List<DpiPreset> {
        val json = runCatching { JSONObject(nativeDpiPresets()) }.getOrNull() ?: return BuiltinData.dpiPresets
        return runCatching {
            json.getJSONArray("presets").mapObjects { item ->
                DpiPreset(
                    id = item.getString("id"),
                    name = item.getString("name"),
                    description = item.getString("description"),
                    repeats = item.optInt("repeats", 6),
                    split = item.optString("split", "fixed"),
                )
            }
        }.getOrDefault(BuiltinData.dpiPresets)
    }

    fun dnsProviders(): List<DnsProvider> {
        val json = runCatching { JSONObject(nativeDnsProviders()) }.getOrNull() ?: return BuiltinData.dnsProviders
        return runCatching {
            json.getJSONArray("providers").mapObjects { item ->
                DnsProvider(
                    id = item.getString("id"),
                    name = item.getString("name"),
                    url = item.getString("url"),
                    operator = item.optString("operator", ""),
                )
            }
        }.getOrDefault(BuiltinData.dnsProviders)
    }

    fun lteProfiles(): List<LteProfile> {
        val json = runCatching { JSONObject(nativeLteProfiles()) }.getOrNull() ?: return BuiltinData.lteProfiles
        return runCatching {
            json.getJSONArray("profiles").mapObjects { item ->
                LteProfile(
                    id = item.getString("id"),
                    name = item.getString("name"),
                    summary = item.getString("summary"),
                    needsServer = item.optBoolean("needs_server", true),
                    experimental = item.optBoolean("experimental", false),
                    usageNote = item.optString("usage_note", ""),
                )
            }
        }.getOrDefault(BuiltinData.lteProfiles)
    }

    fun validate(transportId: String, config: Map<String, Any?>): ValidationResult {
        if (!loaded) return ValidationResult(false, "E_NATIVE", "native library is not loaded")
        val payload = JSONObject(config as Map<*, *>).toString()
        val json = runCatching { JSONObject(nativeValidate(transportId, payload)) }.getOrNull()
            ?: return ValidationResult(false, "E_NATIVE", "invalid native response")
        return ValidationResult(
            ok = json.optBoolean("ok", false),
            code = json.optString("code").ifEmpty { null },
            error = json.optString("error").ifEmpty { null },
        )
    }

    fun validateClash(yaml: String): ValidationResult {
        if (!loaded) return ValidationResult(false, "E_NATIVE", "native library is not loaded")
        val json = runCatching { JSONObject(nativeClashValidate(yaml)) }.getOrNull()
            ?: return ValidationResult(false, "E_NATIVE", "invalid native response")
        return ValidationResult(
            ok = json.optBoolean("ok", false),
            code = json.optString("code").ifEmpty { null },
            error = json.optString("error").ifEmpty { null },
        )
    }

    fun installScript(): String? {
        if (!loaded) return null
        val json = runCatching { JSONObject(nativeInstallScript()) }.getOrNull() ?: return null
        return json.optString("script").ifEmpty { null }
    }

    fun sshCommand(host: String, user: String, action: String): String? {
        if (!loaded) return null
        val json = runCatching { JSONObject(nativeSshCommand(host, user, action)) }.getOrNull() ?: return null
        return if (json.optBoolean("ok", false)) json.optString("command").ifEmpty { null } else null
    }

    data class StartResult(val ok: Boolean, val token: String?, val detail: String?, val error: String?)

    fun start(transportId: String, config: Map<String, Any?>): StartResult {
        if (!loaded) return StartResult(false, null, null, "native library is not loaded")
        val payload = JSONObject(config as Map<*, *>).toString()
        val json = runCatching { JSONObject(nativeStart(transportId, payload)) }.getOrNull()
            ?: return StartResult(false, null, null, "invalid native response")
        val status = json.optJSONObject("status")
        return StartResult(
            ok = json.optBoolean("ok", false),
            token = json.optString("token").ifEmpty { null },
            detail = status?.optString("detail"),
            error = json.optString("error").ifEmpty { null },
        )
    }

    fun stop(token: String) {
        if (loaded) runCatching { nativeStop(token) }
    }
}

private inline fun <T> JSONArray.mapObjects(block: (JSONObject) -> T): List<T> {
    val out = ArrayList<T>(length())
    for (index in 0 until length()) out.add(block(getJSONObject(index)))
    return out
}

/** Catalogue mirrored in Kotlin so the UI still works before the .so is built. */
object BuiltinData {
    val dpiPresets = listOf(
        DpiPreset("general", "General", "Split + repeated synthetic segments. Baseline profile.", 6, "fixed"),
        DpiPreset("alt1", "ALT 1 - Multisplit 681", "TCP multisplit with sequence overlap.", 6, "fixed"),
        DpiPreset("alt2", "ALT 2 - Fake + Multisplit 652", "Layered fake segment followed by a multisplit.", 6, "fixed"),
        DpiPreset("alt3", "ALT 3 - Host fake split", "Split before the Host header.", 6, "mid_sld"),
        DpiPreset("alt4", "ALT 4 - Syndata + multidisorder", "Reordered first segments.", 14, "sni_end_plus_one"),
        DpiPreset("alt5", "ALT 5 - Bad sequence", "Large sequence offset in synthetic segments.", 8, "fixed"),
        DpiPreset("alt6", "ALT 6 - Fake + fake split 664", "Fake segment and a split near the SNI end.", 6, "fixed"),
        DpiPreset("alt7", "ALT 7 - Multisplit 568 + timestamp", "Smaller overlap with timestamp fooling.", 6, "fixed"),
        DpiPreset("alt8", "ALT 8 - Discord media", "Split tuned for media endpoints.", 6, "fixed"),
        DpiPreset("alt9", "ALT 9 - Protocol agnostic", "No hello parsing; cut after the second packet.", 12, "fixed"),
        DpiPreset("alt10", "ALT 10 - Mid-SLD multisplit", "Split in the middle of the second-level domain.", 6, "mid_sld"),
    )

    val dnsProviders = listOf(
        DnsProvider("cloudflare", "Cloudflare 1.1.1.1", "https://cloudflare-dns.com/dns-query", "Cloudflare"),
        DnsProvider("google", "Google Public DNS", "https://dns.google/dns-query", "Google"),
        DnsProvider("quad9", "Quad9", "https://dns.quad9.net/dns-query", "Quad9"),
        DnsProvider("adguard", "AdGuard DNS", "https://dns.adguard-dns.com/dns-query", "AdGuard"),
        DnsProvider("mullvad", "Mullvad DNS", "https://dns.mullvad.net/dns-query", "Mullvad"),
        DnsProvider("dnssb", "DNS.SB", "https://doh.dns.sb/dns-query", "xTom"),
        DnsProvider("libredns", "LibreDNS", "https://doh.libredns.gr/dns-query", "LibreDNS"),
        DnsProvider("opendns", "Cisco OpenDNS", "https://doh.opendns.com/dns-query", "Cisco"),
    )

    val lteProfiles = listOf(
        LteProfile("turn-dtls", "TURN / DTLS", "UDP tunnel wrapped in DTLS over a relay you control.", true, false, "Requires your own relay."),
        LteProfile("csqtt", "CSQTT", "Control-plane negotiated tunnel with multiple workers.", true, false, "Requires your own relay."),
        LteProfile("wdtt", "WireGuard over TURN", "WireGuard profile carried through TURN, AmneziaWG supported.", true, false, "Requires your own relay."),
        LteProfile("openflux", "OpenFlux session", "Authenticated envelope with a carrier ladder.", true, false, "Requires your own relay."),
        LteProfile("vk-call", "Room rendezvous (VK)", "Conference-room identifier as a rendezvous.", true, false, "Requires your own relay."),
        LteProfile("telemost", "Room rendezvous (Telemost)", "Conference-room rendezvous variant.", true, false, "Requires your own relay."),
        LteProfile("wbstream", "Room rendezvous (WB Stream)", "Conference-room rendezvous variant.", true, false, "Requires your own relay."),
    )

    val transports = listOf(
        TransportInfo("dpi.local", "DPI stream shaper", "dpi", "Loopback SOCKS5 shaper.", false, "Research profile."),
        TransportInfo("tg.local", "MTProto local bridge", "telegram", "Loopback MTProto listener.", false, "Device-local."),
        TransportInfo("dns.doh", "DoH forwarder", "dns", "Loopback DoH resolver.", false, "Device-local."),
        TransportInfo("wifi.clash", "Clash profile", "wifi", "YAML validation.", true, "Validation only."),
    )
}
