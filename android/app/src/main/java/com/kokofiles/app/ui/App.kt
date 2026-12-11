package com.kokofiles.app.ui

import android.net.Uri
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.List
import androidx.compose.material.icons.filled.Share
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import com.kokofiles.app.data.Api
import com.kokofiles.app.data.Prefs
import com.kokofiles.app.work.CameraBackupWorker
import com.kokofiles.app.ui.theme.KFilesTheme
import com.kokofiles.app.ui.theme.LocalTokens
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import java.io.File

// The bar carries the four places you use all the time. Webhooks, Trash and
// Connect phone open from Settings, which is where a phone user looks for them.
private enum class Tab(val label: String) {
    Files("Files"), Shares("Shares"), Transfers("Backups"), Settings("Settings"),
    Webhooks("Webhooks"), Trash("Trash"), Connect("Connect"),
}

@Composable
fun KFilesRoot(prefs: Prefs) {
    var design by remember { mutableStateOf(prefs.design) }
    var theme by remember { mutableStateOf(prefs.theme) }
    var paired by remember { mutableStateOf(prefs.token != null && prefs.serverUrl.isNotBlank()) }
    var tab by remember { mutableStateOf(Tab.Files) }
    val snackbar = remember { SnackbarHostState() }
    val scope = rememberCoroutineScope()
    val context = LocalContext.current
    val api = remember(paired, prefs.serverUrl, prefs.token) { Api(prefs.serverUrl, prefs.token) }

    val picker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri: Uri? ->
        if (uri != null) {
            scope.launch {
                try {
                    val name = uri.lastPathSegment?.substringAfterLast('/') ?: "upload.bin"
                    val cache = File(context.cacheDir, name)
                    context.contentResolver.openInputStream(uri)?.use { input -> cache.outputStream().use { input.copyTo(it) } }
                    api.uploadFile(cache, "/") { }
                    snackbar.showSnackbar("Uploaded $name")
                    cache.delete()
                } catch (e: Exception) {
                    snackbar.showSnackbar(e.message ?: "Upload failed")
                }
            }
        }
    }

    KFilesTheme(design = design, theme = theme) {
        val tokens = LocalTokens.current
        // The screens behind Settings > More are destinations, not the bottom of
        // the app: system back returns to Settings instead of closing the app.
        BackHandler(enabled = paired && (tab == Tab.Webhooks || tab == Tab.Trash || tab == Tab.Connect)) {
            tab = Tab.Settings
        }
        Scaffold(
            snackbarHost = { SnackbarHost(snackbar) },
            bottomBar = {
                if (paired) {
                    NavigationBar(containerColor = tokens.bg, tonalElevation = 0.dp) {
                        val bar = listOf(
                            Triple(Tab.Files, Icons.Filled.Home, "Files"),
                            Triple(Tab.Shares, Icons.Filled.Share, "Shares"),
                            Triple(Tab.Transfers, Icons.Filled.List, "Backups"),
                            Triple(Tab.Settings, Icons.Filled.Settings, "Settings"),
                        )
                        for ((target, glyph, label) in bar) {
                            NavigationBarItem(
                                selected = tab == target,
                                onClick = { tab = target },
                                icon = { Icon(glyph, null) },
                                label = { Text(label) },
                                colors = NavigationBarItemDefaults.colors(
                                    selectedIconColor = tokens.fg,
                                    selectedTextColor = tokens.fg,
                                    indicatorColor = tokens.surface2,
                                    unselectedIconColor = tokens.muted,
                                    unselectedTextColor = tokens.muted,
                                ),
                            )
                        }
                    }
                }
            },
        ) { padding ->
            Column(Modifier.fillMaxSize().padding(padding)) {
                if (!paired) {
                    ConnectScreen(prefs) { paired = true }
                } else when (tab) {
                    Tab.Files -> FilesScreen(api, prefs, onPickUpload = { picker.launch(arrayOf("*/*")) }, uploadLabel = "Upload")
                    Tab.Transfers -> TransfersScreen(prefs)
                    Tab.Shares -> SharesScreen(api)
                    Tab.Webhooks -> WebhooksScreen(api)
                    Tab.Trash -> TrashScreen(api)
                    Tab.Connect -> ConnectScreen(prefs) { paired = true }
                    Tab.Settings -> SettingsScreen(
                        prefs = prefs,
                        onOpen = { name ->
                            tab = when (name) {
                                "webhooks" -> Tab.Webhooks
                                "trash" -> Tab.Trash
                                "connect" -> Tab.Connect
                                else -> Tab.Settings
                            }
                        },
                        onChanged = { design = prefs.design; theme = prefs.theme },
                        onSignOut = { prefs.clear(); paired = false },
                        onBackupNow = {
                            CameraBackupWorker.enqueueNow(context)
                            scope.launch { snackbar.showSnackbar("Camera backup queued") }
                        },
                    )
                }
            }
        }
    }
}
