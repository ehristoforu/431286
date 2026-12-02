package io.netless.app.ui.screens

import android.content.Intent
import android.net.Uri
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import io.netless.app.engine.AppViewModel
import io.netless.app.engine.UpdateChecker
import io.netless.app.ui.LocalStrings
import io.netless.app.ui.components.LabeledField
import io.netless.app.ui.components.MonoBlock
import io.netless.app.ui.components.Notice
import io.netless.app.ui.components.PageHeader
import io.netless.app.ui.components.PrimaryAction
import io.netless.app.ui.components.ResearchFooter
import io.netless.app.ui.components.SectionCard
import kotlinx.coroutines.launch

@Composable
fun UpdateScreen(vm: AppViewModel) {
    val s = LocalStrings.current
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var status by remember { mutableStateOf("") }
    var release by remember { mutableStateOf<io.netless.app.engine.ReleaseInfo?>(null) }

    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        PageHeader(
            s.t("Обновление", "Update"),
            s.t(
                "Проверка релизов приложения. Установка подтверждается системой.",
                "Check app releases. Installation is confirmed by the system installer.",
            ),
        )
        SectionCard(s.t("Версия", "Version")) {
            MonoBlock("io.netless.app 0.1.0", maxLines = 2)
            PrimaryAction(s.t("Проверить обновления", "Check for updates")) {
                scope.launch {
                    status = "checking"
                    UpdateChecker.latest()
                        .onSuccess {
                            release = it
                            status = if (it.tag.isBlank()) "no release data" else "latest: ${it.tag}"
                        }
                        .onFailure { status = "error: ${it.message}" }
                }
            }
            if (status.isNotBlank()) Notice(status, danger = status.startsWith("error"))
        }
        release?.let { info ->
            SectionCard(s.t("Релиз", "Release")) {
                LabeledField(label = "tag", value = info.tag, onValueChange = {})
                MonoBlock(info.notes.ifBlank { "no notes" }, maxLines = 12)
                PrimaryAction(s.t("Открыть страницу релиза", "Open release page")) {
                    runCatching {
                        context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(info.url)))
                    }
                }
            }
        }
        Notice(
            s.t(
                "Автообновление без подтверждения отключено. Приложение не устанавливает APK само.",
                "Silent auto-update is disabled. The app does not install an APK by itself.",
            ),
        )
        ResearchFooter()
    }
}
