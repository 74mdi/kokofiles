package com.kokofiles.app.ui

import android.net.Uri
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.ui.Alignment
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
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.material3.Divider
import androidx.compose.material3.Text
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.kokofiles.app.ui.theme.KFilesTokens

// The bar is the site's bar: five flat destinations, no indicator background.
// Webhooks and Backups are not in it: the site keeps Webhooks behind Settings
// and has no Backups screen at all, so the app reaches both from Settings.
private enum class Tab(val label: String) {
    Files("Files"), Shares("Shares"), Connect("Connect"), Trash("Trash"), Settings("Settings"),
    Webhooks("Webhooks"), Backups("Backups"),
}

/** The glyphs the bar draws. Drawn rather than imported: the icon set this app
 *  depends on has no outlined style, and an outline is what the site uses. */
enum class NavGlyph { Files, Shares, Connect, Trash, Settings }

@Composable
private fun NavGlyphIcon(glyph: NavGlyph, tint: Color, modifier: Modifier = Modifier) {
    Canvas(modifier.size(22.dp)) {
        val w = size.width
        val h = size.height
        val stroke = Stroke(width = w * 0.085f, cap = StrokeCap.Round, join = StrokeJoin.Round)
        when (glyph) {
            NavGlyph.Files -> {
                val path = Path().apply {
                    moveTo(w * 0.10f, h * 0.80f)
                    lineTo(w * 0.10f, h * 0.24f)
                    lineTo(w * 0.42f, h * 0.24f)
                    lineTo(w * 0.52f, h * 0.38f)
                    lineTo(w * 0.90f, h * 0.38f)
                    lineTo(w * 0.90f, h * 0.80f)
                    close()
                }
                drawPath(path, color = tint, style = stroke)
            }
            NavGlyph.Shares -> {
                val r = w * 0.11f
                drawCircle(color = tint, radius = r, center = Offset(w * 0.28f, h * 0.30f), style = stroke)
                drawCircle(color = tint, radius = r, center = Offset(w * 0.72f, h * 0.22f), style = stroke)
                drawCircle(color = tint, radius = r, center = Offset(w * 0.28f, h * 0.74f), style = stroke)
                drawLine(tint, Offset(w * 0.38f, h * 0.28f), Offset(w * 0.62f, h * 0.24f), strokeWidth = stroke.width, cap = StrokeCap.Round)
                drawLine(tint, Offset(w * 0.36f, h * 0.40f), Offset(w * 0.36f, h * 0.64f), strokeWidth = stroke.width, cap = StrokeCap.Round)
            }
            NavGlyph.Connect -> {
                drawRoundRect(
                    color = tint, topLeft = Offset(w * 0.30f, h * 0.10f),
                    size = Size(w * 0.40f, h * 0.80f),
                    cornerRadius = CornerRadius(w * 0.10f, w * 0.10f), style = stroke,
                )
                drawLine(tint, Offset(w * 0.44f, h * 0.80f), Offset(w * 0.56f, h * 0.80f), strokeWidth = stroke.width, cap = StrokeCap.Round)
            }
            NavGlyph.Trash -> {
                drawLine(tint, Offset(w * 0.16f, h * 0.28f), Offset(w * 0.84f, h * 0.28f), strokeWidth = stroke.width, cap = StrokeCap.Round)
                drawLine(tint, Offset(w * 0.40f, h * 0.28f), Offset(w * 0.42f, h * 0.16f), strokeWidth = stroke.width, cap = StrokeCap.Round)
                drawLine(tint, Offset(w * 0.60f, h * 0.28f), Offset(w * 0.58f, h * 0.16f), strokeWidth = stroke.width, cap = StrokeCap.Round)
                drawLine(tint, Offset(w * 0.24f, h * 0.28f), Offset(w * 0.30f, h * 0.86f), strokeWidth = stroke.width, cap = StrokeCap.Round)
                drawLine(tint, Offset(w * 0.76f, h * 0.28f), Offset(w * 0.70f, h * 0.86f), strokeWidth = stroke.width, cap = StrokeCap.Round)
                drawLine(tint, Offset(w * 0.30f, h * 0.86f), Offset(w * 0.70f, h * 0.86f), strokeWidth = stroke.width, cap = StrokeCap.Round)
            }
            NavGlyph.Settings -> {
                drawCircle(color = tint, radius = w * 0.16f, center = Offset(w * 0.5f, h * 0.5f), style = stroke)
                drawCircle(color = tint, radius = w * 0.34f, center = Offset(w * 0.5f, h * 0.5f), style = stroke)
            }
        }
    }
}

/** A flat bar: the site's hairline above it, five items, ink for the one you are on. */
@Composable
private fun FlatNavBar(
    items: List<Triple<Tab, NavGlyph, String>>,
    current: Tab,
    tokens: KFilesTokens,
    onPick: (Tab) -> Unit,
) {
    Column(Modifier.fillMaxWidth().background(tokens.bg)) {
        Divider(color = tokens.line, thickness = 1.dp)
        Row(
            Modifier.fillMaxWidth().navigationBarsPadding().padding(vertical = 6.dp),
            horizontalArrangement = Arrangement.SpaceEvenly,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            for ((target, glyph, label) in items) {
                val active = current == target
                val tint = if (active) tokens.fg else tokens.muted
                Column(
                    Modifier.weight(1f).clickable { onPick(target) }.padding(vertical = 6.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    NavGlyphIcon(glyph, tint)
                    Text(
                        label,
                        style = TextStyle(
                            fontFamily = tokens.ui, fontSize = 10.sp, letterSpacing = 0.2.sp,
                            fontWeight = if (active) FontWeight.Medium else FontWeight.Normal, color = tint,
                        ),
                    )
                }
            }
        }
    }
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
                    FlatNavBar(
                        items = listOf(
                            Triple(Tab.Files, NavGlyph.Files, "Files"),
                            Triple(Tab.Shares, NavGlyph.Shares, "Shares"),
                            Triple(Tab.Connect, NavGlyph.Connect, "Connect"),
                            Triple(Tab.Trash, NavGlyph.Trash, "Trash"),
                            Triple(Tab.Settings, NavGlyph.Settings, "Settings"),
                        ),
                        current = tab,
                        tokens = tokens,
                        onPick = { tab = it },
                    )
                }
            },
        ) { padding ->
            Column(Modifier.fillMaxSize().padding(padding)) {
                if (!paired) {
                    ConnectScreen(prefs) { paired = true }
                } else when (tab) {
                    Tab.Files -> FilesScreen(api, prefs, onPickUpload = { picker.launch(arrayOf("*/*")) }, uploadLabel = "Upload")
                    Tab.Backups -> TransfersScreen(prefs)
                    Tab.Shares -> SharesScreen(api)
                    Tab.Webhooks -> WebhooksScreen(api)
                    Tab.Trash -> TrashScreen(api)
                    Tab.Connect -> ConnectScreen(prefs) { paired = true }
                    Tab.Settings -> SettingsScreen(
                        prefs = prefs,
                        onOpen = { name ->
                            tab = when (name) {
                                "webhooks" -> Tab.Webhooks
                                "backups" -> Tab.Backups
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
