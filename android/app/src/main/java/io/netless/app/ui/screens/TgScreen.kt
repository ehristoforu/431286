package io.netless.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.netless.app.engine.AppViewModel
import io.netless.app.ui.LocalStrings
import io.netless.app.ui.components.LabeledField
import io.netless.app.ui.components.MonoBlock
import io.netless.app.ui.components.Notice
import io.netless.app.ui.components.PageHeader
import io.netless.app.ui.components.PrimaryAction
import io.netless.app.ui.components.ResearchFooter
import io.netless.app.ui.components.SectionCard
import io.netless.app.ui.components.SecondaryAction
import io.netless.app.ui.components.StatusPill
import java.security.SecureRandom

@Composable
fun TgScreen(vm: AppViewModel) {
    val s = LocalStrings.current
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        PageHeader(
            s.t("Telegram", "Telegram"),
            s.t(
                "Локальный MTProto-мост: проверяет секрет и передаёт поток в дата-центр.",
                "Local MTProto bridge: validates the secret and relays to a data centre.",
            ),
        )
        SectionCard(s.t("Мост", "Bridge")) {
            LabeledField(
                label = s.t("Секрет", "Secret"),
                value = vm.tgSecret,
                placeholder = "32 hex characters",
                onValueChange = { vm.tgSecret = it.trim() },
            )
            SecondaryAction(s.t("Сгенерировать секрет", "Generate secret")) {
                val bytes = ByteArray(16).also(SecureRandom()::nextBytes)
                vm.tgSecret = bytes.joinToString("") { "%02x".format(it) }
            }
            LabeledField(
                label = s.t("Локальный порт", "Local listener"),
                value = vm.tgListen,
                onValueChange = { vm.tgListen = it },
            )
            StatusPill(vm.tgRunning, vm.tgStatus)
            PrimaryAction(
                text = if (vm.tgRunning) s.t("Остановить", "Stop") else s.t("Запустить", "Start"),
                destructive = vm.tgRunning,
                onClick = vm::toggleTg,
            )
        }
        SectionCard(s.t("Ссылка для клиента", "Client link")) {
            val host = vm.tgListen.substringBeforeLast(':').replace("0.0.0.0", "127.0.0.1")
            val port = vm.tgListen.substringAfterLast(':', "1443")
            MonoBlock("tg://proxy?server=$host&port=$port&secret=${vm.tgSecret.ifEmpty { "<secret>" }}", maxLines = 3)
            Notice(
                s.t(
                    "Ссылка открывается в совместимом клиенте Telegram. Приложение не подключается к Telegram само.",
                    "The link opens in a compatible Telegram client. The app does not connect to Telegram by itself.",
                ),
            )
        }
        ResearchFooter()
    }
}
