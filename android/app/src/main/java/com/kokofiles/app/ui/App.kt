package com.kokofiles.app.ui

import android.net.Uri
import android.util.Log
import androidx.activity.compose.BackHandler
import androidx.compose.animation.togetherWith
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.ui.Alignment
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.heightIn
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
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarResult
import androidx.compose.material3.SnackbarHostState
import androidx.compose.ui.res.painterResource
import androidx.compose.material3.Text
import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.LocalContext
import com.kokofiles.app.ShareIntake
import com.kokofiles.app.UploadPhase
import com.kokofiles.app.UploadQueue
import com.kokofiles.app.Uploads
import com.kokofiles.app.data.Api
import com.kokofiles.app.data.FileDto
import com.kokofiles.app.data.reason
import com.kokofiles.app.data.Prefs
import com.kokofiles.app.work.CameraBackupWorker
import com.kokofiles.app.ui.theme.KFilesTheme
import com.kokofiles.app.ui.theme.LocalTokens
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.flow.collect
import kotlinx.coroutines.launch
import java.io.File
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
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
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.kokofiles.app.R
import com.kokofiles.app.ui.theme.KFilesTokens
import com.kokofiles.app.data.DesignsDto
import com.kokofiles.app.ui.theme.designsFromJson
import kotlinx.serialization.json.Json

/** The payload is cached as the server sent it, so the phone can parse it offline. */
private val appJson = Json { ignoreUnknownKeys = true }

// The bar is the site's bar: flat destinations, no indicator background, in the
// site's order. Backups is the one destination the site does not have at all - its
// backup is a download button inside Settings - so the app reaches Backups from
// Settings. scripts/nav-parity.py reads this list and the site's and refuses when
// they differ, because this comment said the site kept Webhooks behind Settings
// while the site's bar had it, and nothing noticed for months.
private enum class Tab(@StringRes val labelRes: Int) {
    Files(R.string.tab_files),
    Shares(R.string.tab_shares),
    Connect(R.string.tab_connect),
    Trash(R.string.tab_trash),
    Settings(R.string.tab_settings),
    Webhooks(R.string.tab_webhooks),
    Backups(R.string.tab_backups),
}

/** The bar's glyphs are the web client's own icon paths, ported as vector
 *  drawables from web/src/ui.ts, so the two clients draw the same shape. */
enum class NavGlyph(val res: Int) {
    Files(R.drawable.kf_files),
    Shares(R.drawable.kf_share),
    Connect(R.drawable.kf_phone),
    Trash(R.drawable.kf_trash),
    Webhooks(R.drawable.kf_webhook),
    Settings(R.drawable.kf_settings),
}

@Composable
private fun NavGlyphIcon(glyph: NavGlyph, tint: Color, modifier: Modifier = Modifier) {
    Icon(painterResource(glyph.res), contentDescription = null, tint = tint, modifier = modifier.size(22.dp))
}

/** A flat bar: the site's hairline above it, five items, ink for the one you are on. */
@Composable
private fun FlatNavBar(
    items: List<Triple<Tab, NavGlyph, String>>,
    current: Tab,
    tokens: KFilesTokens,
    onPick: (Tab) -> Unit,
) {
    // The word under a nav icon is support, not the destination: the icon and the
    // accessibility label both carry the name. Capping how far it grows is what keeps
    // "Connect" and "Settings" whole at 200% text, where an uncapped 20sp label had room
    // for "Conne…" and "Settin…" and nothing else. Every other word on the screen still
    // follows the person's text scale.
    val density = androidx.compose.ui.platform.LocalDensity.current
    // How far a label may grow depends on how many labels there are: the cap exists to keep
    // a word whole on one line, and a sixth destination takes a sixth of the width instead
    // of a fifth. At 360dp that is 56dp a label after padding, and "Webhooks" at 1.3x is
    // about 60dp, so six items cap at 1.15x where five capped at 1.3x.
    val labelScale = density.fontScale.coerceAtMost(if (items.size >= 6) 1.15f else 1.3f)
    val labelSize = (10f * labelScale / density.fontScale).sp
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
                    Modifier.weight(1f).clickable { onPick(target) }
                        .heightIn(min = 48.dp)
                        .padding(vertical = 6.dp, horizontal = 2.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    NavGlyphIcon(glyph, tint)
                    Text(
                        label,
                        // One line, always. These five labels broke mid-word at 200%
                        // ("Conne/ct", "Setting/s") before anything capped them; the cap
                        // above is what makes one line fit.
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        textAlign = TextAlign.Center,
                        style = TextStyle(
                            fontFamily = tokens.ui, fontSize = labelSize, letterSpacing = 0.2.sp,
                            fontWeight = if (active) FontWeight.Medium else FontWeight.Normal, color = tint,
                        ),
                        // The full word goes to a screen reader even when the cap had to
                        // shorten what is drawn, and any clipping is reported to the run.
                        modifier = Modifier.semantics { contentDescription = label },
                        onTextLayout = kfOverflowReporter(label),
                    )
                }
            }
        }
    }
}

/** The same destinations as a column, for a window with a side to put them on. */
@Composable
private fun FlatNavRail(
    items: List<Triple<Tab, NavGlyph, String>>,
    current: Tab,
    tokens: KFilesTokens,
    onPick: (Tab) -> Unit,
    maxWidth: Dp,
) {
    // A rail has a column and a wide window has room beside it, so its labels grow with the
    // person's text scale instead of being cut: at 200% text a fixed 88dp rail had room for
    // "Webh…", "Conne…" and "Settin…" and nothing else, which is a destination nobody can
    // read. The width is measured from the widest label in the style the labels are drawn in,
    // so a label is ellipsised only when keeping it whole would take more than a third of the
    // window. The bar below cannot do this - it divides the width it has - which is why the
    // bar caps how far its labels grow instead.
    val density = LocalDensity.current
    val measurer = rememberTextMeasurer()
    val labelsKey = items.joinToString("|") { it.third }
    val railWidth = remember(labelsKey, tokens.ui, density.fontScale, maxWidth) {
        val style = TextStyle(
            fontFamily = tokens.ui, fontSize = 10.sp, letterSpacing = 0.2.sp,
            fontWeight = FontWeight.Medium,
        )
        val widest = items.maxOf {
            measurer.measure(AnnotatedString(it.third), style, maxLines = 1).size.width
        }
        val room = minOf(maxWidth / 3, 220.dp).coerceAtLeast(88.dp)
        with(density) { (widest.toDp() + 20.dp).coerceIn(88.dp, room) }
    }
    Row(Modifier.fillMaxHeight()) {
        Column(Modifier.width(railWidth).fillMaxHeight().background(tokens.bg)) {
            for ((target, glyph, label) in items) {
                val active = current == target
                val tint = if (active) tokens.fg else tokens.muted
                Column(
                    Modifier.fillMaxWidth().heightIn(min = 56.dp).clickable { onPick(target) }
                        .padding(vertical = 8.dp, horizontal = 4.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    NavGlyphIcon(glyph, tint)
                    Text(
                        label,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        textAlign = TextAlign.Center,
                        style = TextStyle(
                            fontFamily = tokens.ui, fontSize = 10.sp, letterSpacing = 0.2.sp,
                            fontWeight = if (active) FontWeight.Medium else FontWeight.Normal, color = tint,
                        ),
                    )
                }
            }
        }
        Box(Modifier.width(1.dp).fillMaxHeight().background(tokens.line))
    }
}

@Composable
fun KFilesRoot(prefs: Prefs) {
    var design by remember { mutableStateOf(prefs.design) }
    var theme by remember { mutableStateOf(prefs.theme) }
    var density by remember { mutableStateOf(prefs.density) }
    var scale by remember { mutableStateOf(prefs.scale) }
    var accent by remember { mutableStateOf(prefs.accent) }
    val motion = motionEnabled(prefs.reducedMotion)
    var paired by remember { mutableStateOf(prefs.token != null && prefs.serverUrl.isNotBlank()) }
    // The tab survives rotation: losing the screen you were on reads as a restart.
    var tab by rememberSaveable { mutableStateOf(Tab.Files) }
    // The file being looked at. It lives up here because the viewer has to be drawn above
    // the tab bar and in this window: a full-screen dialog draws its own decor behind the
    // system bars, which is what put a grey band over the status bar and another over the
    // navigation bar in runs 52226604863 and 52241437337.
    var viewing by remember { mutableStateOf<FileDto?>(null) }
    val snackbar = remember { SnackbarHostState() }
    val scope = rememberCoroutineScope()
    val context = LocalContext.current
    // An upload ends out of sight of the person who started it, in a snackbar they may
    // not be looking at. The tick is what tells a pocket that the bytes arrived.
    val haptics = LocalHapticFeedback.current
    // The unfinished uploads, on disk. Read once and re-enqueued below, so a restart
    // picks up what the drop zone promised it would.
    val uploadQueue = remember { com.kokofiles.app.UploadQueue(context) }
    val api = remember(paired, prefs.serverUrl, prefs.token) { Api(prefs.serverUrl, prefs.token) }
    // Read here, above the callbacks that use them: a snackbar's text is a composable
    // read, and the picker's result and the share intent are not composable context.
    val couldNotReadFile = stringResource(R.string.could_not_read_file)
    val couldNotUploadShared = stringResource(R.string.could_not_upload_shared)
    val undoLabel = stringResource(R.string.undo)
    val queuedMessage = stringResource(R.string.camera_backup_queued)

    val picker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri: Uri? ->
        if (uri != null) {
            // The last path segment of a document URI is "msf:1000000028", not a
            // filename: a picked file was stored on the server under that string, and
            // the transfer row and the snackbar said it too. The display name is what
            // the picker showed the person, so it is what the row, the snackbar and the
            // server get.
            val name = displayName(context, uri)
            val cache = File(uploadQueue.inbox(), name)
            scope.launch {
                // Copying out of the picker's stream is disk work, so it happens in the
                // coroutine; the transfer row takes over from the moment the bytes start
                // moving and reports what the server has acknowledged.
                val copied = runCatching {
                    context.contentResolver.openInputStream(uri)?.use { input ->
                        cache.outputStream().use { input.copyTo(it) }
                    }
                    cache.length()
                }
                if (copied.isFailure) {
                    snackbar.showSnackbar(couldNotReadFile.format(reason(copied.exceptionOrNull() ?: IllegalStateException())))
                    return@launch
                }
                uploadQueue.add(UploadQueue.Entry(cache.name, cache.absolutePath, "/", cache.length()))
                Uploads.start(scope, api, cache, "/") { uploaded ->
                    // The row already said "uploaded"; the snackbar is the app's own
                    // channel for it, and showSnackbar suspends, so it is launched.
                    haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                    uploadQueue.remove(cache.name)
                    scope.launch { snackbar.showSnackbar("Uploaded $uploaded") }
                    cache.delete()
                }
            }
        }
    }

    // A paused upload continues when a network comes back, without the person having to
    // watch the screen for it. The callback is registered only while something is paused.
    //
    // "Back" means validated, not merely connected: a captive portal or a wifi that
    // associates with no route would otherwise fire a resume that fails, land back on
    // Paused, and flicker between two states forever. Each network return gets one
    // attempt, and a failed attempt leaves the row paused for the button or the next
    // change rather than retrying in a loop.
    val connectivity = context.getSystemService(android.content.Context.CONNECTIVITY_SERVICE)
        as? android.net.ConnectivityManager
    val paused = Uploads.tasks.collectAsState().value.any { it.phase == UploadPhase.Paused }
    DisposableEffect(connectivity, paused) {
        if (connectivity == null || !paused) return@DisposableEffect onDispose {}
        val tried = mutableSetOf<android.net.Network>()
        val callback = object : android.net.ConnectivityManager.NetworkCallback() {
            override fun onAvailable(network: android.net.Network) {
                if (!tried.add(network)) return
                Uploads.tasks.value
                    .filter { it.phase == UploadPhase.Paused }
                    .forEach { Uploads.resume(it.id) }
            }
            // The same network coming back later is a new return, and earns a new try.
            override fun onLost(network: android.net.Network) {
                tried.remove(network)
            }
        }
        val request = android.net.NetworkRequest.Builder()
            .addCapability(android.net.NetworkCapabilities.NET_CAPABILITY_INTERNET)
            .addCapability(android.net.NetworkCapabilities.NET_CAPABILITY_VALIDATED)
            .build()
        runCatching { connectivity.registerNetworkCallback(request, callback) }
        onDispose { runCatching { connectivity.unregisterNetworkCallback(callback) } }
    }

    // The queue the last process left behind. A file that is still there is re-enqueued
    // and the server is asked what it already holds, which is the resume the drop zone
    // promises; a task whose bytes are gone is dropped rather than retried forever.
    LaunchedEffect(paired) {
        if (!paired) return@LaunchedEffect
        for (entry in uploadQueue.all()) {
            val file = File(entry.path)
            if (!file.exists()) {
                uploadQueue.remove(entry.name)
                continue
            }
            // A share intake can already be sending this exact file. Starting a second
            // upload of the same bytes put two rows in the list and two writers on one
            // upload; the server tolerates that now, but a person should not see it.
            if (Uploads.tasks.value.any { it.name == entry.name && it.phase == UploadPhase.Running }) continue
            Uploads.start(scope, api, file, entry.remotePath) { uploaded ->
                uploadQueue.remove(entry.name)
                file.delete()
                scope.launch { snackbar.showSnackbar("Uploaded $uploaded") }
            }
        }
    }

    // Files shared in from another app upload to the root folder and the app opens
    // on Files, so the result is visible rather than silent.
    //
    // The effect collects the queue instead of being keyed on it. Keyed on it, taking
    // the URIs changed the key, Compose cancelled this coroutine and the upload died
    // with "The coroutine scope left the composition" half way through. The log of
    // that run is the reason this comment exists.
    LaunchedEffect(paired) {
        if (!paired) return@LaunchedEffect
        ShareIntake.pending.collect { queued ->
        if (queued.isEmpty()) return@collect
        val uris = ShareIntake.take()
        for (uri in uris) {
            try {
                val name = displayName(context, uri)
                val cache = File(uploadQueue.inbox(), name)
                context.contentResolver.openInputStream(uri)?.use { input -> cache.outputStream().use { input.copyTo(it) } }
                Log.i("KFiles", "shared upload: $name (${cache.length()} bytes) to /")
                uploadQueue.add(UploadQueue.Entry(cache.name, cache.absolutePath, "/", cache.length()))
                Uploads.start(scope, api, cache, "/") { uploaded ->
                    cache.delete()
                    uploadQueue.remove(cache.name)
                    haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                    Log.i("KFiles", "shared upload done: $uploaded")
                    scope.launch { snackbar.showSnackbar("Uploaded $uploaded to /") }
                }
            } catch (e: Exception) {
                // The snackbar is the only trace a user sees; the log is what a test
                // or a bug report can read when the snackbar has gone.
                Log.e("KFiles", "shared upload failed for $uri: ${e.message}", e)
                snackbar.showSnackbar(couldNotUploadShared.format(reason(e)))
            }
        }
        if (uris.isNotEmpty()) tab = Tab.Files
        }
    }

    // The designs are the server's, fetched once and kept: the phone wears the same
    // tokens as the site, and a phone that is offline keeps the last payload it saw.
    val designs = remember(prefs.designsCache) { designsFromJson(prefs.designsCache) }
    LaunchedEffect(prefs.serverUrl, prefs.token) {
        if (prefs.token != null) {
            runCatching {
                val payload = Api(prefs.serverUrl, prefs.token).designJson()
                prefs.designsCache = appJson.encodeToString(DesignsDto.serializer(), payload)
            }
        }
    }

    KFilesTheme(design = design, theme = theme, density = density, scale = scale, accent = accent, designs = designs) {
        val tokens = LocalTokens.current
        // The window you have, measured where the layout happens. LocalConfiguration
        // said 360dp in a 1280x720 window on the device, so the rail never appeared.
        BoxWithConstraints(Modifier.fillMaxSize()) {
        val wide = maxWidth >= 600.dp
        // Read here: BoxWithConstraintsScope is a layout scope marker, so its maxWidth cannot
        // be named from inside the Row below - the compiler refuses it, which is how the first
        // attempt at this failed to build.
        val windowWidth = maxWidth
        // Back follows the bar, not a fixed destination: a primary tab returns to Files,
        // which is where the app opens, and Backups - the one destination reached from
        // Settings - returns there. Back used to send every one of them to Settings.
        BackHandler(enabled = paired && tab != Tab.Files) {
            tab = if (tab == Tab.Backups) Tab.Settings else Tab.Files
        }
        // Back closes the viewer before it leaves the screen it was opened from.
        BackHandler(enabled = viewing != null) { viewing = null }
        // The label is read once, from the enum, so the bar and any other place that
        // names a destination cannot drift apart.
        val items = listOf(
            Triple(Tab.Files, NavGlyph.Files, stringResource(Tab.Files.labelRes)),
            Triple(Tab.Shares, NavGlyph.Shares, stringResource(Tab.Shares.labelRes)),
            Triple(Tab.Webhooks, NavGlyph.Webhooks, stringResource(Tab.Webhooks.labelRes)),
            Triple(Tab.Connect, NavGlyph.Connect, stringResource(Tab.Connect.labelRes)),
            Triple(Tab.Trash, NavGlyph.Trash, stringResource(Tab.Trash.labelRes)),
            Triple(Tab.Settings, NavGlyph.Settings, stringResource(Tab.Settings.labelRes)),
        )
        // The destinations move to the side when the window is wide enough to have
        // a side. At 1280x720 the bar across the bottom left room for exactly one row of
        // files, which is worse than the phone.
        Scaffold(
            snackbarHost = { SnackbarHost(snackbar) },
            bottomBar = {
                if (paired && !wide) {
                    FlatNavBar(items = items, current = tab, tokens = tokens, onPick = { tab = it })
                }
            },
        ) { padding ->
            Row(Modifier.fillMaxSize().padding(padding), horizontalArrangement = Arrangement.Center) {
            if (paired && wide) {
                FlatNavRail(
                    items = items, current = tab, tokens = tokens, onPick = { tab = it },
                    maxWidth = windowWidth,
                )
            }
            Column(Modifier.widthIn(max = 600.dp).fillMaxHeight()) {
                if (!paired) {
                    ConnectScreen(prefs) { paired = true }
                } else androidx.compose.animation.AnimatedContent(
                    targetState = tab,
                    transitionSpec = {
                        if (motion) {
                            // The bar is a line of destinations, so a move along it is
                            // horizontal: to a later tab enters from the right, to an
                            // earlier one from the left. Every tab used to rise from below
                            // whichever way the person moved.
                            val forward = targetState.ordinal > initialState.ordinal
                            val shift = if (forward) 1 else -1
                            (
                                androidx.compose.animation.fadeIn(
                                    androidx.compose.animation.core.tween(KfMotion.EnterMs),
                                ) + androidx.compose.animation.slideInHorizontally(
                                    animationSpec = androidx.compose.animation.core.tween(KfMotion.EnterMs),
                                ) { full -> shift * full / 12 }
                                ).togetherWith(
                                androidx.compose.animation.fadeOut(
                                    androidx.compose.animation.core.tween(KfMotion.ExitMs),
                                ),
                            )
                        } else {
                            androidx.compose.animation.EnterTransition.None.togetherWith(
                                androidx.compose.animation.ExitTransition.None,
                            )
                        }
                    },
                    label = "screen",
                ) { current -> when (current) {
                    Tab.Files -> FilesScreen(
                        api, prefs,
                        wide = wide,
                        onOpenFile = { viewing = it },
                        onPickUpload = { picker.launch(arrayOf("*/*")) },
                        uploadLabel = stringResource(R.string.upload),
                        onMessage = { message -> scope.launch { snackbar.showSnackbar(message) } },
                        // Moving a file to the trash is reversible on the server, so it
                        // says so where the person is looking instead of asking first.
                        onUndoable = { message, undo ->
                            scope.launch {
                                val result = snackbar.showSnackbar(
                                    message,
                                    actionLabel = undoLabel,
                                    duration = SnackbarDuration.Short,
                                )
                                if (result == SnackbarResult.ActionPerformed) undo()
                            }
                        },
                    )
                    Tab.Backups -> TransfersScreen(prefs) { message -> scope.launch { snackbar.showSnackbar(message) } }
                    Tab.Shares -> SharesScreen(api)
                    Tab.Webhooks -> WebhooksScreen(api)
                    Tab.Trash -> TrashScreen(api)
                    Tab.Connect -> ConnectScreen(prefs) { paired = true }
                    Tab.Settings -> SettingsScreen(
                        prefs = prefs,
                        onOpen = { name ->
                            // Backups is the only screen Settings opens; Webhooks left for
                            // the bar, so a "webhooks" name here would be a dead route.
                            tab = if (name == "backups") Tab.Backups else Tab.Settings
                        },
                        onChanged = { design = prefs.design; theme = prefs.theme; density = prefs.density; scale = prefs.scale; accent = prefs.accent },
                        onSignOut = { prefs.clear(); paired = false },
                        onBackupNow = {
                            CameraBackupWorker.enqueueNow(context, prefs)
                            scope.launch { snackbar.showSnackbar(queuedMessage) }
                        },
                    )
                }
                }
            }
            }
        }
        // Outside the Scaffold on purpose: the content area ends where the tab bar starts,
        // and a viewer inside it left the bar visible under a full-screen picture. Here it
        // is a child of this window, drawn over the whole of it, and still not a dialog.
        viewing?.let { file ->
            FilePreview(file, api, prefs) { viewing = null }
        }
        }
    }
}

/** The name the sharing app gives the file, which a content:// URI does not carry. */
private fun displayName(context: android.content.Context, uri: Uri): String {
    runCatching {
        context.contentResolver.query(uri, null, null, null, null)?.use { cursor ->
            val index = cursor.getColumnIndex(android.provider.OpenableColumns.DISPLAY_NAME)
            if (index >= 0 && cursor.moveToFirst()) {
                val name = cursor.getString(index)
                if (!name.isNullOrBlank()) return name
            }
        }
    }
    // A content URI that ends in a slash gives an empty last segment, and File(dir, "")
    // is the directory itself: the upload then failed trying to read a folder, and the
    // row showed that folder's path.
    val last = uri.lastPathSegment?.substringAfterLast('/')?.takeIf { it.isNotBlank() }
    return last ?: "shared-upload.bin"
}
