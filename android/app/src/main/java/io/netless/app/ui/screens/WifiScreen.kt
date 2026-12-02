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
import io.netless.app.ui.components.Notice
import io.netless.app.ui.components.PageHeader
import io.netless.app.ui.components.PrimaryAction
import io.netless.app.ui.components.ResearchFooter
import io.netless.app.ui.components.SectionCard

@Composable
fun WifiScreen(vm: AppViewModel) {
    val s = LocalStrings.current
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        PageHeader(
            s.t("Wi-Fi / Clash", "Wi-Fi / Clash"),
            s.t(
                "Профиль Clash: прокси, группы и правила. Проверка выполняется движком до применения.",
                "Clash profile: proxies, groups and rules. The engine validates it before use.",
            ),
        )
        SectionCard(s.t("YAML профиль", "YAML profile")) {
            LabeledField(
                label = s.t("Конфигурация", "Configuration"),
                value = vm.clashYaml,
                visualLines = 10,
                onValueChange = { vm.clashYaml = it },
            )
            PrimaryAction(s.t("Проверить", "Validate"), onClick = vm::validateClash)
            if (vm.clashStatus.isNotBlank()) Notice(vm.clashStatus, danger = vm.clashStatus != "ok")
        }
        SectionCard(s.t("Поддерживаемые прокси", "Supported proxies")) {
            Notice("ss, vmess, vless, trojan, hysteria2, tuic, wireguard, socks5, http")
            Notice(
                s.t(
                    "Группы: select, url-test, fallback, load-balance, relay. Правила: DOMAIN, GEOIP, IP-CIDR, RULE-SET, MATCH и другие.",
                    "Groups: select, url-test, fallback, load-balance, relay. Rules: DOMAIN, GEOIP, IP-CIDR, RULE-SET, MATCH and others.",
                ),
            )
        }
        ResearchFooter()
    }
}
