package io.netless.app.ui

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
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ScrollableTabRow
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.netless.app.engine.AppViewModel
import io.netless.app.ui.screens.DnsScreen
import io.netless.app.ui.screens.DpiScreen
import io.netless.app.ui.screens.LteScreen
import io.netless.app.ui.screens.PushScreen
import io.netless.app.ui.screens.TgScreen
import io.netless.app.ui.screens.UpdateScreen
import io.netless.app.ui.screens.WifiScreen
import io.netless.app.ui.theme.Ink
import io.netless.app.ui.theme.InkSoft
import io.netless.app.ui.theme.Line
import io.netless.app.ui.theme.NetlessTheme
import io.netless.app.ui.theme.Paper
import io.netless.app.ui.theme.PaperMuted

private data class TabItem(val id: String, val ru: String, val en: String)

private val tabs = listOf(
    TabItem("dpi", "DPI", "DPI"),
    TabItem("tg", "TG", "TG"),
    TabItem("dns", "DNS", "DNS"),
    TabItem("wifi", "Wi-Fi", "Wi-Fi"),
    TabItem("lte", "LTE", "LTE"),
    TabItem("push", "PUSH", "PUSH"),
    TabItem("update", "UPDATE", "UPDATE"),
)

@Composable
fun NetlessApp(vm: AppViewModel) {
    NetlessTheme {
        val strings = remember(vm.language) { Strings(vm.language) }
        CompositionLocalProvider(LocalStrings provides strings) {
            var selected by remember { mutableIntStateOf(0) }
            Column(
                Modifier.fillMaxSize().background(Ink).statusBarsPadding(),
            ) {
                TopWordmark(vm)
                ScrollableTabRow(
                    selectedTabIndex = selected,
                    containerColor = Ink,
                    contentColor = Paper,
                    edgePadding = 16.dp,
                    divider = { Box(Modifier.fillMaxWidth().padding(horizontal = 16.dp).background(Line).padding(top = 1.dp)) },
                ) {
                    tabs.forEachIndexed { index, tab ->
                        Tab(
                            selected = selected == index,
                            onClick = { selected = index },
                            text = {
                                Text(
                                    if (strings.isRu) tab.ru else tab.en,
                                    style = MaterialTheme.typography.labelLarge,
                                    fontWeight = if (selected == index) FontWeight.Bold else FontWeight.Normal,
                                    fontSize = 12.sp,
                                )
                            },
                        )
                    }
                }
                Crossfade(targetState = selected, label = "tab") { index ->
                    when (tabs[index].id) {
                        "dpi" -> DpiScreen(vm)
                        "tg" -> TgScreen(vm)
                        "dns" -> DnsScreen(vm)
                        "wifi" -> WifiScreen(vm)
                        "lte" -> LteScreen(vm)
                        "push" -> PushScreen(vm)
                        else -> UpdateScreen(vm)
                    }
                }
            }
        }
    }
}

@Composable
private fun TopWordmark(vm: AppViewModel) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 16.dp),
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
                text = "research transport toolkit",
                style = MaterialTheme.typography.labelLarge,
                color = PaperMuted,
            )
        }
        Row(
            modifier = Modifier
                .clip(RoundedCornerShape(14.dp))
                .background(InkSoft)
                .padding(4.dp),
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            LanguageChip("RU", vm.language == Language.RU) { vm.updateLanguage(Language.RU) }
            LanguageChip("EN", vm.language == Language.EN) { vm.updateLanguage(Language.EN) }
        }
    }
}

@Composable
private fun LanguageChip(label: String, active: Boolean, onClick: () -> Unit) {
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
