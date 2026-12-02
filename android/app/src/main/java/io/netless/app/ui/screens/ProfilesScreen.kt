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
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import io.netless.app.engine.AppViewModel
import io.netless.app.engine.NativeEngine
import io.netless.app.ui.LocalStrings
import io.netless.app.ui.components.PageHeader
import io.netless.app.ui.components.ResearchFooter
import io.netless.app.ui.components.SectionCard
import io.netless.app.ui.theme.Ink
import io.netless.app.ui.theme.InkSoft
import io.netless.app.ui.theme.Line
import io.netless.app.ui.theme.Paper
import io.netless.app.ui.theme.PaperMuted

private data class ProfileEntry(
    val id: String,
    val titleRu: String,
    val titleEn: String,
    val subtitleRu: String,
    val subtitleEn: String,
)

@Composable
fun ProfilesScreen(vm: AppViewModel, onOpen: (String) -> Unit) {
    val s = LocalStrings.current
    val presets = remember { NativeEngine.dpiPresets() }
    val lte = remember { NativeEngine.lteProfiles() }
    val activePreset = presets.firstOrNull { it.id == vm.dpiPreset }

    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        PageHeader(
            s.t("Профили", "Profiles"),
            s.t("Один экран со всеми транспортами и их настройками.", "One place for every transport and its settings."),
        )

        SectionCard(s.t("Подключение", "Connection")) {
            ProfileRow(
                title = s.t("DPI / VPN", "DPI / VPN"),
                subtitle = activePreset?.name ?: vm.dpiPreset,
                badge = s.t("активен", "active"),
            ) { onOpen("dpi") }
            ProfileRow(
                title = "Telegram MTProto",
                subtitle = if (vm.tgRunning) vm.tgStatus else s.t("не запущен", "stopped"),
            ) { onOpen("tg") }
            ProfileRow(
                title = "DNS over HTTPS",
                subtitle = if (vm.dnsRunning) vm.dnsProvider else s.t("не запущен", "stopped"),
            ) { onOpen("dns") }
        }

        SectionCard(s.t("Маршрутизация", "Routing")) {
            ProfileRow(
                title = "Wi-Fi / Clash",
                subtitle = s.t("YAML-профиль, группы и правила", "YAML profile, groups and rules"),
            ) { onOpen("wifi") }
            ProfileRow(
                title = s.t("LTE / мобильные сети", "LTE / mobile networks"),
                subtitle = lte.firstOrNull { it.id == vm.lteProfile }?.name ?: vm.lteProfile,
            ) { onOpen("lte") }
        }

        SectionCard(s.t("Инфраструктура", "Infrastructure")) {
            ProfileRow(
                title = s.t("Серверы и пользователи", "Servers and users"),
                subtitle = if (vm.server.installed) vm.server.host else s.t("relay не установлен", "no relay installed"),
            ) { onOpen("push") }
            ProfileRow(
                title = s.t("Обновление приложения", "App update"),
                subtitle = s.t("preview и стабильные релизы", "preview and stable releases"),
            ) { onOpen("update") }
        }
        ResearchFooter()
    }
}

@Composable
private fun ProfileRow(title: String, subtitle: String, badge: String? = null, onClick: () -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(16.dp))
            .background(Ink)
            .clickable(onClick = onClick)
            .padding(14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(title, color = Paper, style = MaterialTheme.typography.titleMedium)
            Text(subtitle, color = PaperMuted, style = MaterialTheme.typography.bodyMedium)
        }
        if (badge != null) {
            Text(
                badge.uppercase(),
                color = PaperMuted,
                style = MaterialTheme.typography.labelLarge,
                modifier = Modifier
                    .clip(RoundedCornerShape(8.dp))
                    .background(InkSoft)
                    .padding(horizontal = 8.dp, vertical = 4.dp),
            )
        }
        Text(">", color = PaperMuted, style = MaterialTheme.typography.titleMedium)
    }
}
