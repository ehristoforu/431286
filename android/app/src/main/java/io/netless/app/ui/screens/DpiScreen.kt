package io.netless.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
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
import io.netless.app.ui.components.SecondaryAction
import io.netless.app.ui.components.StatusPill

@Composable
fun DpiScreen(vm: AppViewModel) {
    val s = LocalStrings.current
    val presets = remember { NativeEngine.dpiPresets() }
    val preset = presets.firstOrNull { it.id == vm.dpiPreset } ?: presets.first()
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        PageHeader(
            s.t("DPI", "DPI"),
            s.t(
                "Профили формирования потока на основе открытых исследований. Подключение действует только на этом устройстве.",
                "Stream-shaping profiles based on open research. Runs on this device only.",
            ),
        )
        SectionCard(s.t("Профиль", "Profile")) {
            Picker(
                label = s.t("Стратегия", "Strategy"),
                options = presets.map { it.id to it.name },
                selectedId = vm.dpiPreset,
                onSelect = { vm.dpiPreset = it },
            )
            Notice(preset.description)
            LabeledField(
                label = s.t("Локальный адрес", "Local address"),
                value = vm.dpiListen,
                onValueChange = { vm.dpiListen = it },
            )
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Column(Modifier.weight(1f)) {
                    LabeledField(
                        label = s.t("Split", "Split"),
                        value = vm.dpiSplitOffset,
                        placeholder = s.t("из профиля", "from preset"),
                        keyboardType = androidx.compose.ui.text.input.KeyboardType.Number,
                        onValueChange = { vm.dpiSplitOffset = it.filter(Char::isDigit) },
                    )
                }
                Column(Modifier.weight(1f)) {
                    LabeledField(
                        label = s.t("Повторы", "Repeats"),
                        value = if (vm.dpiRepeats == 0) "" else vm.dpiRepeats.toString(),
                        placeholder = s.t("из профиля", "from preset"),
                        keyboardType = androidx.compose.ui.text.input.KeyboardType.Number,
                        onValueChange = { vm.dpiRepeats = it.toIntOrNull() ?: 0 },
                    )
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Column(Modifier.weight(1f)) {
                    LabeledField(
                        label = "seqovl",
                        value = if (vm.dpiSeqOverlap == 0) "" else vm.dpiSeqOverlap.toString(),
                        placeholder = "0",
                        keyboardType = androidx.compose.ui.text.input.KeyboardType.Number,
                        onValueChange = { vm.dpiSeqOverlap = it.toIntOrNull() ?: 0 },
                    )
                }
                Column(Modifier.weight(1f)) {
                    LabeledField(
                        label = "TTL",
                        value = if (vm.dpiFakeTtl == 0) "" else vm.dpiFakeTtl.toString(),
                        placeholder = "8",
                        keyboardType = androidx.compose.ui.text.input.KeyboardType.Number,
                        onValueChange = { vm.dpiFakeTtl = it.toIntOrNull() ?: 0 },
                    )
                }
            }
            Picker(
                label = s.t("Fooling", "Fooling"),
                options = listOf(
                    "none" to "none",
                    "badseq" to "badseq",
                    "timestamp" to "timestamp",
                    "md5sig" to "md5sig",
                ),
                selectedId = vm.dpiFooling,
                onSelect = { vm.dpiFooling = it },
            )
            StatusPill(vm.dpiRunning, vm.dpiStatus)
            PrimaryAction(
                text = if (vm.dpiRunning) s.t("Остановить", "Stop") else s.t("Запустить", "Start"),
                destructive = vm.dpiRunning,
                onClick = vm::toggleDpi,
            )
            SecondaryAction(s.t("Проверить профиль", "Validate profile")) {
                val cfg = mutableMapOf<String, Any?>(
                    "preset" to vm.dpiPreset,
                    "listen" to vm.dpiListen,
                )
                vm.dpiSplitOffset.toIntOrNull()?.let { cfg["split_offset"] = it }
                if (vm.dpiRepeats > 0) cfg["repeats"] = vm.dpiRepeats
                if (vm.dpiSeqOverlap > 0) cfg["seq_overlap"] = vm.dpiSeqOverlap
                if (vm.dpiFakeTtl > 0) cfg["fake_ttl"] = vm.dpiFakeTtl
                if (vm.dpiFooling != "none") cfg["fooling"] = vm.dpiFooling
                val result = NativeEngine.validate("dpi.local", cfg)
                vm.dpiStatus = if (result.ok) "ok" else "${result.code}: ${result.error}"
            }
        }
        Notice(
            s.t(
                "Профиль меняет границы первых сегментов потока. Синтетические пакеты помечаются, но не отправляются: это задача платформенного слоя.",
                "The profile changes the boundaries of the first stream segments. Synthetic packets are marked but not emitted; that is a platform-layer task.",
            ),
        )
    }
}
