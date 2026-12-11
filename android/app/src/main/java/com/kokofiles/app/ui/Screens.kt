package com.kokofiles.app.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.Share
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Divider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.kokofiles.app.data.Api
import com.kokofiles.app.data.DeviceDto
import com.kokofiles.app.data.FileDto
import com.kokofiles.app.data.FolderDto
import com.kokofiles.app.data.Prefs
import com.kokofiles.app.data.ShareDto
import com.kokofiles.app.data.WebhookTokenDto
import com.kokofiles.app.ui.theme.LocalTokens
import kotlinx.coroutines.launch

private fun humanSize(bytes: Long): String {
    if (bytes < 1024) return "$bytes B"
    val units = listOf("KB", "MB", "GB", "TB")
    var value = bytes / 1024.0
    var i = 0
    while (value >= 1024 && i < units.lastIndex) { value /= 1024; i++ }
    return String.format("%.1f %s", value, units[i])
}

@Composable
fun SectionTitle(text: String, modifier: Modifier = Modifier) {
    val tokens = LocalTokens.current
    Text(
        text = text.uppercase(),
        style = MaterialTheme.typography.labelSmall,
        color = tokens.muted,
        modifier = modifier.padding(top = 8.dp, bottom = 4.dp),
    )
}

@Composable
fun ConnectScreen(prefs: Prefs, onPaired: () -> Unit) {
    val tokens = LocalTokens.current
    val scope = rememberCoroutineScope()
    var server by remember { mutableStateOf(prefs.serverUrl) }
    var code by remember { mutableStateOf("") }
    var status by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }

    Column(Modifier.fillMaxSize().padding(20.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text("Connect server", style = MaterialTheme.typography.headlineMedium)
        Text("Paste the pairing code from the web client: Connect phone.", style = MaterialTheme.typography.bodySmall, color = tokens.muted)
        OutlinedTextField(server, { server = it }, label = { Text("Server URL") }, singleLine = true, modifier = Modifier.fillMaxWidth())
        OutlinedTextField(code, { code = it }, label = { Text("Pairing code") }, singleLine = true, modifier = Modifier.fillMaxWidth())
        Button(
            onClick = {
                busy = true
                status = ""
                scope.launch {
                    try {
                        prefs.serverUrl = server
                        val api = Api(server, null)
                        val claim = api.claim(code, prefs.deviceName)
                        prefs.token = claim.token
                        status = "Paired."
                        onPaired()
                    } catch (e: Exception) {
                        status = e.message ?: "Could not pair."
                    } finally {
                        busy = false
                    }
                }
            },
            enabled = !busy && server.isNotBlank() && code.isNotBlank(),
            modifier = Modifier.fillMaxWidth(),
        ) { Text(if (busy) "Pairing…" else "Pair this phone") }
        if (status.isNotBlank()) Text(status, style = MaterialTheme.typography.bodySmall, color = tokens.muted)
    }
}

@Composable
fun FilesScreen(api: Api, prefs: Prefs, onPickUpload: () -> Unit, uploadLabel: String) {
    val tokens = LocalTokens.current
    val scope = rememberCoroutineScope()
    var path by remember { mutableStateOf("/") }
    var folders by remember { mutableStateOf<List<FolderDto>>(emptyList()) }
    var files by remember { mutableStateOf<List<FileDto>>(emptyList()) }
    var loading by remember { mutableStateOf(true) }
    var error by remember { mutableStateOf<String?>(null) }

    suspend fun refresh() {
        loading = true
        try {
            val listing = api.list(path)
            folders = listing.folders
            files = listing.files
            error = null
        } catch (e: Exception) {
            error = e.message
        } finally {
            loading = false
        }
    }

    LaunchedEffect(path) { refresh() }

    Column(Modifier.fillMaxSize()) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text("Files", style = MaterialTheme.typography.headlineMedium)
                Text(path, style = MaterialTheme.typography.labelSmall, color = tokens.muted)
            }
            Button(onClick = onPickUpload, shape = RoundedCornerShape(tokens.radius.dp)) { Text(uploadLabel) }
        }
        if (loading) {
            Row(Modifier.fillMaxWidth().padding(20.dp), horizontalArrangement = Arrangement.Center) { CircularProgressIndicator() }
        }
        error?.let { Text(it, color = tokens.danger, modifier = Modifier.padding(horizontal = 20.dp)) }
        LazyColumn(Modifier.fillMaxSize()) {
            items(folders, key = { it.id }) { folder ->
                Row(
                    Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(Icons.Filled.List, contentDescription = null, tint = tokens.muted, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.size(12.dp))
                    Text(folder.name, Modifier.weight(1f), maxLines = 1, overflow = TextOverflow.Ellipsis)
                    TextButton(onClick = { path = folder.path }) { Text("Open") }
                }
                Divider(color = tokens.line)
            }
            items(files, key = { it.id }) { file ->
                Row(
                    Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(file.name, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text(humanSize(file.size), style = MaterialTheme.typography.labelSmall, color = tokens.muted)
                    }
                    TextButton(onClick = {
                        scope.launch {
                            runCatching { api.createShare(file.id, 24) }
                        }
                    }) { Icon(Icons.Filled.Share, contentDescription = "Share", modifier = Modifier.size(18.dp)) }
                    TextButton(onClick = { scope.launch { runCatching { api.deleteFile(file.id); refresh() } } }) {
                        Icon(Icons.Filled.Delete, contentDescription = "Delete", tint = tokens.danger, modifier = Modifier.size(18.dp))
                    }
                }
                Divider(color = tokens.line)
            }
        }
    }
}

@Composable
fun TransfersScreen(prefs: Prefs) {
    val tokens = LocalTokens.current
    Column(Modifier.fillMaxSize().padding(20.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text("Transfers", style = MaterialTheme.typography.headlineMedium)
        Card(colors = CardDefaults.cardColors(containerColor = tokens.surface2)) {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text("Camera backup", style = MaterialTheme.typography.titleMedium)
                Text(
                    if (prefs.cameraBackup) "On, to ${prefs.cameraFolder}" else "Off",
                    style = MaterialTheme.typography.bodySmall, color = tokens.muted,
                )
                Text(
                    if (prefs.lastBackedUpMillis == 0L) "No run yet" else "Last run " + android.text.format.DateUtils.getRelativeTimeSpanString(prefs.lastBackedUpMillis),
                    style = MaterialTheme.typography.labelSmall, color = tokens.muted,
                )
            }
        }
        Text("Uploads run one chunk at a time and resume from the server's state after a lost connection.", style = MaterialTheme.typography.bodySmall, color = tokens.muted)
    }
}

@Composable
fun SharesScreen(api: Api) {
    val tokens = LocalTokens.current
    val scope = rememberCoroutineScope()
    var shares by remember { mutableStateOf<List<ShareDto>>(emptyList()) }
    LaunchedEffect(Unit) { runCatching { shares = api.shares() } }
    Column(Modifier.fillMaxSize().padding(20.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text("Shared links", style = MaterialTheme.typography.headlineMedium, modifier = Modifier.weight(1f))
            TextButton(onClick = { scope.launch { runCatching { shares = api.shares() } } }) {
                Icon(Icons.Filled.Refresh, contentDescription = "Refresh")
            }
        }
        LazyColumn {
            items(shares, key = { it.id }) { share ->
                Row(Modifier.fillMaxWidth().padding(vertical = 12.dp), verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Text(share.name.ifBlank { share.slug }, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text("/s/${share.slug}", style = MaterialTheme.typography.labelSmall, color = tokens.muted)
                    }
                    TextButton(onClick = { scope.launch { runCatching { api.revokeShare(share.id); shares = api.shares() } } }) {
                        Text("Revoke", color = tokens.muted)
                    }
                }
                Divider(color = tokens.line)
            }
        }
    }
}

@Composable
fun WebhooksScreen(api: Api) {
    val tokens = LocalTokens.current
    var tokensList by remember { mutableStateOf<List<WebhookTokenDto>>(emptyList()) }
    LaunchedEffect(Unit) { runCatching { tokensList = api.webhookTokens() } }
    Column(Modifier.fillMaxSize().padding(20.dp)) {
        Text("Webhooks", style = MaterialTheme.typography.headlineMedium)
        Text("Bots upload with a token scoped to one folder.", style = MaterialTheme.typography.bodySmall, color = tokens.muted)
        LazyColumn {
            items(tokensList, key = { it.id }) { token ->
                Row(Modifier.fillMaxWidth().padding(vertical = 12.dp)) {
                    Column {
                        Text(token.name)
                        Text("${token.prefix}… → ${token.path ?: "/"}", style = MaterialTheme.typography.labelSmall, color = tokens.muted)
                    }
                }
                Divider(color = tokens.line)
            }
        }
    }
}

@Composable
fun TrashScreen(api: Api) {
    val tokens = LocalTokens.current
    val scope = rememberCoroutineScope()
    var files by remember { mutableStateOf<List<FileDto>>(emptyList()) }
    LaunchedEffect(Unit) { runCatching { files = api.trash().files } }
    Column(Modifier.fillMaxSize().padding(20.dp)) {
        Text("Trash", style = MaterialTheme.typography.headlineMedium)
        LazyColumn {
            items(files, key = { it.id }) { file ->
                Row(Modifier.fillMaxWidth().padding(vertical = 12.dp), verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Text(file.name, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text(humanSize(file.size), style = MaterialTheme.typography.labelSmall, color = tokens.muted)
                    }
                    TextButton(onClick = { scope.launch { runCatching { api.restore(file.id); files = api.trash().files } } }) { Text("Restore") }
                    TextButton(onClick = { scope.launch { runCatching { api.purge(file.id); files = api.trash().files } } }) {
                        Text("Delete", color = tokens.danger)
                    }
                }
                Divider(color = tokens.line)
            }
        }
    }
}

@Composable
fun SettingsScreen(
    prefs: Prefs,
    onChanged: () -> Unit,
    onSignOut: () -> Unit,
    onBackupNow: () -> Unit,
    onOpen: (String) -> Unit = {},
) {
    val tokens = LocalTokens.current
    Column(Modifier.fillMaxSize().padding(20.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Text("Settings", style = MaterialTheme.typography.headlineMedium)
        SectionTitle("Design")
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf("ink" to "Ink", "trove" to "Trove").forEach { (id, label) ->
                Button(onClick = { prefs.design = id; onChanged() }, enabled = prefs.design != id) { Text(label) }
            }
        }
        SectionTitle("Theme")
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf("light" to "Light", "dark" to "Dark", "system" to "System").forEach { (id, label) ->
                Button(onClick = { prefs.theme = id; onChanged() }, enabled = prefs.theme != id) { Text(label) }
            }
        }
        SectionTitle("More")
        for ((label, key) in listOf("Webhooks" to "webhooks", "Trash" to "trash", "Connect phone" to "connect")) {
            TextButton(onClick = { onOpen(key) }, modifier = Modifier.fillMaxWidth()) {
                Text(label, modifier = Modifier.weight(1f))
                Text("Open", color = tokens.muted)
            }
        }
        SectionTitle("Backups")
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text("Camera backup", Modifier.weight(1f))
            Switch(checked = prefs.cameraBackup, onCheckedChange = { prefs.cameraBackup = it; onChanged() })
        }
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text("Wi-Fi only", Modifier.weight(1f))
            Switch(checked = prefs.wifiOnly, onCheckedChange = { prefs.wifiOnly = it; onChanged() })
        }
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text("Charging only", Modifier.weight(1f))
            Switch(checked = prefs.chargingOnly, onCheckedChange = { prefs.chargingOnly = it; onChanged() })
        }
        Button(onClick = onBackupNow, modifier = Modifier.fillMaxWidth()) { Text("Back up now") }
        Spacer(Modifier.height(8.dp))
        Text("Server ${prefs.serverUrl}", style = MaterialTheme.typography.labelSmall, color = tokens.muted)
        TextButton(onClick = onSignOut) { Text("Unpair this phone", color = tokens.danger) }
    }
}

@Composable
fun DevicesList(devices: List<DeviceDto>) {
    Column {
        devices.forEach { device ->
            Row(Modifier.fillMaxWidth().padding(vertical = 8.dp)) {
                Text(device.name, Modifier.weight(1f))
                Text(device.platform, style = MaterialTheme.typography.labelSmall, color = LocalTokens.current.muted)
            }
            Divider(color = LocalTokens.current.line)
        }
    }
}
