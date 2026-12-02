package io.netless.app.engine

import android.content.Context

/** Optional transports that start and stop together with the main connection. */
object Extras {
    fun start(context: Context): List<String> {
        val prefs = context.getSharedPreferences("netless", Context.MODE_PRIVATE)
        val tokens = mutableListOf<String>()
        if (prefs.getBoolean("auto_tg", true)) {
            val secret = prefs.getString("tg_secret", "") ?: ""
            val listen = prefs.getString("tg_listen", "127.0.0.1:1443") ?: "127.0.0.1:1443"
            if (secret.isNotBlank()) {
                val result = NativeEngine.start("tg.local", mapOf("listen" to listen, "secret" to secret))
                if (result.ok && result.token != null) {
                    tokens += result.token
                    EngineLog.add("Telegram bridge started on $listen")
                } else {
                    EngineLog.add("Telegram bridge failed: ${result.error ?: "unknown"}")
                }
            }
        }
        if (prefs.getBoolean("auto_dns", true)) {
            val provider = prefs.getString("dns_provider", "cloudflare") ?: "cloudflare"
            val custom = prefs.getString("dns_url", "") ?: ""
            val listen = prefs.getString("dns_listen", "127.0.0.1:5353") ?: "127.0.0.1:5353"
            val config = if (custom.isNotBlank()) {
                mapOf("listen" to listen, "url" to custom)
            } else {
                mapOf("listen" to listen, "provider" to provider)
            }
            val result = NativeEngine.start("dns.doh", config)
            if (result.ok && result.token != null) {
                tokens += result.token
                EngineLog.add("DoH forwarder started on $listen")
            } else {
                EngineLog.add("DoH forwarder failed: ${result.error ?: "unknown"}")
            }
        }
        return tokens
    }

    fun stop(tokens: List<String>) {
        tokens.forEach(NativeEngine::stop)
    }
}
