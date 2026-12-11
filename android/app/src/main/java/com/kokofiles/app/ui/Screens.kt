package com.kokofiles.app.ui

import androidx.compose.foundation.Canvas
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.IconButton
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.AlertDialog
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.filled.Add
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.clickable
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.background
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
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
    var newFolderOpen by remember { mutableStateOf(false) }
    var newFolderName by remember { mutableStateOf("") }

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

    // Ink and Trove are two designs, not one design in two typefaces. Ink is the
    // editorial one: a dense single-line table with column rules and no status
    // card, the way the web client's Ink reads.
    val ink = tokens.id == "ink"

    Column(Modifier.fillMaxSize()) {
        // app bar: title, search, overflow
        Row(
            Modifier.fillMaxWidth().padding(start = 20.dp, end = 8.dp, top = 8.dp, bottom = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("Files", style = MaterialTheme.typography.headlineMedium, modifier = Modifier.weight(1f))
            IconButton(onClick = { }) { Icon(Icons.Filled.Search, contentDescription = "Search", tint = tokens.muted) }
            IconButton(onClick = { }) { Icon(Icons.Filled.MoreVert, contentDescription = "More", tint = tokens.muted) }
        }

        if (ink) {
            Text(
                "home server \u00b7 " + (if (error == null) "connected" else "offline"),
                style = MaterialTheme.typography.labelSmall,
                color = if (error == null) tokens.muted else tokens.danger,
                modifier = Modifier.padding(start = 20.dp, top = 2.dp),
            )
        } else {
        // status card: which server this is, and whether it is answering
        Row(
            Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 6.dp)
                .background(tokens.surface2, RoundedCornerShape(tokens.radius.dp))
                .padding(horizontal = 12.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(Icons.Filled.Home, contentDescription = null, tint = tokens.muted, modifier = Modifier.size(16.dp))
            Spacer(Modifier.size(8.dp))
            Text("Home server", style = MaterialTheme.typography.bodySmall, modifier = Modifier.weight(1f))
            Text(
                if (error == null) "Connected" else "Offline",
                style = MaterialTheme.typography.labelSmall,
                color = if (error == null) tokens.fg else tokens.danger,
            )
        }
        }

        if (ink) {
            // column labels over a rule, then the two actions as quiet buttons
            Row(
                Modifier.fillMaxWidth().padding(start = 20.dp, end = 12.dp, top = 16.dp, bottom = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text("NAME", style = MaterialTheme.typography.labelSmall, color = tokens.muted, modifier = Modifier.weight(1f))
                Text("TYPE", style = MaterialTheme.typography.labelSmall, color = tokens.muted, modifier = Modifier.width(52.dp))
                Text("MODIFIED", style = MaterialTheme.typography.labelSmall, color = tokens.muted)
                Spacer(Modifier.size(44.dp))
            }
            Divider(color = tokens.fg, thickness = 1.dp)
            Row(
                Modifier.fillMaxWidth().padding(start = 20.dp, end = 12.dp, top = 10.dp, bottom = 4.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    "${folders.size + files.size} items",
                    style = MaterialTheme.typography.labelSmall, color = tokens.muted, modifier = Modifier.weight(1f),
                )
                OutlinedButton(onClick = { newFolderOpen = true }, shape = RoundedCornerShape(tokens.radius.dp)) {
                    Text("New folder")
                }
                Spacer(Modifier.size(8.dp))
                Button(onClick = onPickUpload, shape = RoundedCornerShape(tokens.radius.dp)) { Text(uploadLabel) }
            }
        } else {

        // section header: what this list is, and the two things you can do to it
        Row(
            Modifier.fillMaxWidth().padding(start = 20.dp, end = 20.dp, top = 14.dp, bottom = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("All files", style = MaterialTheme.typography.titleMedium, modifier = Modifier.weight(1f))
            Button(onClick = onPickUpload, shape = RoundedCornerShape(tokens.radius.dp)) { Text(uploadLabel) }
            Spacer(Modifier.size(8.dp))
            OutlinedButton(onClick = { newFolderOpen = true }, shape = RoundedCornerShape(tokens.radius.dp)) {
                Icon(Icons.Filled.Add, contentDescription = null, modifier = Modifier.size(16.dp))
                Spacer(Modifier.size(4.dp))
                Text("New")
            }
        }
        }

        if (loading) {
            Row(Modifier.fillMaxWidth().padding(20.dp), horizontalArrangement = Arrangement.Center) { CircularProgressIndicator() }
        }
        error?.let { Text(it, color = tokens.danger, modifier = Modifier.padding(horizontal = 20.dp)) }

        LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 96.dp)) {
            if (!loading && folders.isEmpty() && files.isEmpty()) {
                item {
                    Column(Modifier.fillMaxWidth().padding(24.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                        Text("This folder is empty.", style = MaterialTheme.typography.bodyMedium)
                        Text(
                            "Upload a file, or make a folder to put one in.",
                            style = MaterialTheme.typography.bodySmall, color = tokens.muted,
                        )
                        Spacer(Modifier.size(12.dp))
                        Button(onClick = onPickUpload, shape = RoundedCornerShape(tokens.radius.dp)) { Text(uploadLabel) }
                    }
                }
            }
            items(folders, key = { it.id }) { folder ->
                if (ink) {
                    InkRow(
                        name = folder.name, type = "DIR", meta = dayLabel(folder.updatedAt),
                        onClick = { path = folder.path },
                        onShare = { scope.launch { runCatching { api.createShare(folder.id, 24) } } },
                        onDelete = { scope.launch { runCatching { api.deleteFile(folder.id); refresh() } } },
                    )
                } else {
                Row(
                    Modifier.fillMaxWidth().clickable { path = folder.path }
                        .padding(start = 20.dp, end = 8.dp, top = 10.dp, bottom = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    FolderGlyph(tokens.muted)
                    Spacer(Modifier.size(14.dp))
                    Column(Modifier.weight(1f)) {
                        Text(folder.name, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text(
                            "Folder \u00b7 ${dayLabel(folder.updatedAt)}",
                            style = MaterialTheme.typography.labelSmall, color = tokens.muted,
                        )
                    }
                    RowMenu(
                        onShare = { scope.launch { runCatching { api.createShare(folder.id, 24) } } },
                        onDelete = { scope.launch { runCatching { api.deleteFile(folder.id); refresh() } } },
                    )
                }
                Divider(color = tokens.line)
                }
            }
            items(files, key = { it.id }) { file ->
                if (ink) {
                    InkRow(
                        name = file.name, type = typeBadge(file.name),
                        meta = humanSize(file.size) + " \u00b7 " + dayLabel(file.updatedAt),
                        onShare = { scope.launch { runCatching { api.createShare(file.id, 24) } } },
                        onDelete = { scope.launch { runCatching { api.deleteFile(file.id); refresh() } } },
                    )
                } else {
                Row(
                    Modifier.fillMaxWidth().padding(start = 20.dp, end = 8.dp, top = 10.dp, bottom = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        typeBadge(file.name),
                        style = MaterialTheme.typography.labelSmall,
                        color = tokens.muted,
                        modifier = Modifier
                            .background(tokens.surface2, RoundedCornerShape(tokens.radius.dp))
                            .padding(horizontal = 6.dp, vertical = 3.dp),
                    )
                    Spacer(Modifier.size(12.dp))
                    Column(Modifier.weight(1f)) {
                        Text(file.name, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text(
                            "${humanSize(file.size)} \u00b7 ${dayLabel(file.updatedAt)}",
                            style = MaterialTheme.typography.labelSmall, color = tokens.muted,
                        )
                    }
                    RowMenu(
                        onShare = { scope.launch { runCatching { api.createShare(file.id, 24) } } },
                        onDelete = { scope.launch { runCatching { api.deleteFile(file.id); refresh() } } },
                    )
                }
                Divider(color = tokens.line)
                }
            }
        }
    }

    if (newFolderOpen) {
        AlertDialog(
            onDismissRequest = { newFolderOpen = false },
            title = { Text("New folder") },
            text = { OutlinedTextField(newFolderName, { newFolderName = it }, label = { Text("Name") }, singleLine = true) },
            confirmButton = {
                TextButton(onClick = {
                    val name = newFolderName.trim()
                    newFolderOpen = false
                    newFolderName = ""
                    if (name.isNotEmpty()) scope.launch { runCatching { api.newFolder(path, name); refresh() } }
                }) { Text("Create") }
            },
            dismissButton = { TextButton(onClick = { newFolderOpen = false }) { Text("Cancel") } },
        )
    }
}

@Composable
private fun RowMenu(onShare: () -> Unit, onDelete: () -> Unit) {
    val tokens = LocalTokens.current
    var open by remember { mutableStateOf(false) }
    Box {
        IconButton(onClick = { open = true }) {
            Icon(Icons.Filled.MoreVert, contentDescription = "Actions", tint = tokens.muted)
        }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            DropdownMenuItem(text = { Text("Share link") }, onClick = { open = false; onShare() })
            DropdownMenuItem(text = { Text("Move to trash") }, onClick = { open = false; onDelete() })
        }
    }
}

// One line, hairline under it, mono columns: the Ink row.
@Composable
private fun InkRow(
    name: String,
    type: String,
    meta: String,
    onClick: (() -> Unit)? = null,
    onShare: () -> Unit,
    onDelete: () -> Unit,
) {
    val tokens = LocalTokens.current
    val base = Modifier.fillMaxWidth().height(tokens.rowHeight.dp)
    Row(
        if (onClick != null) base.clickable { onClick() } else base,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Spacer(Modifier.size(20.dp))
        Text(name, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
        Text(type, style = MaterialTheme.typography.labelSmall, color = tokens.muted, modifier = Modifier.width(52.dp))
        Text(meta, style = MaterialTheme.typography.labelSmall, color = tokens.muted)
        RowMenu(onShare = onShare, onDelete = onDelete)
    }
    Divider(color = tokens.line)
}

// The core icon set has no folder, and the extended pack is megabytes for one
// shape, so the reference's folder outline is drawn here instead.
@Composable
private fun FolderGlyph(tint: Color, size: Dp = 18.dp) {
    Canvas(Modifier.size(size)) {
        val w = this.size.width
        val h = this.size.height
        val stroke = Stroke(width = w * 0.085f, cap = StrokeCap.Round, join = StrokeJoin.Round)
        val path = Path().apply {
            moveTo(w * 0.07f, h * 0.80f)
            lineTo(w * 0.07f, h * 0.24f)
            lineTo(w * 0.40f, h * 0.24f)
            lineTo(w * 0.50f, h * 0.38f)
            lineTo(w * 0.93f, h * 0.38f)
            lineTo(w * 0.93f, h * 0.80f)
            close()
        }
        drawPath(path, color = tint, style = stroke)
    }
}

private fun typeBadge(name: String): String {
    val ext = name.substringAfterLast('.', "").uppercase()
    return when {
        ext.isEmpty() -> "FILE"
        ext.length > 4 -> ext.take(4)
        else -> ext
    }
}

private fun dayLabel(unix: Long): String {
    if (unix <= 0) return ""
    val then = java.util.Calendar.getInstance().apply { timeInMillis = unix * 1000 }
    val now = java.util.Calendar.getInstance()
    val sameYear = then.get(java.util.Calendar.YEAR) == now.get(java.util.Calendar.YEAR)
    val a = java.util.Calendar.getInstance().apply {
        timeInMillis = unix * 1000
        set(java.util.Calendar.HOUR_OF_DAY, 0); set(java.util.Calendar.MINUTE, 0)
        set(java.util.Calendar.SECOND, 0); set(java.util.Calendar.MILLISECOND, 0)
    }
    val b = java.util.Calendar.getInstance().apply {
        set(java.util.Calendar.HOUR_OF_DAY, 0); set(java.util.Calendar.MINUTE, 0)
        set(java.util.Calendar.SECOND, 0); set(java.util.Calendar.MILLISECOND, 0)
    }
    val days = ((b.timeInMillis - a.timeInMillis) / 86_400_000L).toInt()
    return when {
        days == 0 -> "Today"
        days == 1 -> "Yesterday"
        sameYear -> java.text.SimpleDateFormat("MMM d", java.util.Locale.getDefault()).format(java.util.Date(unix * 1000))
        else -> java.text.SimpleDateFormat("MMM d, yyyy", java.util.Locale.getDefault()).format(java.util.Date(unix * 1000))
    }
}

@Composable
fun TransfersScreen(prefs: Prefs) {
    val tokens = LocalTokens.current
    Column(Modifier.fillMaxSize().padding(20.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text("Backups", style = MaterialTheme.typography.headlineMedium)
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
        if (shares.isEmpty()) {
            Text(
                "No shared links yet. A file's menu makes one.",
                style = MaterialTheme.typography.bodySmall, color = tokens.muted,
                modifier = Modifier.padding(top = 16.dp),
            )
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

// The chip for the design or theme in use is the filled one. Before this the
// current choice was the greyed, unclickable chip, which reads as the opposite.
@Composable
private fun ChoiceChip(label: String, active: Boolean, onClick: () -> Unit) {
    val tokens = LocalTokens.current
    if (active) {
        Button(onClick = {}, shape = RoundedCornerShape(tokens.radius.dp)) { Text(label) }
    } else {
        OutlinedButton(onClick = onClick, shape = RoundedCornerShape(tokens.radius.dp)) { Text(label) }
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
    // bottom padding equals the navigation bar, so the last row is never clipped
    Column(
        Modifier.fillMaxSize().padding(start = 20.dp, end = 20.dp, top = 20.dp, bottom = 96.dp)
            .verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Text("Settings", style = MaterialTheme.typography.headlineMedium)
        SectionTitle("Design")
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf("ink" to "Ink", "trove" to "Trove").forEach { (id, label) ->
                ChoiceChip(label = label, active = prefs.design == id) { prefs.design = id; onChanged() }
            }
        }
        SectionTitle("Theme")
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf("light" to "Light", "dark" to "Dark", "system" to "System").forEach { (id, label) ->
                ChoiceChip(label = label, active = prefs.theme == id) { prefs.theme = id; onChanged() }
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
