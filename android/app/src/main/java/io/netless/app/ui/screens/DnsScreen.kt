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
import androidx.compose.ui.unit.dp
import io.netless.app.engine.AppViewModel
import io.netless.app.engine.NativeEngine
import io.netless.app.ui.LocalStrings
import io.netless.app.ui.components.LabeledField
import io.netless.app.ui.components.MonoBlock
import io.netless.app.ui.components.Notice
import io.netless.app.ui.components.PageHeader
import io.netless.app.ui.components.Picker
import io.netless.app.ui.components.PrimaryAction
import io.netless.app.ui.components.ResearchFooter
import io.netless.app.ui.components.SectionCard
import io.netless.app.ui.components.StatusPill

@Composable
fun DnsScreen(vm: AppViewModel) {
    val s = LocalStrings.current
    val providers = remember { NativeEngine.dnsProviders() }
    val selected = providers.firstOrNull { it.id == vm.dnsProvider }
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        PageHeader(
            s.t("DNS", "DNS"),
            s.t(
                "Каталог публичных DoH-резолверов и локальный форвардер. Резолвер включается только явно.",
                "Catalogue of public DoH resolvers and a local forwarder. No resolver is enabled implicitly.",
            ),
        )
        SectionCard(s.t("Резолвер", "Resolver")) {
            Picker(
                label = s.t("Провайдер", "Provider"),
                options = providers.map { it.id to it.name },
                selectedId = vm.dnsProvider,
                onSelect = { vm.dnsProvider = it },
            )
            if (selected != null) {
                MonoBlock(selected.url, maxLines = 2)
                Notice("${selected.operator} - ${selected.name}")
            }
            LabeledField(
                label = s.t("Свой URL (переопределяет провайдера)", "Custom URL (overrides provider)"),
                value = vm.dnsCustomUrl,
                placeholder = "https://dns.example.org/dns-query",
                onValueChange = { vm.dnsCustomUrl = it },
            )
            LabeledField(
                label = s.t("Локальный адрес", "Local listener"),
                value = vm.dnsListen,
                onValueChange = { vm.dnsListen = it },
            )
            StatusPill(vm.dnsRunning, vm.dnsStatus)
            PrimaryAction(
                text = if (vm.dnsRunning) s.t("Остановить", "Stop") else s.t("Запустить", "Start"),
                destructive = vm.dnsRunning,
                onClick = vm::toggleDns,
            )
        }
        SectionCard(s.t("Как применить", "How to apply")) {
            Notice(
                s.t(
                    "Android не позволяет приложению менять приватный DNS без подтверждения. Откройте Настройки → Сеть → Приватный DNS и укажите hostname резолвера, либо направьте трафик на локальный адрес через VPN-слой.",
                    "Android does not let an app change Private DNS without confirmation. Open Settings → Network → Private DNS and enter the resolver hostname, or route traffic to the local listener through a VPN layer.",
                ),
            )
        }
        ResearchFooter()
    }
}
