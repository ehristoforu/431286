package io.netless.app.ui.screens

import android.content.Intent
import android.net.VpnService
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.netless.app.engine.AppViewModel
import io.netless.app.engine.ConnectionState
import io.netless.app.engine.EngineLog
import io.netless.app.engine.NativeEngine
import io.netless.app.service.NetlessVpnService
import io.netless.app.service.ProxyService
import io.netless.app.ui.LocalStrings
import io.netless.app.ui.components.LabeledField
import io.netless.app.ui.components.Notice
import io.netless.app.ui.components.Picker
import io.netless.app.ui.components.ResearchFooter
import io.netless.app.ui.components.SectionCard
import io.netless.app.ui.theme.Danger
import io.netless.app.ui.theme.Ink
import io.netless.app.ui.theme.InkSoft
import io.netless.app.ui.theme.Line
import io.netless.app.ui.theme.Paper
import io.netless.app.ui.theme.PaperMuted
import io.netless.app.ui.theme.Success
import kotlinx.coroutines.delay

@Composable
fun HomeScreen(vm: AppViewModel) {
    val s = LocalStrings.current
    val context = LocalContext.current
    val state by ConnectionState.value.collectAsStateWithLifecycle()
    val presets = remember { NativeEngine.dpiPresets() }
    val preset = presets.firstOrNull { it.id == vm.dpiPreset } ?: presets.firstOrNull()
    var stats by remember { mutableStateOf(longArrayOf(0, 0, 0, 0)) }
    var tick by mutableLongStateOf(System.currentTimeMillis())

    val vpnLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.StartActivityForResult(),
    ) {
        if (VpnService.prepare(context) == null) {
            NetlessVpnService.start(context)
            EngineLog.add("VPN permission granted")
        } else {
            EngineLog.add("VPN permission denied")
        }
    }

    LaunchedEffect(state.running, state.mode) {
        while (true) {
            stats = if (state.running && state.mode == "vpn") {
                NetlessVpnService.stats()
            } else {
                longArrayOf(0, 0, 0, 0)
            }
            tick = System.currentTimeMillis()
            delay(2_000)
        }
    }

    fun connect() {
        vm.save()
        if (state.running || state.starting) {
            if (state.mode == "vpn") NetlessVpnService.stop(context) else ProxyService.stop(context)
            return
        }
        if (vm.connectionMode == "socks") {
            ProxyService.start(context)
        } else {
            val prepare = VpnService.prepare(context)
            if (prepare != null) vpnLauncher.launch(prepare) else NetlessVpnService.start(context)
        }
    }

    val active = state.running || state.starting
    val buttonScale by animateFloatAsState(if (active) 1.02f else 1f, label = "connect")
    val uptime = if (state.running && state.sinceMs > 0) {
        val total = ((tick - state.sinceMs) / 1000).coerceAtLeast(0)
        "%02d:%02d:%02d".format(total / 3600, (total % 3600) / 60, total % 60)
    } else "00:00:00"

    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        // Big connection control.
        Box(
            modifier = Modifier.fillMaxWidth().height(300.dp),
            contentAlignment = Alignment.Center,
        ) {
            Box(
                modifier = Modifier
                    .size((210 * buttonScale).dp)
                    .clip(CircleShape)
                    .background(if (active) Color(0xFF101A10) else InkSoft)
                    .border(
                        width = if (active) 2.dp else 1.dp,
                        color = if (active) Success else Line,
                        shape = CircleShape,
                    )
                    .clickable { connect() },
                contentAlignment = Alignment.Center,
            ) {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Text(
                        if (state.starting) "..." else if (active) "STOP" else "START",
                        style = MaterialTheme.typography.displaySmall,
                        color = if (active) Success else Paper,
                    )
                    Text(
                        when {
                            state.starting -> s.t("ПОДКЛЮЧЕНИЕ", "CONNECTING")
                            active -> s.t("АКТИВНО", "ACTIVE")
                            else -> s.t("НАЖМИТЕ", "TAP TO CONNECT")
                        },
                        style = MaterialTheme.typography.labelLarge,
                        color = PaperMuted,
                    )
                }
            }
        }

        // Status strip.
        Row(
            Modifier.fillMaxWidth().clip(RoundedCornerShape(18.dp)).background(InkSoft).padding(14.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Column {
                Text("MODE", style = MaterialTheme.typography.labelLarge, color = PaperMuted)
                Text(state.mode.uppercase(), color = Paper, style = MaterialTheme.typography.titleMedium)
            }
            Column {
                Text("UPTIME", style = MaterialTheme.typography.labelLarge, color = PaperMuted)
                Text(uptime, color = Paper, style = MaterialTheme.typography.titleMedium)
            }
            Column(horizontalAlignment = Alignment.End) {
                Text("TRAFFIC", style = MaterialTheme.typography.labelLarge, color = PaperMuted)
                Text(
                    "${stats[1] / 1024 / 1024} / ${stats[3] / 1024 / 1024} MB",
                    color = Paper,
                    style = MaterialTheme.typography.titleMedium,
                )
            }
        }

        SectionCard(s.t("Режим", "Mode")) {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxWidth()) {
                ModeChip("VPN", vm.connectionMode == "vpn", Modifier.weight(1f), !active) {
                    vm.connectionMode = "vpn"
                    vm.save()
                }
                ModeChip("SOCKS5", vm.connectionMode == "socks", Modifier.weight(1f), !active) {
                    vm.connectionMode = "socks"
                    vm.save()
                }
            }
            Picker(
                label = s.t("Профиль DPI", "DPI profile"),
                options = presets.map { it.id to it.name },
                selectedId = vm.dpiPreset,
                onSelect = {
                    vm.dpiPreset = it
                    vm.save()
                },
            )
            preset?.let { Notice(it.description) }
            LabeledField(
                label = s.t("Порт локального SOCKS5", "Local SOCKS5 port"),
                value = vm.socksPort.toString(),
                onValueChange = { vm.socksPort = it.toIntOrNull()?.coerceIn(1, 65535) ?: vm.socksPort },
            )
            if (state.detail.isNotBlank()) {
                Text(state.detail, color = if (state.running) Success else PaperMuted, style = MaterialTheme.typography.bodyMedium)
            }
        }

        SectionCard(s.t("Дополнительно", "Extras")) {
            ToggleRow(
                title = "Telegram MTProto",
                subtitle = if (vm.tgRunning) "127.0.0.1:" + vm.tgListen.substringAfterLast(':') else s.t("Локальный мост", "Local bridge"),
                checked = vm.tgRunning,
                onChange = { vm.toggleTg() },
            )
            ToggleRow(
                title = "DNS over HTTPS",
                subtitle = if (vm.dnsRunning) vm.dnsProvider else s.t("Локальный DoH", "Local DoH"),
                checked = vm.dnsRunning,
                onChange = { vm.toggleDns() },
            )
            Notice(
                s.t(
                    "VPN направляет трафик устройства через локальный SOCKS5-шейпер. Telegram и DNS запускаются отдельно.",
                    "VPN routes device traffic through the local SOCKS5 shaper. Telegram and DNS run separately.",
                ),
            )
        }

        if (vm.logs.isNotEmpty()) {
            SectionCard(s.t("Последние события", "Recent events")) {
                vm.logs.takeLast(4).forEach { line ->
                    Text(line, color = PaperMuted, style = MaterialTheme.typography.bodyMedium, fontSize = 12.sp)
                }
            }
        }
        ResearchFooter()
        Spacer(Modifier.height(80.dp))
    }
}

@Composable
private fun ModeChip(text: String, selected: Boolean, modifier: Modifier, enabled: Boolean, onClick: () -> Unit) {
    Text(
        text = text,
        color = if (selected) Ink else PaperMuted,
        style = MaterialTheme.typography.titleMedium,
        modifier = modifier
            .clip(RoundedCornerShape(14.dp))
            .background(if (selected) Paper else Ink)
            .border(1.dp, if (selected) Paper else Line, RoundedCornerShape(14.dp))
            .clickable(enabled = enabled, onClick = onClick)
            .padding(vertical = 14.dp),
        textAlign = androidx.compose.ui.text.style.TextAlign.Center,
    )
}

@Composable
private fun ToggleRow(title: String, subtitle: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    Row(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(14.dp)).background(Ink).padding(14.dp),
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
