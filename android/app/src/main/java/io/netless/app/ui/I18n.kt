package io.netless.app.ui

import androidx.compose.runtime.compositionLocalOf

enum class Language { RU, EN }

class Strings(private val language: Language) {
    fun t(ru: String, en: String): String = if (language == Language.RU) ru else en
    val isRu: Boolean get() = language == Language.RU
}

val LocalStrings = compositionLocalOf { Strings(Language.RU) }
