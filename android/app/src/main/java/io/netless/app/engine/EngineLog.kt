package io.netless.app.engine

import kotlinx.coroutines.flow.MutableStateFlow
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

object EngineLog {
    val lines = MutableStateFlow<List<String>>(emptyList())

    fun add(message: String) {
        val stamp = SimpleDateFormat("HH:mm:ss", Locale.US).format(Date())
        lines.value = (lines.value + "[$stamp] $message").takeLast(400)
    }

    fun clear() {
        lines.value = emptyList()
    }
}
