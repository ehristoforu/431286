package io.netless.app.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.netless.app.engine.AppViewModel
import io.netless.app.engine.EngineLog
import io.netless.app.ui.LocalStrings
import io.netless.app.ui.components.PageHeader
import io.netless.app.ui.components.PrimaryAction
import io.netless.app.ui.theme.Ink
import io.netless.app.ui.theme.Paper
import io.netless.app.ui.theme.PaperMuted

@Composable
fun LogsScreen(vm: AppViewModel) {
    val s = LocalStrings.current
    Column(Modifier.fillMaxSize().padding(20.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        PageHeader(
            s.t("Журнал", "Logs"),
            s.t("События соединения без payload и секретов.", "Connection events without payload or secrets."),
        )
        if (vm.logs.isEmpty()) {
            Text(s.t("Пока пусто. Запустите профиль.", "Empty. Start a profile."), color = PaperMuted)
        } else {
            LazyColumn(
                modifier = Modifier.weight(1f).fillMaxWidth(),
                verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                items(vm.logs.reversed()) { line ->
                    Box(
                        Modifier.fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(Ink).padding(10.dp),
                    ) {
                        Text( line, color = PaperMuted, style = MaterialTheme.typography.bodyMedium, fontSize = 12.sp)
                    }
                }
            }
        }
        PrimaryAction(s.t("Очистить", "Clear")) { EngineLog.clear() }
    }
}
