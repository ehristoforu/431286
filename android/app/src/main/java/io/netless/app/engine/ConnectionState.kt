package io.netless.app.engine

import kotlinx.coroutines.flow.MutableStateFlow

/** State shared by the connection screen and the foreground services. */
object ConnectionState {
    data class Value(
        val running: Boolean = false,
        val starting: Boolean = false,
        val mode: String = "vpn",
        val detail: String = "",
        val sinceMs: Long = 0L,
        val socksPort: Int = 1081,
    )

    val value = MutableStateFlow(Value())

    fun update(block: (Value) -> Value) {
        value.value = block(value.value)
    }
}
