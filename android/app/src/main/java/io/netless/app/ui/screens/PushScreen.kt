package io.netless.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import io.netless.app.engine.AppViewModel
import io.netless.app.ui.LocalStrings
import io.netless.app.ui.components.LabeledField
import io.netless.app.ui.components.MonoBlock
import io.netless.app.ui.components.MonoLabel
import io.netless.app.ui.components.Notice
import io.netless.app.ui.components.PageHeader
import io.netless.app.ui.components.PrimaryAction
import io.netless.app.ui.components.ResearchFooter
import io.netless.app.ui.components.SectionCard
import io.netless.app.ui.components.SecondaryAction
import io.netless.app.ui.components.StatusPill

@Composable
fun PushScreen(vm: AppViewModel) {
    val s = LocalStrings.current
    var confirmRemove by remember { mutableStateOf(false) }
    var newUser by remember { mutableStateOf("") }
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        PageHeader(
            s.t("PUSH / сервер", "PUSH / server"),
            s.t(
                "Установка собственного relay на Ubuntu 22.04 по SSH. Сервер остаётся под вашим контролем.",
                "Install your own relay on Ubuntu 22.04 over SSH. The server stays under your control.",
            ),
        )
        SectionCard(s.t("Подключение", "Connection")) {
            LabeledField(
                label = s.t("Адрес", "Host"),
                value = vm.server.host,
                placeholder = "203.0.113.10",
                onValueChange = { vm.server = vm.server.copy(host = it) },
            )
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxWidth()) {
                Column(Modifier.weight(1f)) {
                    LabeledField(
                        label = s.t("Порт", "Port"),
                        value = vm.server.port,
                        keyboardType = KeyboardType.Number,
                        onValueChange = { vm.server = vm.server.copy(port = it) },
                    )
                }
                Column(Modifier.weight(2f)) {
                    LabeledField(
                        label = s.t("Логин", "User"),
                        value = vm.server.user,
                        onValueChange = { vm.server = vm.server.copy(user = it) },
                    )
                }
            }
            LabeledField(
                label = s.t("Пароль SSH", "SSH password"),
                value = vm.server.password,
                visualLines = 1,
                keyboardType = KeyboardType.Password,
                onValueChange = { vm.server = vm.server.copy(password = it) },
            )
            Notice(
                s.t(
                    "Пароль используется только для SSH-сессии и не сохраняется на диск приложения.",
                    "The password is used for the SSH session only and is not written to app storage.",
                ),
            )
            StatusPill(vm.server.installed, if (vm.server.busy) "working" else if (vm.server.installed) "installed" else "not installed")
            PrimaryAction(
                text = s.t("Установить сервер", "Install server"),
                enabled = !vm.server.busy,
                onClick = { vm.runServerAction("install") },
            )
        }

        SectionCard(s.t("Управление", "Lifecycle")) {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxWidth()) {
                OutlinedButton(
                    onClick = { vm.runServerAction("restart") },
                    modifier = Modifier.weight(1f).height(48.dp),
                    enabled = !vm.server.busy,
                ) { Text(s.t("Перезапуск", "Restart")) }
                OutlinedButton(
                    onClick = { vm.runServerAction("update") },
                    modifier = Modifier.weight(1f).height(48.dp),
                    enabled = !vm.server.busy,
                ) { Text(s.t("Обновить", "Update")) }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxWidth()) {
                OutlinedButton(
                    onClick = { vm.runServerAction("status") },
                    modifier = Modifier.weight(1f).height(48.dp),
                    enabled = !vm.server.busy,
                ) { Text(s.t("Статус", "Status")) }
                OutlinedButton(
                    onClick = { vm.runServerAction("logs") },
                    modifier = Modifier.weight(1f).height(48.dp),
                    enabled = !vm.server.busy,
                ) { Text(s.t("Логи", "Logs")) }
            }
            PrimaryAction(
                text = s.t("Удалить сервер", "Remove server"),
                destructive = true,
                enabled = !vm.server.busy,
                onClick = { confirmRemove = true },
            )
            if (vm.server.output.isNotBlank()) {
                MonoLabel(s.t("Вывод", "Output"))
                MonoBlock(vm.server.output, maxLines = 20)
            }
        }

        SectionCard(s.t("Пользователи", "Users")) {
            Notice(
                s.t(
                    "Секреты генерируются локально. Для применения на сервере передайте их установщику; список хранится только в этой сессии.",
                    "Secrets are generated locally. Pass them to the installer to apply; the list lives only in this session.",
                ),
            )
            vm.users.forEach { user ->
                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(user.name, style = androidx.compose.material3.MaterialTheme.typography.titleMedium)
                    MonoBlock(user.secret.ifBlank { "<not generated>" }, maxLines = 1)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        TextButton(onClick = { vm.rotateUser(user.name) }) {
                            Text(s.t("Новый ключ", "Rotate key"))
                        }
                        if (user.name != "owner") {
                            TextButton(onClick = { vm.removeUser(user.name) }) {
                                Text(s.t("Удалить", "Delete"))
                            }
                        }
                    }
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxWidth()) {
                Column(Modifier.weight(1f)) {
                    LabeledField(
                        label = s.t("Новый пользователь", "New user"),
                        value = newUser,
                        onValueChange = { newUser = it },
                    )
                }
                Column(Modifier.weight(1f)) {
                    SecondaryAction(s.t("Добавить", "Add")) {
                        vm.addUser(newUser)
                        newUser = ""
                    }
                }
            }
        }

        SectionCard(s.t("Скрипт установки", "Installer script")) {
            Notice(s.t("Проверяемый скрипт для Ubuntu 22.04. Он создаёт systemd-сервис и отдельного пользователя.", "Reviewed script for Ubuntu 22.04. It creates a systemd service and a dedicated user."))
            MonoBlock(vm.installScript(), maxLines = 24)
        }

        ResearchFooter()
    }

    if (confirmRemove) {
        AlertDialog(
            onDismissRequest = { confirmRemove = false },
            title = { Text(s.t("Удалить сервер?", "Remove server?")) },
            text = { Text(s.t("Сервис и его конфигурация будут удалены. Это действие необратимо.", "The service and its configuration will be removed. This cannot be undone.")) },
            confirmButton = {
                TextButton(onClick = {
                    confirmRemove = false
                    vm.runServerAction("remove")
                }) { Text(s.t("Удалить", "Remove")) }
            },
            dismissButton = {
                TextButton(onClick = { confirmRemove = false }) { Text(s.t("Отмена", "Cancel")) }
            },
        )
    }
}
