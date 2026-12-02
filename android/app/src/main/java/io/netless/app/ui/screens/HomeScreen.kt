package io.netless.app.ui.screens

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
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.netless.app.engine.AppViewModel
import io.netless.app.engine.ConnectionState
import io.netless.app.engine.EngineLog
import io.netless.app.service.CsqttService
import io.netless.app.service.OpenFluxService
import io.netless.app.service.WdttService
import io.netless.app.ui.LocalStrings
import io.netless.app.ui.components.LabeledField
import io.netless.app.ui.components.SectionCard
import io.netless.app.ui.theme.InkSoft
import io.netless.app.ui.theme.Line
import io.netless.app.ui.theme.Paper
import io.netless.app.ui.theme.PaperMuted
import io.netless.app.ui.theme.Success
import kotlinx.coroutines.delay

@Composable
fun HomeScreen(vm: AppViewModel, onOpen: (String) -> Unit = {}) {
    val s = LocalStrings.current
    val context = LocalContext.current
    val state by ConnectionState.value.collectAsStateWithLifecycle()
    var tick by mutableLongStateOf(System.currentTimeMillis())

    val active = state.running || state.starting
    LaunchedEffect(state.running) {
        while (true) {
            tick = System.currentTimeMillis()
            delay(1_000)
        }
    }
    val scale by animateFloatAsState(if (active) 1.02f else 1f, label = "connect")
    val uptime = if (state.running && state.sinceMs > 0) {
        val total = ((tick - state.sinceMs) / 1000).coerceAtLeast(0)
        "%02d:%02d:%02d".format(total / 3600, (total % 3600) / 60, total % 60)
    } else "00:00:00"

    val vpnLauncher = rememberLauncherForActivityResult(ActivityResultContracts.StartActivityForResult()) {
        if (VpnService.prepare(context) == null) CsqttService.start(context)
        else EngineLog.add("CSQTT: VPN permission denied")
    }

    fun connect() {
        vm.save()
        if (active) {
            when (state.mode) {
                "openflux" -> OpenFluxService.stop(context)
                "csqtt" -> CsqttService.stop(context)
                else -> WdttService.stop(context)
            }
        } else when (vm.engineMode) {
            "openflux" -> OpenFluxService.start(context)
            "csqtt" -> {
                val prepare = VpnService.prepare(context)
                if (prepare != null) vpnLauncher.launch(prepare) else CsqttService.start(context)
            }
            else -> WdttService.start(context)
        }
    }

    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Box(Modifier.fillMaxWidth().height(240.dp), contentAlignment = Alignment.Center) {
            Box(
                modifier = Modifier
                    .size((190 * scale).dp)
                    .clip(CircleShape)
                    .background(if (active) Color(0xFF101A10) else InkSoft)
                    .border(if (active) 2.dp else 1.dp, if (active) Success else Line, CircleShape)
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
                            active -> vm.engineMode.uppercase()
                            else -> s.t("НАЖМИТЕ", "TAP TO CONNECT")
                        },
                        style = MaterialTheme.typography.labelLarge,
                        color = PaperMuted,
                    )
                }
            }
        }

        Row(
            Modifier.fillMaxWidth().clip(RoundedCornerShape(18.dp)).background(InkSoft).padding(14.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Column {
                Text("MODE", style = MaterialTheme.typography.labelLarge, color = PaperMuted)
                Text(vm.engineMode.uppercase(), color = Paper, style = MaterialTheme.typography.titleMedium)
            }
            Column {
                Text("UPTIME", style = MaterialTheme.typography.labelLarge, color = PaperMuted)
                Text(uptime, color = Paper, style = MaterialTheme.typography.titleMedium)
            }
            Column(horizontalAlignment = Alignment.End) {
                Text("SOCKS5", style = MaterialTheme.typography.labelLarge, color = PaperMuted)
                Text(
                    if (vm.engineMode == "openflux") "127.0.0.1:${vm.openfluxPort}" else "127.0.0.1:${vm.wdttPort}",
                    color = Paper,
                    style = MaterialTheme.typography.titleMedium,
                )
            }
        }

        Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxWidth()) {
            EngineChip("WDTT", vm.engineMode == "wdtt", Modifier.weight(1f), !active) {
                vm.engineMode = "wdtt"; vm.save()
            }
            EngineChip("OPENFLUX", vm.engineMode == "openflux", Modifier.weight(1f), !active) {
                vm.engineMode = "openflux"; vm.save()
            }
            EngineChip("CSQTT", vm.engineMode == "csqtt", Modifier.weight(1f), !active) {
                vm.engineMode = "csqtt"; vm.save()
            }
        }

        if (vm.engineMode == "openflux") {
            SectionCard(s.t("Подключение OpenFlux", "OpenFlux connection")) {
                LabeledField(
                    label = "Transport",
                    value = vm.openfluxTransport,
                    placeholder = "yandex | mailru | boards | oneme | direct",
                    onValueChange = { vm.openfluxTransport = it; vm.save() },
                )
                LabeledField(
                    label = "URL / token",
                    value = vm.openfluxUrl,
                    visualLines = 2,
                    onValueChange = { vm.openfluxUrl = it; vm.save() },
                )
                LabeledField(
                    label = "SOCKS5 port",
                    value = vm.openfluxPort.toString(),
                    keyboardType = KeyboardType.Number,
                    onValueChange = { vm.openfluxPort = it.toIntOrNull()?.coerceIn(1, 65535) ?: vm.openfluxPort; vm.save() },
                )
                if (state.detail.isNotBlank()) {
                    Text(state.detail, color = if (state.running) Success else PaperMuted, style = MaterialTheme.typography.bodyMedium)
                }
            }
        } else if (vm.engineMode == "csqtt") {
            SectionCard(s.t("Подключение CSQTT", "CSQTT connection")) {
                LabeledField(
                    label = "csqtt:// link",
                    value = vm.csqttLink,
                    visualLines = 4,
                    onValueChange = { vm.csqttLink = it; vm.save() },
                )
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxWidth()) {
                    Column(Modifier.weight(1f)) {
                        LabeledField(
                            label = "VK hash / link",
                            value = vm.vkHashes,
                            onValueChange = { vm.vkHashes = it; vm.save() },
                        )
                    }
                    Column(Modifier.weight(1f)) {
                        LabeledField(
                            label = "Workers",
                            value = vm.csqttWorkers,
                            keyboardType = KeyboardType.Number,
                            onValueChange = { vm.csqttWorkers = it.filter(Char::isDigit); vm.save() },
                        )
                    }
                }
                Text(
                    s.t("CSQTT поднимает системный VPN: TUN создаётся по адресу, который выдал сервер.", "CSQTT opens a system VPN: the TUN is built from the address assigned by the server."),
                    color = PaperMuted,
                    style = MaterialTheme.typography.bodySmall,
                )
                if (state.detail.isNotBlank()) {
                    Text(state.detail, color = if (state.running) Success else PaperMuted, style = MaterialTheme.typography.bodyMedium)
                }
            }
        } else {
        SectionCard(s.t("Подключение WDTT", "WDTT connection")) {
            LabeledField(
                label = s.t("Сервер", "Server"),
                value = vm.lteServer,
                placeholder = "203.0.113.10",
                onValueChange = { vm.lteServer = it; vm.save() },
            )
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxWidth()) {
                Column(Modifier.weight(1f)) {
                    LabeledField(
                        label = s.t("Порт", "Port"),
                        value = vm.ltePort,
                        keyboardType = KeyboardType.Number,
                        onValueChange = { vm.ltePort = it; vm.save() },
                    )
                }
                Column(Modifier.weight(1f)) {
                    LabeledField(
                        label = "VK hash",
                        value = vm.vkHashes,
                        placeholder = "hash1,hash2",
                        onValueChange = { vm.vkHashes = it; vm.save() },
                    )
                }
            }
            LabeledField(
                label = s.t("Пароль", "Password"),
                value = vm.ltePassword,
                onValueChange = { vm.ltePassword = it; vm.save() },
            )
            LabeledField(
                label = s.t("VK access token (необязательно)", "VK access token (optional)"),
                value = vm.vkToken,
                onValueChange = { vm.vkToken = it; vm.save() },
            )
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxWidth()) {
                Column(Modifier.weight(1f)) {
                    LabeledField(
                        label = s.t("Воркеры", "Workers"),
                        value = vm.workers,
                        keyboardType = KeyboardType.Number,
                        onValueChange = { vm.workers = it.filter(Char::isDigit); vm.save() },
                    )
                }
                Column(Modifier.weight(1f)) {
                    LabeledField(
                        label = "SOCKS5 port",
                        value = vm.wdttPort.toString(),
                        keyboardType = KeyboardType.Number,
                        onValueChange = { vm.wdttPort = it.toIntOrNull()?.coerceIn(1, 65535) ?: vm.wdttPort; vm.save() },
                    )
                }
            }
            if (vm.importedProfiles.isNotEmpty()) {
                Text(
                    s.t("Импортированные ключи доступны во вкладке «Профили».", "Imported keys are available in the Profiles tab."),
                    color = PaperMuted,
                    style = MaterialTheme.typography.bodySmall,
                )
            }
            if (state.detail.isNotBlank()) {
                Text(
                    state.detail,
                    color = if (state.running) Success else PaperMuted,
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
            androidx.compose.material3.OutlinedButton(
                onClick = { onOpen("profiles") },
                modifier = Modifier.fillMaxWidth(),
            ) { Text(s.t("Импорт ключа", "Import key")) }
        }
        }
        Spacer(Modifier.height(80.dp))
    }
}


@Composable
private fun EngineChip(text: String, selected: Boolean, modifier: Modifier, enabled: Boolean, onClick: () -> Unit) {
    Text(
        text = text,
        color = if (selected) io.netless.app.ui.theme.Ink else PaperMuted,
        style = MaterialTheme.typography.labelLarge,
        textAlign = androidx.compose.ui.text.style.TextAlign.Center,
        modifier = modifier
            .clip(RoundedCornerShape(12.dp))
            .background(if (selected) Paper else InkSoft)
            .clickable(enabled = enabled, onClick = onClick)
            .padding(vertical = 10.dp),
    )
}
