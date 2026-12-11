package com.kokofiles.app.ui

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Folder
import androidx.compose.material.icons.filled.List
import androidx.compose.material.icons.filled.Refresh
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
import kotlinx.coroutines.launch
import java.io.File

private enum class Tab(val label: String) { Files("Files"), Transfers("Transfers"), Links("Links"), Settings("Settings") }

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
        Scaffold(
            snackbarHost = { SnackbarHost(snackbar) },
            bottomBar = {
                if (paired) {
                    NavigationBar {
                        NavigationBarItem(tab == Tab.Files, { tab = Tab.Files }, { Icon(Icons.Filled.Folder, null) }, label = { Text(Tab.Files.label) })
                        NavigationBarItem(tab == Tab.Transfers, { tab = Tab.Transfers }, { Icon(Icons.Filled.List, null) }, label = { Text(Tab.Transfers.label) })
                        NavigationBarItem(tab == Tab.Links, { tab = Tab.Links }, { Icon(Icons.Filled.Refresh, null) }, label = { Text(Tab.Links.label) })
                        NavigationBarItem(tab == Tab.Settings, { tab = Tab.Settings }, { Icon(Icons.Filled.Settings, null) }, label = { Text(Tab.Settings.label) })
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
                    Tab.Links -> SharesScreen(api)
                    Tab.Settings -> SettingsScreen(
                        prefs = prefs,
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
