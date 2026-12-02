package io.netless.app.engine

import android.net.Uri
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.net.URI
import java.net.URLDecoder
import java.util.Base64
import java.util.UUID
import java.util.zip.Inflater

data class ImportedProfile(
    val id: String,
    val kind: String,
    val name: String,
    val link: String,
    val host: String = "",
    val port: Int = 0,
    val password: String = "",
    val extra: String = "",
)

data class ImportResult(val ok: Boolean, val profile: ImportedProfile?, val error: String? = null)

/**
 * Parser for share links used by the reference projects. It accepts the
 * plain-text forms and never decrypts an encrypted blob without a key.
 */
object KeyImporter {
    fun parse(raw: String): ImportResult {
        val text = raw.trim()
        if (text.isEmpty()) return ImportResult(false, null, "empty link")
        return try {
            when {
                text.startsWith("wdtt://", true) -> parseWdtt(text)
                text.startsWith("qwdtt://", true) || text.startsWith("qwdtt:config", true) -> parseQwdtt(text)
                text.startsWith("csqtt://", true) -> parseCsqtt(text)
                text.startsWith("openflux://", true) -> parseOpenflux(text)
                text.startsWith("tg://proxy", true) -> parseTgProxy(text)
                text.startsWith("[Interface]", true) -> parseWireGuard(text)
                text.startsWith("turn://") || text.startsWith("turns://") -> parseTurn(text)
                else -> ImportResult(false, null, "unknown link scheme")
            }
        } catch (error: Throwable) {
            ImportResult(false, null, error.message ?: "parse error")
        }
    }

    private fun parseWdtt(text: String): ImportResult {
        val body = text.removePrefix("wdtt://")
        val name = body.substringAfter('#', "").ifBlank { "WDTT" }
        val core = body.substringBefore('#')
        val parts = core.split(':')
        if (parts.size < 5) return ImportResult(false, null, "wdtt: expected host:port:port:...:password")
        val host = parts[0]
        val port = parts[2].toIntOrNull() ?: return ImportResult(false, null, "wdtt: bad port")
        val password = parts.getOrElse(4) { "" }
        return ok("wdtt", name, text, host, port, password, "dtls=${parts.getOrElse(1) { "" }}")
    }

    private fun parseQwdtt(text: String): ImportResult {
        val normalized = text.replaceFirst("qwdtt:config", "qwdtt://config")
        val uri = Uri.parse(normalized)
        val hostPort = uri.getQueryParameter("peer") ?: return ImportResult(false, null, "qwdtt: missing peer")
        val host = hostPort.substringBeforeLast(':')
        val port = hostPort.substringAfterLast(':').toIntOrNull() ?: 0
        val name = uri.getQueryParameter("name") ?: "qWDTT"
        val password = uri.getQueryParameter("pass") ?: uri.getQueryParameter("password") ?: ""
        val extra = "hashes=${uri.getQueryParameter("hashes").orEmpty()};workers=${uri.getQueryParameter("workers").orEmpty()}"
        return ok("qwdtt", name, text, host, port, password, extra)
    }

    private fun parseCsqtt(text: String): ImportResult {
        val body = text.removePrefix("csqtt://")
        if (body.startsWith("connect?", true)) {
            val query = body.substringAfter('?')
            val params = query.split('&').mapNotNull {
                val pair = it.split('=', limit = 2)
                if (pair.size == 2) pair[0] to URLDecoder.decode(pair[1], "UTF-8") else null
            }.toMap()
            val host = params["host"] ?: return ImportResult(false, null, "csqtt: missing host")
            val port = params["peer"]?.toIntOrNull() ?: params["port"]?.toIntOrNull() ?: 0
            val password = params["password"] ?: ""
            val name = params["name"] ?: "CSQTT"
            return ok("csqtt", name, text, host, port, password, "v=${params["v"].orEmpty()}")
        }
        // Legacy form: csqtt://password@host:port, optionally #name.
        val name = text.substringAfter('#', "").ifBlank { "CSQTT" }
        val core = text.substringBefore('#').removePrefix("csqtt://")
        val at = core.lastIndexOf('@')
        if (at < 0) return ImportResult(false, null, "csqtt: cannot parse link")
        val password = core.substring(0, at)
        val hostPort = core.substring(at + 1)
        val host = hostPort.substringBeforeLast(':')
        val port = hostPort.substringAfterLast(':').toIntOrNull() ?: 0
        return ok("csqtt", name, text, host, port, password, "")
    }

    private fun parseOpenflux(text: String): ImportResult {
        val body = text.removePrefix("openflux://")
        if (!body.startsWith("v1/")) return ImportResult(false, null, "openflux: only v1 links are supported")
        val encoded = body.removePrefix("v1/").substringBefore('#')
        val normalized = encoded.replace('-', '+').replace('_', '/')
        val padded = normalized + "=".repeat((4 - normalized.length % 4) % 4)
        return try {
            val compressed = Base64.getDecoder().decode(padded)
            val json = inflate(compressed).toString(Charsets.UTF_8)
            val root = JSONObject(json)
            val config = root.optJSONObject("config") ?: root
            val host = firstString(config, "host", "server", "address", "exit", "node")
            val port = firstInt(config, "port", "listen_port")
            val password = firstString(config, "key", "password", "secret", "token")
            val name = firstString(config, "name", "title").ifBlank { "OpenFlux" }
            ok("openflux", name, text, host, port, password, config.toString())
        } catch (error: Throwable) {
            ImportResult(false, null, "openflux: ${error.message}")
        }
    }

    private fun parseTgProxy(text: String): ImportResult {
        val uri = Uri.parse(text)
        val server = uri.getQueryParameter("server") ?: return ImportResult(false, null, "tg: missing server")
        val port = uri.getQueryParameter("port")?.toIntOrNull() ?: 0
        val secret = uri.getQueryParameter("secret") ?: return ImportResult(false, null, "tg: missing secret")
        return ok("tg", "Telegram proxy", text, server, port, secret, "")
    }

    private fun parseWireGuard(text: String): ImportResult {
        var host = ""
        var port = 0
        var password = ""
        var name = "WireGuard"
        text.lineSequence().forEach { line ->
            val trimmed = line.trim()
            when {
                trimmed.startsWith("Endpoint", true) -> {
                    val value = trimmed.substringAfter('=').trim()
                    host = value.substringBeforeLast(':')
                    port = value.substringAfterLast(':').toIntOrNull() ?: 0
                }
                trimmed.startsWith("PrivateKey", true) -> password = trimmed.substringAfter('=').trim()
                trimmed.startsWith("#", false) -> name = trimmed.removePrefix("#").trim()
            }
        }
        if (host.isBlank()) return ImportResult(false, null, "wireguard: missing Endpoint")
        return ok("wireguard", name, text, host, port, password, "config")
    }

    private fun parseTurn(text: String): ImportResult {
        val uri = URI(text)
        val host = uri.host ?: return ImportResult(false, null, "turn: missing host")
        val port = if (uri.port > 0) uri.port else 3478
        return ok("turn", "TURN", text, host, port, uri.userInfo.orEmpty(), "")
    }

    private fun ok(kind: String, name: String, link: String, host: String, port: Int, password: String, extra: String) =
        ImportResult(
            true,
            ImportedProfile(
                id = UUID.randomUUID().toString(),
                kind = kind,
                name = name.ifBlank { kind.uppercase() },
                link = link,
                host = host,
                port = port,
                password = password,
                extra = extra,
            ),
        )

    private fun inflate(data: ByteArray): ByteArray {
        val inflater = Inflater()
        inflater.setInput(data)
        val out = ByteArrayOutputStream()
        val buffer = ByteArray(8192)
        while (!inflater.finished()) {
            val count = inflater.inflate(buffer)
            if (count == 0) {
                if (inflater.needsInput() || inflater.needsDictionary()) break
            } else {
                out.write(buffer, 0, count)
            }
        }
        inflater.end()
        return out.toByteArray()
    }

    private fun firstString(obj: JSONObject, vararg keys: String): String {
        for (key in keys) {
            val value = obj.optString(key, "")
            if (value.isNotBlank()) return value
        }
        return ""
    }

    private fun firstInt(obj: JSONObject, vararg keys: String): Int {
        for (key in keys) {
            val value = obj.optInt(key, 0)
            if (value > 0) return value
        }
        return 0
    }
}
