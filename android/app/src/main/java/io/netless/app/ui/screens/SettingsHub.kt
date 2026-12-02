package io.netless.app.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import io.netless.app.engine.AppViewModel
import io.netless.app.ui.Language
import io.netless.app.ui.LocalStrings
import io.netless.app.ui.components.LabeledField
import io.netless.app.ui.components.Notice
import io.netless.app.ui.components.PageHeader
import io.netless.app.ui.components.ResearchFooter
import io.netless.app.ui.components.SectionCard
import io.netless.app.ui.theme.Ink
import io.netless.app.ui.theme.InkSoft
import io.netless.app.ui.theme.Line
import io.netless.app.ui.theme.Paper
import io.netless.app.ui.theme.PaperMuted

@Composable
fun SettingsHub(vm: AppViewModel, onOpen: (String) -> Unit) {
    val s = LocalStrings.current
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        PageHeader(
            s.t("Настройки", "Settings"),
            s.t("Все параметры приложения в одном месте.", "Every app parameter in one place."),
        )

        SectionCard(s.t("Интерфейс", "Interface")) {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxWidth()) {
                LangChip("Русский", vm.language == Language.RU, Modifier.weight(1f)) {
                    vm.updateLanguage(Language.RU)
                }
                LangChip("English", vm.language == Language.EN, Modifier.weight(1f)) {
                    vm.updateLanguage(Language.EN)
                }
            }
            ToggleLine(
                title = s.t("Автозапуск", "Auto start"),
                subtitle = s.t("Запускать профиль при открытии", "Start profile when the app opens"),
                checked = vm.autoStart,
                onChange = {
                    vm.autoStart = it
                    vm.save()
                },
            )
        }

        SectionCard(s.t("VPN", "VPN")) {
            LabeledField(
                label = s.t("Порт локального SOCKS5", "Local SOCKS5 port"),
                value = vm.socksPort.toString(),
                keyboardType = KeyboardType.Number,
                onValueChange = {
                    vm.socksPort = it.toIntOrNull()?.coerceIn(1, 65535) ?: vm.socksPort
                    vm.save()
                },
            )
            LabeledField(
                label = "MTU",
                value = vm.vpnMtu.toString(),
                keyboardType = KeyboardType.Number,
                onValueChange = {
                    vm.vpnMtu = it.toIntOrNull()?.coerceIn(1280, 8500) ?: vm.vpnMtu
                    vm.save()
                },
            )
            LabeledField(
                label = "DNS 1",
                value = vm.vpnDns1,
                onValueChange = {
                    vm.vpnDns1 = it
                    vm.save()
                },
            )
            LabeledField(
                label = "DNS 2",
                value = vm.vpnDns2,
                onValueChange = {
                    vm.vpnDns2 = it
                    vm.save()
                },
            )
            Notice(
                s.t(
                    "VPN использует системный TUN и hev-socks5-tunnel. DNS-запросы идут через локальный SOCKS5.",
                    "VPN uses the system TUN and hev-socks5-tunnel. DNS queries go through the local SOCKS5.",
                ),
            )
        }

        SectionCard(s.t("Транспорты", "Transports")) {
            SettingsRow("DPI", s.t("Профили и локальный шейпер", "Profiles and local shaper")) { onOpen("dpi") }
            SettingsRow("Telegram", s.t("MTProto-мост и секрет", "MTProto bridge and secret")) { onOpen("tg") }
            SettingsRow("DNS", s.t("DoH-провайдеры и форвардер", "DoH providers and forwarder")) { onOpen("dns") }
            SettingsRow("Wi-Fi", s.t("Clash YAML", "Clash YAML")) { onOpen("wifi") }
            SettingsRow("LTE", s.t("Мобильные профили", "Mobile profiles")) { onOpen("lte") }
        }

        SectionCard(s.t("Сервис", "Service")) {
            SettingsRow(s.t("Серверы", "Servers"), s.t("PUSH, SSH, пользователи", "PUSH, SSH, users")) { onOpen("push") }
            SettingsRow(s.t("Обновления", "Updates"), s.t("Проверка релизов", "Release check")) { onOpen("update") }
            SettingsRow(s.t("Журнал", "Logs"), s.t("События соединения", "Connection events")) { onOpen("logs") }
        }
        ResearchFooter()
    }
}

@Composable
private fun LangChip(text: String, selected: Boolean, modifier: Modifier, onClick: () -> Unit) {
    Text(
        text = text,
        color = if (selected) io.netless.app.ui.theme.Ink else PaperMuted,
        style = MaterialTheme.typography.titleMedium,
        textAlign = androidx.compose.ui.text.style.TextAlign.Center,
        modifier = modifier
            .clip(RoundedCornerShape(14.dp))
            .background(if (selected) Paper else Ink)
            .clickable(onClick = onClick)
            .padding(vertical = 12.dp),
    )
}

@Composable
private fun ToggleLine(title: String, subtitle: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    Row(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(14.dp)).background(Ink).padding(12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Column(Modifier.weight(1f)) {
            Text(title, color = Paper, style = MaterialTheme.typography.titleMedium)
            Text(subtitle, color = PaperMuted, style = MaterialTheme.typography.bodyMedium)
        }
        Switch(checked = checked, onCheckedChange = onChange)
    }
}

@Composable
private fun SettingsRow(title: String, subtitle: String, onClick: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(14.dp)).background(Ink).clickable(onClick = onClick).padding(14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Column(Modifier.weight(1f)) {
            Text(title, color = Paper, style = MaterialTheme.typography.titleMedium)
            Text(subtitle, color = PaperMuted, style = MaterialTheme.typography.bodyMedium)
        }
        Text(">", color = PaperMuted, style = MaterialTheme.typography.titleMedium)
    }
}
