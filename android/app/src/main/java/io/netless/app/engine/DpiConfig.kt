package io.netless.app.engine

import android.content.Context

object DpiConfig {
    fun fromPrefs(context: Context): Map<String, Any?> {
        val prefs = context.getSharedPreferences("netless", Context.MODE_PRIVATE)
        val map = mutableMapOf<String, Any?>(
            "listen" to "127.0.0.1:${prefs.getInt("socks_port", 1081)}",
            "preset" to (prefs.getString("dpi_preset", "general") ?: "general"),
        )
        (prefs.getString("dpi_split_offset", "") ?: "").toIntOrNull()?.let { map["split_offset"] = it }
        prefs.getInt("dpi_repeats", 0).takeIf { it > 0 }?.let { map["repeats"] = it }
        prefs.getInt("dpi_seq_overlap", 0).takeIf { it > 0 }?.let { map["seq_overlap"] = it }
        prefs.getInt("dpi_fake_ttl", 0).takeIf { it > 0 }?.let { map["fake_ttl"] = it }
        val fooling = prefs.getString("dpi_fooling", "none") ?: "none"
        if (fooling != "none") map["fooling"] = fooling
        return map
    }
}
