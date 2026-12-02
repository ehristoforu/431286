package io.netless.app.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.netless.app.ui.LocalStrings
import io.netless.app.ui.theme.Accent
import io.netless.app.ui.theme.Danger
import io.netless.app.ui.theme.Ink
import io.netless.app.ui.theme.InkSoft
import io.netless.app.ui.theme.Line
import io.netless.app.ui.theme.Paper
import io.netless.app.ui.theme.PaperMuted
import io.netless.app.ui.theme.Success

@Composable
fun ScreenColumn(content: @Composable () -> Unit) {
    LazyColumn(
        modifier = Modifier.fillMaxWidth(),
        contentPadding = androidx.compose.foundation.layout.PaddingValues(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        item { content() }
    }
}

@Composable
fun ScreenBody(content: @Composable () -> Unit) {
    Column(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) { content() }
}

@Composable
fun PageHeader(title: String, subtitle: String) {
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(
            text = title,
            style = MaterialTheme.typography.headlineMedium,
            color = Paper,
        )
        Text(
            text = subtitle,
            style = MaterialTheme.typography.bodyMedium,
            color = PaperMuted,
        )
    }
}

@Composable
fun SectionCard(
    title: String? = null,
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(28.dp))
            .background(InkSoft)
            .border(1.dp, Line, RoundedCornerShape(28.dp))
            .padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        if (title != null) {
            Text(
                text = title.uppercase(),
                style = MaterialTheme.typography.labelLarge,
                color = PaperMuted,
            )
        }
        content()
    }
}

@Composable
fun MonoLabel(text: String) {
    Text(
        text = text.uppercase(),
        style = MaterialTheme.typography.labelLarge,
        color = PaperMuted,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
    )
}

@Composable
fun StatusPill(running: Boolean, text: String) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        modifier = Modifier
            .clip(CircleShape)
            .background(if (running) Color(0xFF132013) else InkSoft)
            .border(1.dp, if (running) Success.copy(alpha = 0.5f) else Line, CircleShape)
            .padding(horizontal = 12.dp, vertical = 8.dp),
    ) {
        Box(
            Modifier
                .size(8.dp)
                .clip(CircleShape)
                .background(if (running) Success else PaperMuted),
        )
        Text(
            text = if (text.isBlank()) (if (running) "running" else "stopped") else text,
            style = MaterialTheme.typography.labelLarge,
            color = if (running) Success else PaperMuted,
        )
    }
}

@Composable
fun PrimaryAction(
    text: String,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    destructive: Boolean = false,
    onClick: () -> Unit,
) {
    Button(
        onClick = onClick,
        enabled = enabled,
        modifier = modifier.fillMaxWidth().height(54.dp),
        shape = RoundedCornerShape(18.dp),
        colors = ButtonDefaults.buttonColors(
            containerColor = if (destructive) Danger else Paper,
            contentColor = if (destructive) Ink else Ink,
        ),
    ) {
        Text(text, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold)
    }
}

@Composable
fun SecondaryAction(text: String, modifier: Modifier = Modifier, onClick: () -> Unit) {
    OutlinedButton(
        onClick = onClick,
        modifier = modifier.fillMaxWidth().height(50.dp),
        shape = RoundedCornerShape(16.dp),
        colors = ButtonDefaults.outlinedButtonColors(contentColor = Paper),
    ) {
        Text(text, style = MaterialTheme.typography.bodyMedium)
    }
}

@Composable
fun LabeledField(
    label: String,
    value: String,
    placeholder: String = "",
    keyboardType: androidx.compose.ui.text.input.KeyboardType = androidx.compose.ui.text.input.KeyboardType.Text,
    visualLines: Int = 1,
    onValueChange: (String) -> Unit,
) {
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        MonoLabel(label)
        OutlinedTextField(
            value = value,
            onValueChange = onValueChange,
            placeholder = { Text(placeholder, color = PaperMuted) },
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(16.dp),
            minLines = visualLines,
            maxLines = if (visualLines > 1) 16 else 1,
            keyboardOptions = androidx.compose.foundation.text.KeyboardOptions(keyboardType = keyboardType),
            colors = androidx.compose.material3.OutlinedTextFieldDefaults.colors(
                focusedBorderColor = Paper,
                unfocusedBorderColor = Line,
                focusedTextColor = Paper,
                unfocusedTextColor = Paper,
                cursorColor = Paper,
                focusedContainerColor = Color.Transparent,
                unfocusedContainerColor = Color.Transparent,
            ),
        )
    }
}

@Composable
fun Picker(
    label: String,
    options: List<Pair<String, String>>,
    selectedId: String,
    onSelect: (String) -> Unit,
) {
    var open by remember { mutableStateOf(false) }
    val selected = options.firstOrNull { it.first == selectedId }?.second ?: selectedId
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        MonoLabel(label)
        Box {
            OutlinedButton(
                onClick = { open = true },
                modifier = Modifier.fillMaxWidth().height(52.dp),
                shape = RoundedCornerShape(16.dp),
                colors = ButtonDefaults.outlinedButtonColors(contentColor = Paper),
            ) {
                Text(selected, modifier = Modifier.weight(1f), maxLines = 1, overflow = TextOverflow.Ellipsis)
                Text("v", color = PaperMuted)
            }
            DropdownMenu(
                expanded = open,
                onDismissRequest = { open = false },
                modifier = Modifier.background(InkSoft),
            ) {
                options.forEach { (id, name) ->
                    DropdownMenuItem(
                        text = { Text(name, color = Paper) },
                        onClick = {
                            onSelect(id)
                            open = false
                        },
                    )
                }
            }
        }
    }
}

@Composable
fun Notice(text: String, danger: Boolean = false) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(18.dp))
            .background(if (danger) Color(0xFF2A1212) else InkSoft)
            .border(1.dp, if (danger) Danger.copy(alpha = 0.5f) else Line, RoundedCornerShape(18.dp))
            .padding(14.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Text(if (danger) "!" else "i", color = if (danger) Danger else PaperMuted, fontWeight = FontWeight.Bold)
        Text(text, style = MaterialTheme.typography.bodyMedium, color = if (danger) Danger else PaperMuted)
    }
}

@Composable
fun KeyValueRow(key: String, value: String) {
    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
        MonoLabel(key)
        Text(value, style = MaterialTheme.typography.bodyMedium, color = Paper)
    }
}

@Composable
fun Divider() {
    HorizontalDivider(color = Line)
}

@Composable
fun MonoBlock(text: String, maxLines: Int = 18) {
    Text(
        text = text,
        style = MaterialTheme.typography.bodyMedium.copy(fontFamily = androidx.compose.ui.text.font.FontFamily.Monospace, fontSize = 12.sp),
        color = PaperMuted,
        maxLines = maxLines,
        overflow = TextOverflow.Ellipsis,
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(Ink)
            .padding(12.dp),
    )
}

@Composable
fun ResearchFooter() {
    val s = LocalStrings.current
    Text(
        text = s.t(
            "Netless — исследовательский проект о сетевых транспортах. Не является сервисом доступа и не гарантирует работу в конкретной сети. Используйте с соблюдением закона и правил сети.",
            "Netless is a research project about network transports. It is not an access service and makes no availability claim for any network. Use it in compliance with the law and network policies.",
        ),
        style = MaterialTheme.typography.bodyMedium,
        color = PaperMuted.copy(alpha = 0.7f),
        modifier = Modifier.padding(top = 8.dp),
    )
}

@Composable
fun EmptyListHint(text: String) {
    Text(text, color = PaperMuted, style = MaterialTheme.typography.bodyMedium)
}

// Kept for future screens that need a dense list of transports.
@Composable
fun TransportList(items: List<Pair<String, String>>) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        items.forEach { (name, detail) ->
            Row(
                Modifier.fillMaxWidth().clip(RoundedCornerShape(14.dp)).background(Ink).padding(12.dp),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Text(name, color = Paper, style = MaterialTheme.typography.titleMedium, modifier = Modifier.weight(1f))
                Text(detail, color = PaperMuted, style = MaterialTheme.typography.labelLarge)
            }
        }
    }
}

@Composable
fun Spacer8() = Spacer(Modifier.height(8.dp))
