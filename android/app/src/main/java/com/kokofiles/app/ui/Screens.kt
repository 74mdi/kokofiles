package com.kokofiles.app.ui

import androidx.compose.foundation.Canvas
import androidx.compose.ui.draw.rotate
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
import androidx.compose.foundation.border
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
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Divider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CheckboxDefaults
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.material3.RadioButton
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.text.AnnotatedString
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
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.kokofiles.app.data.Api
import com.kokofiles.app.data.DeviceDto
import com.kokofiles.app.data.FileDto
import com.kokofiles.app.data.FolderDto
import com.kokofiles.app.data.Prefs
import com.kokofiles.app.data.ShareDto
import com.kokofiles.app.data.WebhookTokenDto
import com.kokofiles.app.R
import com.kokofiles.app.ui.theme.Eyebrow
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
        if (tokens.id != "ink") Eyebrow("Devices")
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
            shape = RoundedCornerShape(tokens.radius.dp),
            colors = ButtonDefaults.buttonColors(
                containerColor = tokens.accent, contentColor = tokens.accentFg,
                disabledContainerColor = tokens.surface2, disabledContentColor = tokens.muted,
            ),
            modifier = Modifier.fillMaxWidth(),
        ) { Text(if (busy) "Pairing…" else "Pair this phone") }
        if (status.isNotBlank()) Text(status, style = MaterialTheme.typography.bodySmall, color = tokens.muted)
    }
}

@Composable
fun FilesScreen(api: Api, prefs: Prefs, onPickUpload: () -> Unit, uploadLabel: String) {
    val tokens = LocalTokens.current
    val context = LocalContext.current
    val clipboard = LocalClipboardManager.current
    val scope = rememberCoroutineScope()
    val ink = tokens.id == "ink"

    var path by remember { mutableStateOf("/") }
    var folders by remember { mutableStateOf<List<FolderDto>>(emptyList()) }
    var files by remember { mutableStateOf<List<FileDto>>(emptyList()) }
    var loading by remember { mutableStateOf(true) }
    var error by remember { mutableStateOf<String?>(null) }
    var query by remember { mutableStateOf("") }
    var sort by remember { mutableStateOf("name") }
    var sortOpen by remember { mutableStateOf(false) }
    // selection holds file ids and "folder:<id>" entries, the same shape the site uses
    var selected by remember { mutableStateOf<Set<String>>(emptySet()) }
    var newFolderOpen by remember { mutableStateOf(false) }
    var newFolderName by remember { mutableStateOf("") }
    var notice by remember { mutableStateOf<String?>(null) }
    var confirmDelete by remember { mutableStateOf<String?>(null) }
    var details by remember { mutableStateOf<FileDto?>(null) }
    var shareLink by remember { mutableStateOf<String?>(null) }
    var actions by remember { mutableStateOf<FileDto?>(null) }
    var shareFor by remember { mutableStateOf<FileDto?>(null) }
    var moveOpen by remember { mutableStateOf(false) }

    suspend fun refresh() {
        loading = true
        try {
            val listing = api.list(path, query, sort, "asc")
            folders = listing.folders
            files = listing.files
            error = null
        } catch (e: Exception) {
            error = e.message
        } finally {
            loading = false
        }
    }

    LaunchedEffect(path, sort) { refresh() }

    fun save(name: String, bytes: ByteArray) {
        scope.launch {
            val where = runCatching { saveToDownloads(context, name, bytes) }.getOrNull()
            notice = if (where != null) "Saved $name to Downloads" else "Could not save $name"
        }
    }

    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState())
            .padding(start = 20.dp, end = 20.dp, top = 24.dp, bottom = 96.dp),
    ) {
        if (!ink) KfLabel("Workspace", modifier = Modifier.padding(bottom = 4.dp))
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.Top) {
            Column(Modifier.weight(1f)) {
                Text(if (path == "/") "Files" else path.trimEnd('/').substringAfterLast('/'), style = kfDisplay(24))
                // The site shows a crumb trail only inside a folder, and hides it at the root.
                if (path != "/") {
                    val segments = path.trim('/').split('/').filter { it.isNotEmpty() }
                    Row(
                        Modifier.padding(top = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(2.dp),
                    ) {
                        Text("/", style = kfMono11(), modifier = Modifier.clickable { path = "/" })
                        for ((index, segment) in segments.withIndex()) {
                            Icon(
                                painterResource(R.drawable.kf_chevron), contentDescription = null,
                                tint = tokens.muted, modifier = Modifier.size(10.dp),
                            )
                            Text(
                                segment,
                                style = kfMono11(),
                                color = if (index == segments.lastIndex) tokens.fg else tokens.muted,
                                modifier = Modifier.clickable { path = "/" + segments.take(index + 1).joinToString("/") },
                            )
                        }
                    }
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                KfBtn("Folder", iconRes = R.drawable.kf_plus) { newFolderOpen = true }
                KfBtn(uploadLabel, primary = true, iconRes = R.drawable.kf_upload, onClick = onPickUpload)
            }
        }

        Spacer(Modifier.height(12.dp))

        // The site's toolbar wraps at phone width: search and the 132dp sort box on
        // the first line, the Zip button under them. There is no view toggle here:
        // the app has one view, so the button would switch nothing.
        Row(
            Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            KfInput(
                query, { query = it }, "Search this folder",
                modifier = Modifier.weight(1f), imeAction = ImeAction.Search,
                onIme = { scope.launch { refresh() } },
            )
            Box {
                KfSelect(sortLabel(sort)) { sortOpen = true }
                DropdownMenu(expanded = sortOpen, onDismissRequest = { sortOpen = false }) {
                    for ((key, label) in listOf("name" to "Name", "size" to "Size", "date" to "Modified", "type" to "Type")) {
                        DropdownMenuItem(text = { Text(label) }, onClick = { sortOpen = false; sort = key })
                    }
                }
            }
        }
        Spacer(Modifier.height(8.dp))
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            KfBtn("Zip", iconRes = R.drawable.kf_download) {
                scope.launch {
                    val zipId = folders.firstOrNull { path == "/" }?.id
                    if (zipId != null) save("folder.zip", api.folderZipBytes(zipId)) else notice = "Nothing to zip here"
                }
            }
        }

        if (selected.isNotEmpty()) {
            Spacer(Modifier.height(12.dp))
            KfCard {
                Row(
                    Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    KfLabel("${selected.size} selected")
                    Spacer(Modifier.weight(1f))
                    KfBtn("Share", iconRes = R.drawable.kf_share) {
                        shareFor = files.firstOrNull { it.id in selected }
                    }
                    KfBtn("Move to\u2026") { moveOpen = true }
                    KfBtn("Trash", danger = true, iconRes = R.drawable.kf_trash) {
                        val ids = selected.filter { !it.startsWith("folder:") }
                        scope.launch {
                            runCatching { api.batch(ids, "delete") }
                            selected = emptySet()
                            refresh()
                        }
                    }
                }
            }
        }

        error?.let { Text(it, color = tokens.danger, style = kfText(), modifier = Modifier.padding(top = 8.dp)) }
        notice?.let { Text(it, style = kfText(), color = tokens.muted, modifier = Modifier.padding(top = 8.dp)) }

        // pinned: the site shows the first four folders as cards, Trove only
        if (!ink && folders.isNotEmpty()) {
            Spacer(Modifier.height(16.dp))
            for (chunk in folders.take(4).chunked(2)) {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
                    for (folder in chunk) {
                        Column(
                            Modifier.weight(1f).clickable { path = folder.path }
                                .background(tokens.surface, RoundedCornerShape(tokens.radiusLg.dp))
                                .border(1.dp, tokens.line, RoundedCornerShape(tokens.radiusLg.dp))
                                .padding(12.dp),
                        ) {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Icon(painterResource(R.drawable.kf_folder), contentDescription = null, tint = tokens.muted, modifier = Modifier.size(14.dp))
                                Spacer(Modifier.width(8.dp))
                                KfLabel("Pinned")
                            }
                            Spacer(Modifier.height(8.dp))
                            Text(folder.name, style = kfText(), maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Text(folder.path, style = kfMono11(), maxLines = 1)
                        }
                    }
                    if (chunk.size == 1) Spacer(Modifier.weight(1f))
                }
                Spacer(Modifier.height(8.dp))
            }
            Spacer(Modifier.height(8.dp))
        }

        if (loading && files.isEmpty() && folders.isEmpty()) {
            Row(Modifier.fillMaxWidth().padding(20.dp), horizontalArrangement = Arrangement.Center) { CircularProgressIndicator() }
        }

        if (!loading && files.isEmpty() && folders.isEmpty()) {
            KfEmpty(
                if (query.isNotBlank()) "No matches here" else "This folder is empty",
                if (query.isNotBlank()) "Nothing in this folder matches \u201c$query\u201d." else "Upload files or create a webhook for your bots.",
            ) { KfBtn("Upload files", primary = true, iconRes = R.drawable.kf_upload, onClick = onPickUpload) }
        } else if (files.isNotEmpty() || folders.isNotEmpty()) {
            // No column header on a phone: the site hides it below md and gives the
            // width to the name. The rows live in one card, as they do there.
            KfCard {
                folders.forEachIndexed { index, folder ->
                    val key = "folder:${folder.id}"
                    KfRow(last = index == folders.lastIndex && files.isEmpty()) {
                        KfCheck(key in selected, "Select ${folder.name}") { on ->
                            selected = if (on) selected + key else selected - key
                        }
                        Box(Modifier.width(24.dp), contentAlignment = Alignment.Center) {
                            Icon(painterResource(R.drawable.kf_folder), contentDescription = null, tint = tokens.muted, modifier = Modifier.size(16.dp))
                        }
                        Text(
                            folder.name, style = kfText(), maxLines = 1, overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f).clickable { path = folder.path },
                        )
                        KfIconBtn(R.drawable.kf_download, "Download ${folder.name} as zip") {
                            scope.launch { save("${folder.name}.zip", api.folderZipBytes(folder.id)) }
                        }
                        KfIconBtn(R.drawable.kf_trash, "Delete ${folder.name}") { confirmDelete = key }
                    }
                }
                files.forEachIndexed { index, file ->
                    KfRow(last = index == files.lastIndex) {
                        KfCheck(file.id in selected, "Select ${file.name}") { on ->
                            selected = if (on) selected + file.id else selected - file.id
                        }
                        Box(Modifier.width(24.dp), contentAlignment = Alignment.Center) {
                            Icon(painterResource(R.drawable.kf_file), contentDescription = null, tint = tokens.muted, modifier = Modifier.size(16.dp))
                        }
                        Column(Modifier.weight(1f).clickable { details = file }) {
                            Text(file.name, style = kfText(), maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Text(
                                humanSize(file.size) + " \u00b7 " + relativeTime(file.createdAt),
                                style = kfMono11(), maxLines = 1,
                            )
                        }
                        KfIconBtn(R.drawable.kf_play, "Preview ${file.name}") { details = file }
                        KfIconBtn(R.drawable.kf_download, "Download ${file.name}") {
                            scope.launch { save(file.name, api.fileBytes(file.id)) }
                        }
                        KfIconBtn(R.drawable.kf_more, "More actions for ${file.name}") { actions = file }
                    }
                }
            }
        }

        Spacer(Modifier.height(12.dp))
        // The site's dashed drop zone, kept as an element and made the phone's
        // version of it: there is nothing to drag on a touch screen, so a tap opens
        // the picker.
        KfDropZone(
            "Tap to upload to ",
            "4 MiB chunks, sha256 per chunk, resumes after a reload",
            path,
            onClick = onPickUpload,
        )
    }

    if (newFolderOpen) {
        AlertDialog(
            onDismissRequest = { newFolderOpen = false },
            title = { Text("New folder", style = kfDisplay(17)) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    KfLabel("Folder name")
                    KfInput(newFolderName, { newFolderName = it }, "Folder name", modifier = Modifier.fillMaxWidth())
                }
            },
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

    confirmDelete?.let { key ->
        val isFolder = key.startsWith("folder:")
        val id = if (isFolder) key.removePrefix("folder:") else key
        val label = if (isFolder) folders.firstOrNull { it.id == id }?.name else files.firstOrNull { it.id == id }?.name
        AlertDialog(
            onDismissRequest = { confirmDelete = null },
            title = { Text(if (isFolder) "Move folder to trash" else "Move to trash", style = kfDisplay(17)) },
            text = { Text(if (isFolder) "Move \u201c${label ?: "this folder"}\u201d and everything in it to the trash?" else "Move \u201c${label ?: "this file"}\u201d to the trash?", style = kfText()) },
            confirmButton = {
                TextButton(onClick = {
                    confirmDelete = null
                    scope.launch { runCatching { api.deleteFile(id); refresh() } }
                }) { Text("Move to trash", color = tokens.danger) }
            },
            dismissButton = { TextButton(onClick = { confirmDelete = null }) { Text("Cancel") } },
        )
    }

    // The site's row menu: rename, copy the link, make a share link, or trash it.
    actions?.let { file ->
        var name by remember(file.id) { mutableStateOf(file.name) }
        AlertDialog(
            onDismissRequest = { actions = null },
            title = { Text(file.name, style = kfDisplay(17)) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    KfLabel("Rename")
                    KfInput(name, { name = it }, "File name", modifier = Modifier.fillMaxWidth())
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        KfBtn("Copy link", iconRes = R.drawable.kf_copy) {
                            clipboard.setText(AnnotatedString(api.baseUrl.trimEnd('/') + "/api/files/" + file.id))
                            notice = "Link copied"
                        }
                        KfBtn("Share link", iconRes = R.drawable.kf_share) {
                            actions = null
                            shareFor = file
                        }
                    }
                    KfBtn("Move to trash", danger = true, iconRes = R.drawable.kf_trash) {
                        actions = null
                        confirmDelete = file.id
                    }
                }
            },
            confirmButton = {
                TextButton(onClick = {
                    val renamed = name.trim()
                    actions = null
                    if (renamed.isNotEmpty() && renamed != file.name) {
                        scope.launch { runCatching { api.rename(file.id, renamed) }; refresh() }
                    }
                }) { Text("Save name") }
            },
            dismissButton = { TextButton(onClick = { actions = null }) { Text("Cancel") } },
        )
    }

    // Share one file from here: the same expiry and optional password the Shares
    // screen and the site ask for, so a link can never be made unprotected by
    // accident on this path.
    shareFor?.let { file ->
        var hours by remember(file.id) { mutableStateOf("0") }
        var password by remember(file.id) { mutableStateOf("") }
        var expiryOpen by remember(file.id) { mutableStateOf(false) }
        var made by remember(file.id) { mutableStateOf<String?>(null) }
        AlertDialog(
            onDismissRequest = { shareFor = null },
            title = { Text("Share link", style = kfDisplay(17)) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    KfLabel("Expires")
                    Box {
                        KfSelect(expiryLabel(hours), width = 180) { expiryOpen = true }
                        DropdownMenu(expanded = expiryOpen, onDismissRequest = { expiryOpen = false }) {
                            for ((value, label) in listOf(
                                "0" to "No expiry", "1" to "1 hour", "24" to "1 day", "168" to "7 days", "720" to "30 days",
                            )) {
                                DropdownMenuItem(text = { Text(label) }, onClick = { expiryOpen = false; hours = value })
                            }
                        }
                    }
                    KfLabel("Password")
                    KfInput(password, { password = it }, "Optional password", modifier = Modifier.fillMaxWidth())
                    made?.let { url -> Text(url, style = kfMono11()) }
                }
            },
            confirmButton = {
                TextButton(onClick = {
                    scope.launch {
                        runCatching {
                            api.createShare(file.id, hours.toIntOrNull()?.takeIf { it > 0 }, password.ifBlank { null })
                        }.onSuccess {
                            made = api.baseUrl.trimEnd('/') + "/s/" + it.slug
                            refresh()
                        }.onFailure {
                            notice = it.message ?: "Could not create the link"
                        }
                    }
                }) { Text("Create link") }
            },
            dismissButton = { TextButton(onClick = { shareFor = null }) { Text("Close") } },
        )
    }

    if (moveOpen) {
        var target by remember { mutableStateOf("/") }
        AlertDialog(
            onDismissRequest = { moveOpen = false },
            title = { Text("Move files", style = kfDisplay(17)) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    KfLabel("Destination folder")
                    KfInput(target, { target = it }, "/photos/2026", modifier = Modifier.fillMaxWidth())
                }
            },
            confirmButton = {
                TextButton(onClick = {
                    val ids = selected.filter { !it.startsWith("folder:") }
                    val destination = target.trim().ifBlank { "/" }
                    moveOpen = false
                    scope.launch {
                        runCatching { api.batch(ids, "move", destination) }
                            .onSuccess {
                                notice = "Moved ${ids.size} file(s)"
                                selected = emptySet()
                                refresh()
                            }
                            .onFailure { notice = it.message ?: "Could not move" }
                    }
                }) { Text("Move") }
            },
            dismissButton = { TextButton(onClick = { moveOpen = false }) { Text("Cancel") } },
        )
    }

    details?.let { file ->
        AlertDialog(
            onDismissRequest = { details = null },
            title = { Text(file.name, style = kfDisplay(17)) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text("Size " + humanSize(file.size), style = kfText())
                    Text("Type " + file.mime, style = kfText())
                    Text("Path " + file.path, style = kfText())
                    Text("Modified " + relativeTime(file.updatedAt), style = kfText())
                }
            },
            confirmButton = {
                TextButton(onClick = {
                    val f = file
                    details = null
                    shareFor = f
                }) { Text("Share link") }
            },
            dismissButton = { TextButton(onClick = { details = null }) { Text("Close") } },
        )
    }

    shareLink?.let { link ->
        AlertDialog(
            onDismissRequest = { shareLink = null },
            title = { Text("Shared link", style = kfDisplay(17)) },
            text = { Text(link, style = kfMono11()) },
            confirmButton = { TextButton(onClick = { shareLink = null }) { Text("Done") } },
        )
    }
}

private fun expiryLabel(hours: String): String = when (hours) {
    "1" -> "1 hour"
    "24" -> "1 day"
    "168" -> "7 days"
    "720" -> "30 days"
    else -> "No expiry"
}

private fun sortLabel(key: String): String = when (key) {
    "size" -> "Size"
    "date" -> "Modified"
    "type" -> "Type"
    else -> "Name"
}

private fun relativeTime(unix: Long): String {
    if (unix <= 0) return ""
    val diff = System.currentTimeMillis() / 1000 - unix
    return when {
        diff < 60 -> "just now"
        diff < 3600 -> "${diff / 60} min ago"
        diff < 86400 -> "${diff / 3600} h ago"
        diff < 86400 * 30 -> "${diff / 86400} d ago"
        else -> java.text.SimpleDateFormat("yyyy-MM-dd", java.util.Locale.getDefault()).format(java.util.Date(unix * 1000))
    }
}

/** Write bytes where the user can find them: Downloads on Q+, the app's own
 *  external Downloads folder below that. */
private fun saveToDownloads(context: android.content.Context, name: String, bytes: ByteArray): String? {
    val safe = name.replace('/', '_')
    return if (android.os.Build.VERSION.SDK_INT >= android.os.Build.VERSION_CODES.Q) {
        val values = android.content.ContentValues().apply {
            put(android.provider.MediaStore.MediaColumns.DISPLAY_NAME, safe)
            put(android.provider.MediaStore.MediaColumns.MIME_TYPE, "application/octet-stream")
            put(android.provider.MediaStore.MediaColumns.RELATIVE_PATH, android.os.Environment.DIRECTORY_DOWNLOADS)
        }
        val uri = context.contentResolver.insert(android.provider.MediaStore.Downloads.EXTERNAL_CONTENT_URI, values) ?: return null
        context.contentResolver.openOutputStream(uri)?.use { it.write(bytes) }
        uri.toString()
    } else {
        val dir = context.getExternalFilesDir(android.os.Environment.DIRECTORY_DOWNLOADS) ?: return null
        val out = java.io.File(dir, safe)
        out.writeBytes(bytes)
        out.absolutePath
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

// Every list screen says what it is when it is empty and offers the one action
// that fills it.
@Composable
private fun EmptyNote(title: String, body: String, actionLabel: String? = null, onAction: (() -> Unit)? = null) {
    val tokens = LocalTokens.current
    Column(Modifier.fillMaxWidth().padding(top = 20.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(title, style = MaterialTheme.typography.bodyMedium)
        Text(body, style = MaterialTheme.typography.bodySmall, color = tokens.muted)
        if (actionLabel != null && onAction != null) {
            Spacer(Modifier.height(8.dp))
            OutlinedButton(onClick = onAction, shape = RoundedCornerShape(tokens.radius.dp)) { Text(actionLabel) }
        }
    }
}

// A name and a mono value on one line, hairline under it: the Ink row for the
// screens that are settings rather than files.
@Composable
private fun InkLine(name: String, value: String) {
    val tokens = LocalTokens.current
    Row(Modifier.fillMaxWidth().height(tokens.rowHeight.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(name, modifier = Modifier.weight(1f))
        Text(value, style = MaterialTheme.typography.labelSmall, color = tokens.muted)
    }
    Divider(color = tokens.line)
}

@Composable
fun TransfersScreen(prefs: Prefs) {
    val tokens = LocalTokens.current
    val lastRun = if (prefs.lastBackedUpMillis == 0L) "No run yet"
    else "Last run " + android.text.format.DateUtils.getRelativeTimeSpanString(prefs.lastBackedUpMillis)
    if (tokens.id == "ink") {
        // Ink reads as a table of facts, not a card.
        Column(Modifier.fillMaxSize().padding(20.dp)) {
            Eyebrow("Backups")
        Text("Backups", style = MaterialTheme.typography.headlineMedium)
            Text(
                "camera backup \u00b7 " + (if (prefs.cameraBackup) "on" else "off"),
                style = MaterialTheme.typography.labelSmall, color = tokens.muted,
                modifier = Modifier.padding(top = 2.dp),
            )
            Row(
                Modifier.fillMaxWidth().padding(top = 14.dp, bottom = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text("SETTING", style = MaterialTheme.typography.labelSmall, color = tokens.muted, modifier = Modifier.weight(1f))
                Text("STATE", style = MaterialTheme.typography.labelSmall, color = tokens.muted)
            }
            Divider(color = tokens.fg, thickness = 1.dp)
            InkLine("Camera backup", if (prefs.cameraBackup) "On" else "Off")
            InkLine("Folder", prefs.cameraFolder)
            InkLine("Last run", lastRun)
            InkLine("Wi-Fi only", if (prefs.wifiOnly) "On" else "Off")
            InkLine("Charging only", if (prefs.chargingOnly) "On" else "Off")
            Text(
                "Uploads run one chunk at a time and resume from the server's state after a lost connection.",
                style = MaterialTheme.typography.bodySmall, color = tokens.muted,
                modifier = Modifier.padding(top = 16.dp),
            )
        }
        return
    }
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
    val ink = tokens.id == "ink"
    val context = LocalContext.current
    val clipboard = LocalClipboardManager.current
    val scope = rememberCoroutineScope()
    var shares by remember { mutableStateOf<List<ShareDto>>(emptyList()) }
    var loaded by remember { mutableStateOf(false) }
    var pickable by remember { mutableStateOf<List<FileDto>>(emptyList()) }
    var newOpen by remember { mutableStateOf(false) }
    var chosen by remember { mutableStateOf<String?>(null) }
    var expiry by remember { mutableStateOf("0") }
    var password by remember { mutableStateOf("") }
    var revoke by remember { mutableStateOf<ShareDto?>(null) }
    var notice by remember { mutableStateOf<String?>(null) }

    suspend fun reload() {
        runCatching { shares = api.shares() }
        loaded = true
    }
    LaunchedEffect(Unit) { reload() }

    fun shareUrl(share: ShareDto): String = api.baseUrl.trimEnd('/') + "/s/" + share.slug

    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(20.dp)) {
        if (!ink) Eyebrow("Sharing")
        Row(verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text("Shares", style = MaterialTheme.typography.headlineMedium)
                Text(
                    "Links anyone can open, with optional expiry and password",
                    style = MaterialTheme.typography.bodySmall, color = tokens.muted,
                )
            }
            Button(
                onClick = {
                    scope.launch {
                        runCatching { api.list("/").files }.onSuccess { list ->
                            pickable = list
                            chosen = list.firstOrNull()?.id
                            newOpen = list.isNotEmpty()
                            if (list.isEmpty()) notice = "Upload a file first"
                        }
                    }
                },
                shape = RoundedCornerShape(tokens.radius.dp),
            ) {
                Icon(painterResource(R.drawable.kf_plus), contentDescription = null, modifier = Modifier.size(14.dp), tint = tokens.accentFg)
                Spacer(Modifier.size(6.dp))
                Text("New link")
            }
        }

        notice?.let {
            Text(it, style = MaterialTheme.typography.bodySmall, color = tokens.muted, modifier = Modifier.padding(top = 8.dp))
        }

        Spacer(Modifier.height(14.dp))

        if (loaded && shares.isEmpty()) {
            Column(Modifier.fillMaxWidth().padding(vertical = 40.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                Text("No share links", style = MaterialTheme.typography.titleMedium)
                Text(
                    "Pick a file and create a link that expires when you say.",
                    style = MaterialTheme.typography.bodySmall, color = tokens.muted,
                )
            }
        }

        for (share in shares) {
            val url = shareUrl(share)
            Row(Modifier.fillMaxWidth().padding(vertical = 10.dp), verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text(share.name.ifBlank { share.slug }, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(url, style = MaterialTheme.typography.labelSmall, color = tokens.muted, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
                IconButton(onClick = {
                    clipboard.setText(AnnotatedString(url))
                    notice = "Link copied"
                }) {
                    Icon(painterResource(R.drawable.kf_copy), contentDescription = "Copy link", tint = tokens.muted, modifier = Modifier.size(16.dp))
                }
                IconButton(onClick = {
                    runCatching {
                        context.startActivity(android.content.Intent(android.content.Intent.ACTION_VIEW, android.net.Uri.parse(url)))
                    }
                }) {
                    Icon(painterResource(R.drawable.kf_chevron), contentDescription = "Open link", tint = tokens.muted, modifier = Modifier.size(16.dp))
                }
                IconButton(onClick = { revoke = share }) {
                    Icon(painterResource(R.drawable.kf_trash), contentDescription = "Revoke link", tint = tokens.muted, modifier = Modifier.size(16.dp))
                }
            }
            Divider(color = tokens.line)
        }
    }

    if (newOpen) {
        AlertDialog(
            onDismissRequest = { newOpen = false },
            title = { Text("New share link") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text("File", style = MaterialTheme.typography.labelSmall, color = tokens.muted)
                    for (file in pickable.take(6)) {
                        Row(
                            Modifier.fillMaxWidth().clickable { chosen = file.id }.padding(vertical = 4.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            RadioButton(selected = chosen == file.id, onClick = { chosen = file.id })
                            Text(file.name, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                    }
                    OutlinedTextField(
                        password, { password = it },
                        label = { Text("Optional password") },
                        singleLine = true,
                        shape = RoundedCornerShape(tokens.radius.dp),
                        modifier = Modifier.fillMaxWidth(),
                    )
                    Text("Expires", style = MaterialTheme.typography.labelSmall, color = tokens.muted)
                    for ((key, label) in listOf("0" to "No expiry", "24" to "1 day", "168" to "7 days", "720" to "30 days")) {
                        Row(
                            Modifier.fillMaxWidth().clickable { expiry = key }.padding(vertical = 4.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            RadioButton(selected = expiry == key, onClick = { expiry = key })
                            Text(label)
                        }
                    }
                }
            },
            confirmButton = {
                TextButton(onClick = {
                    val id = chosen
                    newOpen = false
                    password = ""
                    if (id != null) {
                        scope.launch {
                            runCatching { api.createShare(id, expiry.toIntOrNull()?.takeIf { it > 0 }, password.trim().ifEmpty { null }) }
                                .onSuccess { reload(); notice = "Link created" }
                                .onFailure { notice = "Could not create the link" }
                        }
                    }
                }) { Text("Create") }
            },
            dismissButton = { TextButton(onClick = { newOpen = false }) { Text("Cancel") } },
        )
    }

    revoke?.let { share ->
        AlertDialog(
            onDismissRequest = { revoke = null },
            title = { Text("Revoke link") },
            text = { Text("Anyone holding this link loses access immediately.") },
            confirmButton = {
                TextButton(onClick = {
                    revoke = null
                    scope.launch { runCatching { api.revokeShare(share.id); reload() } }
                }) { Text("Revoke", color = tokens.danger) }
            },
            dismissButton = { TextButton(onClick = { revoke = null }) { Text("Cancel") } },
        )
    }
}

@Composable
fun WebhooksScreen(api: Api) {
    val tokens = LocalTokens.current
    val scope = rememberCoroutineScope()
    var tokensList by remember { mutableStateOf<List<WebhookTokenDto>>(emptyList()) }
    var created by remember { mutableStateOf<String?>(null) }
    var busy by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) { runCatching { tokensList = api.webhookTokens() } }
    Column(Modifier.fillMaxSize().padding(20.dp)) {
        if (tokens.id != "ink") Eyebrow("Automation")
        Text("Webhooks", style = MaterialTheme.typography.headlineMedium)
        Text("Bots upload with a token scoped to one folder.", style = MaterialTheme.typography.bodySmall, color = tokens.muted)
        if (tokensList.isEmpty()) {
            EmptyNote(
                "No tokens yet",
                "Create one and hand the curl to your bot. The token is shown once, when it is made.",
                if (busy) "Creating\u2026" else "New token",
            ) {
                if (!busy) {
                    busy = true
                    scope.launch {
                        try {
                            created = api.createWebhookToken("bot upload", "/bot-uploads")
                            tokensList = api.webhookTokens()
                        } catch (e: Exception) {
                            created = null
                        } finally {
                            busy = false
                        }
                    }
                }
            }
        }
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
        created?.let { secret ->
            AlertDialog(
                onDismissRequest = { created = null },
                title = { Text("Token created") },
                text = { Text("Copy it now, it is not shown again:\n\n" + secret) },
                confirmButton = { TextButton(onClick = { created = null }) { Text("Done") } },
            )
        }
    }
}

@Composable
fun TrashScreen(api: Api) {
    val tokens = LocalTokens.current
    val scope = rememberCoroutineScope()
    var files by remember { mutableStateOf<List<FileDto>>(emptyList()) }
    var retentionDays by remember { mutableStateOf(0) }
    LaunchedEffect(Unit) {
        runCatching {
            val trash = api.trash()
            files = trash.files
            retentionDays = trash.retentionDays
        }
    }
    Column(Modifier.fillMaxSize().padding(20.dp)) {
        if (tokens.id != "ink") Eyebrow("Recovery")
        Text("Trash", style = MaterialTheme.typography.headlineMedium)
        Text(
            if (retentionDays > 0) "Deleted files stay " + retentionDays + " days, then the server clears them."
            else "Deleted files stay here until the server clears them.",
            style = MaterialTheme.typography.bodySmall, color = tokens.muted,
        )
        if (files.isEmpty()) {
            EmptyNote("Trash is empty", "Deleted files land here first, and you can put one back from this screen.")
        }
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
        if (tokens.id != "ink") Eyebrow("System")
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
        // Two destinations the bar does not carry. The site keeps Webhooks here
        // and has no Backups screen at all, so both are rows with their state.
        for ((label, detail, key) in listOf(
            Triple("Webhooks", "Tokens for bot uploads, and the events they send", "webhooks"),
            Triple("Backups", "Camera backup, and uploads that resume", "backups"),
        )) {
            TextButton(onClick = { onOpen(key) }, modifier = Modifier.fillMaxWidth()) {
                Column(Modifier.weight(1f)) {
                    Text(label, style = MaterialTheme.typography.bodyMedium)
                    Text(detail, style = MaterialTheme.typography.bodySmall, color = tokens.muted)
                }
                Text("Open", color = tokens.muted)
            }
        }
        SectionTitle("Backups")
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text("Camera backup", Modifier.weight(1f))
            Switch(checked = prefs.cameraBackup, onCheckedChange = { prefs.cameraBackup = it; onChanged() })
        }
        OutlinedButton(onClick = onBackupNow, shape = RoundedCornerShape(tokens.radius.dp), modifier = Modifier.fillMaxWidth()) {
            Text("Back up now")
        }
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text("Wi-Fi only", Modifier.weight(1f))
            Switch(checked = prefs.wifiOnly, onCheckedChange = { prefs.wifiOnly = it; onChanged() })
        }
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text("Charging only", Modifier.weight(1f))
            Switch(checked = prefs.chargingOnly, onCheckedChange = { prefs.chargingOnly = it; onChanged() })
        }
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
