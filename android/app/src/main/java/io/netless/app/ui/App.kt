package io.netless.app.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.Crossfade
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Folder
import androidx.compose.material.icons.filled.PowerSettingsNew
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.Storage
import androidx.compose.material.icons.filled.Terminal
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.netless.app.engine.AppViewModel
import io.netless.app.engine.ConnectionState
import io.netless.app.ui.screens.DnsScreen
import io.netless.app.ui.screens.DpiScreen
import io.netless.app.ui.screens.HomeScreen
import io.netless.app.ui.screens.LogsScreen
import io.netless.app.ui.screens.LteScreen
import io.netless.app.ui.screens.ProfilesScreen
import io.netless.app.ui.screens.PushScreen
import io.netless.app.ui.screens.SettingsHub
import io.netless.app.ui.screens.TgScreen
import io.netless.app.ui.screens.UpdateScreen
import io.netless.app.ui.screens.WifiScreen
import io.netless.app.ui.theme.Ink
import io.netless.app.ui.theme.InkSoft
import io.netless.app.ui.theme.Line
import io.netless.app.ui.theme.NetlessTheme
import io.netless.app.ui.theme.Paper
import io.netless.app.ui.theme.PaperMuted
import io.netless.app.ui.theme.Success

private data class NavItem(val labelRu: String, val labelEn: String, val icon: ImageVector)

private val navItems = listOf(
    NavItem("Подключение", "Connect", Icons.Filled.PowerSettingsNew),
    NavItem("Профили", "Profiles", Icons.Filled.Folder),
    NavItem("Серверы", "Servers", Icons.Filled.Storage),
    NavItem("Настройки", "Settings", Icons.Filled.Settings),
    NavItem("Журнал", "Logs", Icons.Filled.Terminal),
)

@Composable
fun NetlessApp(vm: AppViewModel) {
    NetlessTheme {
        val strings = remember(vm.language) { Strings(vm.language) }
        CompositionLocalProvider(LocalStrings provides strings) {
            var tab by rememberSaveable { mutableIntStateOf(0) }
            var section by rememberSaveable { mutableStateOf<String?>(null) }
            BackHandler(enabled = section != null) { section = null }

            Column(Modifier.fillMaxSize().background(Ink).statusBarsPadding()) {
                TopBar(vm)
                Box(Modifier.weight(1f)) {
                    Crossfade(targetState = section, label = "section") { current ->
                        if (current != null) {
                            SectionHost(current, strings, vm) { section = null }
                        } else {
                            Crossfade(targetState = tab, label = "tab") { index ->
                                when (index) {
                                    0 -> HomeScreen(vm) { target ->
                                        if (target == "profiles") {
                                            section = null
                                            tab = 1
                                        } else {
                                            section = target
                                        }
                                    }
                                    1 -> ProfilesScreen(vm) { section = it }
                                    2 -> PushScreen(vm)
                                    3 -> SettingsHub(vm) { section = it }
                                    else -> LogsScreen(vm)
                                }
                            }
                        }
                    }
                }
                NavigationBar(containerColor = Ink, contentColor = Paper) {
                    navItems.forEachIndexed { index, item ->
                        NavigationBarItem(
                            selected = tab == index && section == null,
                            onClick = {
                                section = null
                                tab = index
                            },
                            icon = { Icon(item.icon, contentDescription = null) },
                            label = {
                                Text(
                                    if (strings.isRu) item.labelRu else item.labelEn,
                                    fontSize = 11.sp,
                                )
                            },
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun SectionHost(
    id: String,
    strings: Strings,
    vm: AppViewModel,
    onBack: () -> Unit,
) {
    Column(Modifier.fillMaxSize()) {
        Row(
            Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = "<  " + strings.t("Назад", "Back"),
                color = Paper,
                style = MaterialTheme.typography.titleMedium,
                modifier = Modifier
                    .clip(RoundedCornerShape(10.dp))
                    .clickable(onClick = onBack)
                    .padding(8.dp),
            )
        }
        Box(Modifier.weight(1f)) {
            when (id) {
                "dpi" -> DpiScreen(vm)
                "tg" -> TgScreen(vm)
                "dns" -> DnsScreen(vm)
                "wifi" -> WifiScreen(vm)
                "lte" -> LteScreen(vm)
                "push" -> PushScreen(vm)
                "update" -> UpdateScreen(vm)
                "logs" -> LogsScreen(vm)
                else -> SettingsHub(vm) { }
            }
        }
    }
}

@Composable
private fun TopBar(vm: AppViewModel) {
    val state by ConnectionState.value.collectAsStateWithLifecycle()
    Row(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Column {
            Text(
                text = "NETLESS",
                style = MaterialTheme.typography.headlineMedium,
                color = Paper,
                letterSpacing = 2.sp,
            )
            Text(
                text = if (state.running) "active" else "research transport toolkit",
                style = MaterialTheme.typography.labelLarge,
                color = if (state.running) Success else PaperMuted,
            )
        }
        Row(
            modifier = Modifier.clip(RoundedCornerShape(14.dp)).background(InkSoft).padding(4.dp),
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            LangChip("RU", vm.language == Language.RU) { vm.updateLanguage(Language.RU) }
            LangChip("EN", vm.language == Language.EN) { vm.updateLanguage(Language.EN) }
        }
    }
    Box(Modifier.fillMaxWidth().padding(horizontal = 16.dp).background(Line).padding(top = 1.dp)) {}
}

@Composable
private fun LangChip(label: String, active: Boolean, onClick: () -> Unit) {
    Text(
        text = label,
        style = MaterialTheme.typography.labelLarge,
        color = if (active) Ink else PaperMuted,
        modifier = Modifier
            .clip(RoundedCornerShape(10.dp))
            .background(if (active) Paper else InkSoft)
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 7.dp),
    )
}
