package io.netless.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import io.netless.app.engine.AppViewModel
import io.netless.app.engine.NativeEngine
import io.netless.app.ui.LocalStrings
import io.netless.app.ui.components.LabeledField
import io.netless.app.ui.components.Notice
import io.netless.app.ui.components.PageHeader
import io.netless.app.ui.components.Picker
import io.netless.app.ui.components.PrimaryAction
import io.netless.app.ui.components.ResearchFooter
import io.netless.app.ui.components.SectionCard

@Composable
fun LteScreen(vm: AppViewModel) {
    val s = LocalStrings.current
    val profiles = remember { NativeEngine.lteProfiles() }
    val profile = profiles.firstOrNull { it.id == vm.lteProfile }
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        PageHeader(
            s.t("LTE / мобильные сети", "LTE / mobile networks"),
            s.t(
                "Семейство транспортных профилей для мобильных операторов. Каждому нужен собственный relay.",
                "Transport profiles for mobile carriers. Each one needs your own relay.",
            ),
        )
        SectionCard(s.t("Профиль", "Profile")) {
            Picker(
                label = s.t("Транспорт", "Transport"),
                options = profiles.map { it.id to it.name },
                selectedId = vm.lteProfile,
                onSelect = { vm.lteProfile = it },
            )
            profile?.let { Notice(it.summary) }
            LabeledField(
                label = s.t("Сервер (из вкладки PUSH)", "Server (from PUSH)"),
                value = vm.lteServer,
                placeholder = "relay.example.org",
                onValueChange = { vm.lteServer = it },
            )
            LabeledField(
                label = s.t("Порт", "Port"),
                value = vm.ltePort,
                keyboardType = KeyboardType.Number,
                onValueChange = { vm.ltePort = it },
            )
            LabeledField(
                label = s.t("Пароль", "Password"),
                value = vm.ltePassword,
                visualLines = 1,
                onValueChange = { vm.ltePassword = it },
            )
            LabeledField(
                label = s.t("VK hash / room id", "VK hash / room id"),
                value = vm.vkHashes,
                placeholder = "hash1,hash2",
                onValueChange = {
                    vm.vkHashes = it
                    vm.save()
                },
            )
            LabeledField(
                label = s.t("VK access token", "VK access token"),
                value = vm.vkToken,
                visualLines = 1,
                onValueChange = {
                    vm.vkToken = it
                    vm.save()
                },
            )
            LabeledField(
                label = s.t("Воркеры", "Workers"),
                value = vm.workers,
                keyboardType = KeyboardType.Number,
                onValueChange = {
                    vm.workers = it.filter(Char::isDigit)
                    vm.save()
                },
            )
            if (vm.lteStatus.isNotBlank()) Notice(vm.lteStatus, danger = vm.lteStatus != "ok")
            PrimaryAction(s.t("Проверить профиль", "Validate profile"), onClick = vm::validateLte)
        }
        Notice(
            s.t(
                "Запуск профиля требует установленного relay и платформенного адаптера. Приложение не подключается к чужим релеям.",
                "Starting a profile needs an installed relay and the platform adapter. The app does not connect to third-party relays.",
            ),
        )
    }
}
