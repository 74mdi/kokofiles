package com.kokofiles.app.ui

import android.util.Log
import androidx.activity.compose.BackHandler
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
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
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
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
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
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.DisposableEffect
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.unit.dp
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.pdf.PdfRenderer
import android.os.ParcelFileDescriptor
import java.io.File
import androidx.compose.foundation.Image
import coil.request.ImageRequest
import coil.compose.AsyncImage
import androidx.compose.ui.graphics.asImageBitmap
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.draw.clip
import com.kokofiles.app.data.WebhookHitDto
import com.kokofiles.app.data.StatsDto
import com.kokofiles.app.data.EndpointDto
import com.kokofiles.app.data.DeliveryDto
import androidx.compose.ui.unit.sp
import androidx.compose.ui.text.TextStyle
import com.kokofiles.app.data.Api
import com.kokofiles.app.data.reason
import com.kokofiles.app.data.DeviceDto
import com.kokofiles.app.data.FileDto
import com.kokofiles.app.data.FolderDto
import com.kokofiles.app.data.Prefs
import com.kokofiles.app.data.ShareDto
import com.kokofiles.app.data.WebhookTokenDto
import androidx.activity.compose.rememberLauncherForActivityResult
import com.kokofiles.app.work.CameraBackupWorker
import com.kokofiles.app.R
import com.kokofiles.app.Uploads
import com.kokofiles.app.ui.theme.Eyebrow
import com.kokofiles.app.ui.theme.LocalTokens
import com.kokofiles.app.ui.theme.designsFromJson
import com.kokofiles.app.ui.theme.tokensFor
import com.kokofiles.app.ui.theme.KFilesTokens
import androidx.compose.foundation.isSystemInDarkTheme
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import java.util.Locale
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.collectAsState
import androidx.work.WorkInfo
import androidx.work.WorkManager
import com.kokofiles.app.work.BackupStatus

/**
 * Runs a change against the server and puts the reason on the screen when it fails.
 *
 * Every mutation in this app used to be `runCatching { api.x() }`, which is a promise
 * to the user that nothing went wrong: a delete that the server refused, a rename that
 * 404'd, a restore with no network, all left the screen exactly as it was with no
 * sentence anywhere. The screen's own notice line is where the answer goes.
 */
private fun CoroutineScope.attempt(onError: (String) -> Unit, block: suspend () -> Unit) {
    launch {
        try {
            block()
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: Exception) {
            // The log keeps the throwable; the screen gets a sentence (see reason()).
            Log.w("KFiles", "a request failed", e)
            onError(reason(e))
        }
    }
}

@Composable
fun SectionTitle(text: String, modifier: Modifier = Modifier) {
    val tokens = LocalTokens.current
    Text(
        text = text.uppercase(),
        style = MaterialTheme.typography.labelSmall,
        color = tokens.muted,
        modifier = modifier.padding(top = tokens.space2.dp, bottom = tokens.space1.dp),
    )
}

@Composable
fun ConnectScreen(prefs: Prefs, onPaired: () -> Unit) {
    val tokens = LocalTokens.current
    val scope = rememberCoroutineScope()
    // The words come from res/values/strings.xml. getString, not stringResource,
    // because the pairing calls below are plain functions and coroutines: they can
    // capture a context, they cannot call a composable.
    val context = LocalContext.current
    var server by remember { mutableStateOf(prefs.serverUrl) }
    var code by remember { mutableStateOf("") }
    var status by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    var devices by remember { mutableStateOf<List<DeviceDto>>(emptyList()) }
    var fingerprint by remember { mutableStateOf("") }
    var scanning by remember { mutableStateOf(false) }

    // announce: the first load on entry stays quiet, but a tap on Refresh devices
    // has to say something. It used to fail silently, which is the same defect as
    // the switches that saved a value and applied nothing: the user taps, nothing
    // happens, and nothing tells them why.
    suspend fun loadDevices(announce: Boolean = false) {
        val token = prefs.token
        if (token.isNullOrBlank()) {
            if (announce) status = context.getString(R.string.not_paired_yet)
            return
        }
        runCatching { Api(prefs.serverUrl, token).devices() }
            .onSuccess {
                devices = it.devices
                fingerprint = it.fingerprint
                if (announce) {
                    status = if (it.devices.isEmpty()) {
                        context.getString(R.string.checked_no_devices)
                    } else {
                        context.resources.getQuantityString(
                            R.plurals.checked_devices, it.devices.size, it.devices.size,
                        )
                    }
                }
            }
            .onFailure { err ->
                if (announce) status = context.getString(R.string.could_not_refresh, reason(err))
            }
    }
    LaunchedEffect(prefs.token) { loadDevices() }

    // One pairing path, two ways in: the typed code and the scanned QR both end up
    // here, so a scan cannot behave differently from typing.
    fun doPair(serverUrl: String, codeValue: String) {
        if (busy) return
        busy = true
        status = ""
        scope.launch {
            try {
                prefs.serverUrl = serverUrl
                val claim = Api(serverUrl, null).claim(codeValue, prefs.deviceName)
                prefs.token = claim.token
                status = context.getString(R.string.paired)
                onPaired()
                loadDevices()
            } catch (e: Exception) {
                status = e.message ?: context.getString(R.string.could_not_pair)
            } finally {
                busy = false
            }
        }
    }

    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState())
            .padding(start = tokens.space5.dp, end = tokens.space5.dp, top = tokens.space6.dp, bottom = 96.dp),
    ) {
        // The site's /connect shows a QR for a phone to scan. This is that phone,
        // so its own screen takes the code instead and lists the devices this
        // server has paired.
        KfHeading(
            context.getString(R.string.connect_title),
            subtitle = context.getString(R.string.connect_subtitle),
            eyebrow = context.getString(R.string.connect_eyebrow),
        )

        KfCard {
            Column(Modifier.padding(tokens.space4.dp), verticalArrangement = Arrangement.spacedBy(tokens.space2.dp)) {
                KfLabel(context.getString(R.string.server_url))
                KfInput(
                    server, { server = it }, context.getString(R.string.server_url_hint),
                    modifier = Modifier.fillMaxWidth(), description = context.getString(R.string.server_url_field),
                )
                KfLabel(context.getString(R.string.pairing_code))
                KfInput(
                    code, { code = it }, context.getString(R.string.pairing_code_hint),
                    modifier = Modifier.fillMaxWidth(), description = context.getString(R.string.pairing_code_field),
                )
                Spacer(Modifier.height(tokens.space1.dp))
                // Three actions used to sit at three different widths across two rows,
                // with the refresh button orphaned on its own line at its text width.
                // Now the two pairing actions split the row evenly and the refresh takes
                // the full width under them, which is what the card's rhythm says.
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(tokens.space2.dp)) {
                    KfBtn(
                        if (busy) context.getString(R.string.pairing) else context.getString(R.string.pair_this_phone),
                        modifier = Modifier.weight(1f), primary = true, center = true,
                    ) { doPair(server, code) }
                    KfBtn(
                        context.getString(R.string.scan_qr),
                        modifier = Modifier.weight(1f), iconRes = R.drawable.kf_qr, center = true,
                    ) { scanning = true }
                }
                if (!prefs.token.isNullOrBlank()) {
                    KfBtn(
                        context.getString(R.string.refresh_devices),
                        modifier = Modifier.fillMaxWidth(), iconRes = R.drawable.kf_refresh, center = true,
                    ) { scope.launch { loadDevices(announce = true) } }
                }
            }
        }

        if (status.isNotBlank()) Text(status, style = kfText(), color = tokens.muted, modifier = Modifier.padding(top = tokens.space2.dp))
        if (fingerprint.isNotBlank()) Text(context.getString(R.string.server_fingerprint, fingerprint), style = kfMono11(), modifier = Modifier.padding(top = tokens.space2.dp))

        if (devices.isNotEmpty()) {
            Spacer(Modifier.height(28.dp))
            KfSection(context.getString(R.string.paired_devices), context.getString(R.string.paired_devices_note))
            KfCard {
                devices.forEachIndexed { index, device ->
                    KfRow(last = index == devices.lastIndex) {
                        Column(Modifier.weight(1f)) {
                            Text(device.name, style = kfText(), maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Text(
                                context.getString(R.string.device_paired_line, platformLabel(context, device.platform), relativeTime(device.lastSeenAt ?: 0L)),
                                style = kfMono11(), maxLines = 1, overflow = TextOverflow.Ellipsis,
                            )
                        }
                        if (device.revokedAt != null) {
                            KfBadge(context.getString(R.string.revoked))
                        } else {
                            KfBtn(context.getString(R.string.revoke), danger = true, small = true) {
                                // A revoked device keeps working until the server says
                                // otherwise, so a silent failure here would be a phone
                                // that looks cut off and is not.
                                scope.attempt({
                                    status = context.getString(R.string.could_not_revoke, device.name, it)
                                }) {
                                    Api(prefs.serverUrl, prefs.token).revokeDevice(device.id)
                                    status = context.getString(R.string.device_revoked, device.name)
                                    loadDevices()
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if (scanning) {
        Dialog(
            onDismissRequest = { scanning = false },
            properties = DialogProperties(usePlatformDefaultWidth = false),
        ) {
            Box(
                Modifier.fillMaxWidth().padding(tokens.space4.dp)
                    .background(tokens.surface, RoundedCornerShape(tokens.radiusLg.dp))
                    .border(1.dp, tokens.line, RoundedCornerShape(tokens.radiusLg.dp)),
            ) {
                QrScanner(
                    onCode = { text ->
                        scanning = false
                        val parsed = parsePairPayload(text)
                        if (parsed == null) {
                            status = context.getString(R.string.connect_bad_qr)
                        } else {
                            server = parsed.first
                            code = parsed.second
                            doPair(parsed.first, parsed.second)
                        }
                    },
                    onClose = { scanning = false },
                )
            }
        }
    }
}

/**
 * What a device's platform is called on screen. The server records the word a client sent, or
 * "unknown" when it sent nothing - which is every device paired before the app sent the field,
 * and every claim posted by something that does not send it. "unknown" is shown as a sentence
 * that claims nothing rather than as the server's internal word.
 */
private fun platformLabel(context: android.content.Context, raw: String): String =
    when (raw.trim().lowercase()) {
        "ios" -> "iOS"
        "android" -> "Android"
        "unknown", "" -> context.getString(R.string.platform_not_recorded)
        else -> raw.replaceFirstChar { it.uppercase() }
    }

@OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class, androidx.compose.foundation.ExperimentalFoundationApi::class)
@Composable
fun FilesScreen(
    api: Api,
    prefs: Prefs,
    // A phone is the width where a row has no room to spend on decoration. The default is
    // the phone shape so a test that composes this screen on its own sees what a person
    // holding the phone sees.
    wide: Boolean = false,
    onPickUpload: () -> Unit,
    uploadLabel: String,
    // Defaulted so a test can compose the screen on its own; the app passes the
    // snackbar in.
    onMessage: (String) -> Unit = {},
    // A message with a way back. Only the trash uses it, because only the trash can
    // be undone on the server.
    onUndoable: (String, () -> Unit) -> Unit = { _, _ -> },
    // The viewer is drawn by the app, above the tab bar and in the app's own window, so
    // this screen reports which file to show instead of drawing a dialog of its own.
    onOpenFile: (FileDto) -> Unit = {},
) {
    val tokens = LocalTokens.current
    val context = LocalContext.current
    val clipboard = LocalClipboardManager.current
    val scope = rememberCoroutineScope()

    // rememberSaveable, not remember: rotating the phone used to drop the person back
    // at the Files root with their search and selection gone.
    var path by rememberSaveable { mutableStateOf("/") }
    var folders by remember { mutableStateOf<List<FolderDto>>(emptyList()) }
    var files by remember { mutableStateOf<List<FileDto>>(emptyList()) }
    var totalFiles by remember { mutableStateOf(0) }
    var totalFolders by remember { mutableStateOf(0) }
    var loading by remember { mutableStateOf(true) }
    var error by remember { mutableStateOf<String?>(null) }
    var query by rememberSaveable { mutableStateOf("") }
    var sort by rememberSaveable { mutableStateOf("name") }
    // List is the default, the same as the site. The toggle sits in the toolbar,
    // where the site keeps it.
    //
    // Read from prefs, not from rememberSaveable alone: the saved instance state
    // belongs to the activity, and a force-stop throws it away with the task. Run
    // 53083452292 left the app on the grid, killed it, started it again, and the
    // screen came back as the list - its own dump carried "Switch to grid" and the
    // list's Name row. What the person chose has to outlive the process.
    var gridView by remember { mutableStateOf(prefs.filesGrid) }
    var sortOpen by remember { mutableStateOf(false) }
    // selection holds file ids and "folder:<id>" entries, the same shape the site uses
    var selected by rememberSaveable { mutableStateOf<Set<String>>(emptySet()) }
    var newFolderOpen by remember { mutableStateOf(false) }
    var newFolderName by remember { mutableStateOf("") }
    var notice by remember { mutableStateOf<String?>(null) }
    var confirmDelete by remember { mutableStateOf<String?>(null) }
    var details by remember { mutableStateOf<FileDto?>(null) }
    var shareLink by remember { mutableStateOf<String?>(null) }
    var renaming by remember { mutableStateOf<FileDto?>(null) }
    var folderMenu by remember { mutableStateOf<FolderDto?>(null) }
    var shareFor by remember { mutableStateOf<FileDto?>(null) }
    var moveOpen by remember { mutableStateOf(false) }
    val motion = motionEnabled(prefs.reducedMotion)
    // Uploads in flight are state rather than a callback: the row has to survive
    // recomposition and show the bytes the server has acknowledged.
    val uploads by Uploads.tasks.collectAsState()
    val landed by Uploads.landed.collectAsState()

    suspend fun refresh() {
        loading = true
        try {
            val listing = api.list(path, query, sort, "asc")
            folders = listing.folders
            files = listing.files
            totalFiles = listing.totalFiles
            totalFolders = listing.totalFolders
            error = null
        } catch (e: Exception) {
            error = e.message
        } finally {
            loading = false
        }
    }

    // Back inside a folder goes up one level, which is what every file browser does and what
    // the breadcrumb's own up control already does. There was no handler here, so Back from a
    // subfolder left the screen and closed the app: the evidence run reported "that Back
    // closed the app instead of closing a screen" coming out of Archive and out of the empty
    // folder. At the root the handler is off, so Back leaves the app the way the system
    // expects it to.
    BackHandler(enabled = path != "/") {
        path = path.trimEnd('/').substringBeforeLast('/').ifEmpty { "/" }
    }
    LaunchedEffect(path, sort) { refresh() }
    // A finished upload changes the listing, so the list reloads itself instead of
    // waiting for a tab switch that may never come.
    LaunchedEffect(landed) { if (landed > 0) refresh() }

    // Transient notices go to the app's snackbar, the same one an upload reports in.
    // As a grey line between the toolbar and the list they had no container, no
    // dismissal and no relation to the bar that already reports uploads, so "Created
    // emptyfolder" read as stray text on the page.
    LaunchedEffect(notice) {
        notice?.let { message ->
            onMessage(message)
            notice = null
        }
    }

    fun save(name: String, bytes: ByteArray) {
        scope.launch {
            val where = runCatching { saveToDownloads(context, name, bytes) }.getOrNull()
            notice = if (where != null) {
                context.getString(R.string.files_saved, name)
            } else {
                context.getString(R.string.files_could_not_save, name)
            }
        }
    }

    // A lazy list, not a Column with a scroll: a folder of a thousand files used to
    // compose all thousand rows at once, which cost 297 MB and 550ms frames on the
    // emulator. The heading, the toolbar and the rest are items here, so the rows are
    // the only things recycled.
    // The bar is pinned above the list, not inside it. It used to be a sticky header in the
    // list, and a sticky header turned out not to be a guarantee: with a row checked and the
    // list scrolled, run 52990849131's dump carried checked="true" on budget-2026.csv and no
    // "SELECTED" anywhere in the tree, and its frame showed the checked row with no bar above
    // it. The bar is the only way to act on a selection, so it sits outside the scrolling area
    // where nothing can scroll it away, and it draws nothing when nothing is selected, so the
    // screen looks as it did before until a row is checked.
    Column(Modifier.fillMaxSize()) {
        androidx.compose.animation.AnimatedVisibility(
            visible = selected.isNotEmpty(),
            enter = if (motion) {
                androidx.compose.animation.fadeIn(androidx.compose.animation.core.tween(KfMotion.StaggerMs)) +
                    androidx.compose.animation.slideInVertically(
                        animationSpec = androidx.compose.animation.core.tween(KfMotion.StaggerMs),
                    ) { -it / 3 }
            } else {
                androidx.compose.animation.EnterTransition.None
            },
            exit = if (motion) androidx.compose.animation.fadeOut(androidx.compose.animation.core.tween(KfMotion.ExitMs)) else androidx.compose.animation.ExitTransition.None,
        ) {
            // Opaque and full width: a pinned bar that let the rows show through the gap
            // above it and around its card read as a row cut in half (run 52293503724,
            // selection-scrolled.png - the checked row's second line under the bar). The
            // band hides what scrolls behind it, the way the top of a list does.
            Column(Modifier.fillMaxWidth().background(tokens.bg)) {
                Spacer(Modifier.height(tokens.space3.dp))
                // The label for the undo is read here, where a composable can be read;
                // the button's own lambda is not composable context.
                val trashLabel = pluralStringResource(
                    R.plurals.moved_to_trash,
                    selected.count { !it.startsWith("folder:") },
                    selected.count { !it.startsWith("folder:") },
                )
                KfCard {
                // The three actions have fixed widths, so at a large text scale the row
                // cannot fit them beside the count: at 2.0 the second button was drawn as
                // "Mo" and the trash button was pushed off the screen entirely. Above 1.4
                // the count gets its own line and the actions wrap under it; at the
                // ordinary scale the bar is exactly the row it has always been.
                val stacked = androidx.compose.ui.platform.LocalDensity.current.fontScale > 1.4f
                val actions: @androidx.compose.runtime.Composable () -> Unit = {
                    KfBtn(context.getString(R.string.files_share), iconRes = R.drawable.kf_share) {
                        shareFor = files.firstOrNull { it.id in selected }
                    }
                    KfBtn(context.getString(R.string.files_move_to)) { moveOpen = true }
                    // Icon only, with the full name as its accessibility label. The
                    // words "Move to trash" did not fit: at 1.0 text scale the button
                    // drew "Move" and a trash glyph, which is the same action with a
                    // clipped name, and the two buttons beside it read "Move to…" and
                    // "Move". The glyph is the one every selection bar uses for this, and
                    // TalkBack still says "Move to trash".
                    KfIconBtn(
                        R.drawable.kf_trash,
                        context.getString(R.string.files_trash),
                        tint = tokens.danger,
                        bordered = true,
                    ) {
                        val ids = selected.filter { !it.startsWith("folder:") }
                        scope.attempt({
                            notice = context.getString(R.string.files_could_not_trash_selection, it)
                        }) {
                            api.batch(ids, "delete")
                            selected = emptySet()
                            refresh()
                            onUndoable(trashLabel) {
                                scope.launch {
                                    for (id in ids) runCatching { api.restore(id) }
                                    refresh()
                                }
                            }
                        }
                    }
                    }
                if (stacked) {
                    androidx.compose.foundation.layout.Column(
                        Modifier.fillMaxWidth().padding(horizontal = tokens.space3.dp, vertical = tokens.space2.dp),
                        verticalArrangement = Arrangement.spacedBy(tokens.space2.dp),
                    ) {
                        KfLabel(pluralStringResource(R.plurals.selected_count, selected.size, selected.size))
                        androidx.compose.foundation.layout.FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(tokens.space2.dp),
                            verticalArrangement = Arrangement.spacedBy(tokens.space2.dp),
                        ) { actions() }
                    }
                } else {
                    Row(
                        Modifier.fillMaxWidth().padding(horizontal = tokens.space3.dp, vertical = tokens.space2.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(tokens.space2.dp),
                    ) {
                        KfLabel(pluralStringResource(R.plurals.selected_count, selected.size, selected.size))
                        Spacer(Modifier.weight(1f))
                        actions()
                    }
                }
            }
        }

        }
    LazyColumn(
        Modifier.fillMaxSize().padding(start = tokens.space5.dp, end = tokens.space5.dp, top = tokens.space6.dp),
        contentPadding = PaddingValues(bottom = 96.dp),
    ) {
        item(key = "head") {
        if (tokens.eyebrow) KfLabel(context.getString(R.string.files_workspace), modifier = Modifier.padding(bottom = tokens.space1.dp))
        // The title takes the full width and the two actions sit on their own line under
        // it, right-aligned on the sort box's gutter. Beside the title they left it about
        // 190px, which turned "emptyfolder" into "empty..." on a screen with room for it.
        Column(Modifier.fillMaxWidth()) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.Top) {
            Column(Modifier.weight(1f)) {
                // One line, ellipsized: a long folder name used to wrap mid-word under
                // the header buttons ("emptyfolde / r"), which read as a broken header.
                // The chevron before the title is the way back out of a folder, on the
                // title's own line, so nothing has to sit stranded underneath it.
                Row(verticalAlignment = Alignment.CenterVertically) {
                    if (path != "/") {
                        KfIconBtn(
                            R.drawable.kf_chevron, context.getString(R.string.files_back_to_parent), size = 14,
                        ) { path = path.trimEnd('/').substringBeforeLast('/').ifEmpty { "/" } }
                        Spacer(Modifier.width(tokens.space1.dp))
                    }
                    Text(
                        if (path == "/") context.getString(R.string.files_title)
                        else path.trimEnd('/').substringAfterLast('/'),
                        style = kfDisplay(24), maxLines = 1, overflow = TextOverflow.Ellipsis,
                        // Weighted so the text can never draw past its box: unweighted in
                        // a Row it was measured at its full width and ran under the
                        // buttons, which is worse than the ellipsis it replaced.
                        modifier = Modifier.weight(1f, fill = false),
                    )
                }
                // The site shows a crumb trail only inside a folder, and hides it at the root.
                if (path != "/") {
                    // The crumb trail is the way back, so it stops at the parent: the
                    // folder you are in is already the title above it, and repeating it
                    // there both duplicated the name and clipped it ("emptyfolde")
                    // against the header buttons.
                    val parents = path.trim('/').split('/').filter { it.isNotEmpty() }.dropLast(1)
                    // The trail names the root the way the app names it, and it is drawn
                    // one level down too: "Files" alone under the folder's name is the way
                    // out, where a bare "/" was not a place anyone recognises. A deep path
                    // keeps its two ends and elides the middle rather than running off the
                    // row.
                    val trail = if (parents.size <= 2) parents else listOf(parents.first(), "\u2026", parents.last())
                    Row(
                        Modifier.padding(top = tokens.space1.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(2.dp),
                    ) {
                        Text(
                            context.getString(R.string.files_title),
                            style = kfMono11(), color = tokens.muted,
                            modifier = Modifier.clickable { path = "/" }.padding(vertical = tokens.space1.dp),
                        )
                        for ((index, segment) in trail.withIndex()) {
                            Icon(
                                painterResource(R.drawable.kf_chevron), contentDescription = null,
                                tint = tokens.muted, modifier = Modifier.size(10.dp),
                            )
                            if (segment == "\u2026") {
                                Text(segment, style = kfMono11(), color = tokens.muted, modifier = Modifier.padding(vertical = tokens.space1.dp))
                            } else {
                                val target = if (index == trail.lastIndex) {
                                    parents.joinToString("/", prefix = "/")
                                } else {
                                    "/" + parents.first()
                                }
                                Text(
                                    segment,
                                    style = kfMono11(), maxLines = 1, overflow = TextOverflow.Ellipsis,
                                    modifier = Modifier.clickable { path = target }.padding(vertical = tokens.space1.dp),
                                )
                            }
                        }
                    }
                }
            }
        }
        Row(
            Modifier.fillMaxWidth().padding(top = tokens.space3.dp),
            horizontalArrangement = Arrangement.spacedBy(tokens.space2.dp, Alignment.End),
        ) {
            KfBtn(context.getString(R.string.files_new_folder_short), iconRes = R.drawable.kf_plus) { newFolderOpen = true }
            KfBtn(uploadLabel, primary = true, iconRes = R.drawable.kf_upload, onClick = onPickUpload)
        }
        }

        }

        // Where the person started it: the transfer sits at the top of the list it
        // will land in, not in a banner over another screen.
        //
        // The item is always emitted, and draws nothing when there is no transfer. Adding
        // and removing a whole item changes the list's item count, and the queue settles
        // asynchronously (a task finishes, a re-enqueued one starts): when that landed
        // between a measure pass and its key lookup, Compose threw
        // "IndexOutOfBoundsException: Index 6, size 6" and took the Files screen with it.
        // A fixed item count removes the race rather than narrowing it.
        item(key = "uploads") {
            if (uploads.isNotEmpty()) {
                Column(Modifier.padding(top = tokens.space3.dp), verticalArrangement = Arrangement.spacedBy(tokens.space2.dp)) {
                    for (task in uploads) {
                        KfTransferRow(
                            task,
                            onCancel = { Uploads.cancel(task.id) },
                            onDismiss = { Uploads.dismiss(task.id) },
                            onResume = { Uploads.resume(task.id) },
                        )
                    }
                }
            }
        }

        item(key = "toolbar") {
        Spacer(Modifier.height(tokens.space3.dp))
        // Two filled rows, nothing alone with dead space beside it: the search field with
        // the view toggle attached to its right end, then the batch action and the sort
        // box together on the row under it.
        Row(
            Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(tokens.space2.dp),
        ) {
            Row(Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically) {
                KfInput(
                    query, { query = it }, context.getString(R.string.files_search_this_folder),
                    modifier = Modifier.weight(1f), imeAction = ImeAction.Search,
                    onIme = { scope.launch { refresh() } },
                    // The field's own name in the accessibility tree. Without it the placeholder is
                    // the only thing that names this field, and on the API 35 image the dump
                    // carries neither: run 52654417017 found an EditText with no text and no
                    // description, so a screen reader had nothing to read and the harness had to
                    // guess at a rectangle. The words are the same as the placeholder, so nothing
                    // a person sees changes.
                    description = context.getString(R.string.files_search_this_folder),
                )
                KfIconBtn(
                    if (gridView) R.drawable.kf_list else R.drawable.kf_grid,
                    if (gridView) context.getString(R.string.files_switch_to_list) else context.getString(R.string.files_switch_to_grid),
                    size = 16,
                    bordered = true,
                    // 34dp, not the default 48: this sits beside a 34dp field and a
                    // 48dp target here would push the search row taller than the design.
                    touch = 34,
                ) {
                    gridView = !gridView
                    prefs.filesGrid = gridView
                }
            }
        }
        Spacer(Modifier.height(tokens.space2.dp))
        // Second row: the batch action at the left gutter and the sort box at the right,
        // so both rows are filled end to end and no control sits alone with dead space.
        Row(
            Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            KfBtn(context.getString(R.string.files_zip), iconRes = R.drawable.kf_download) {
                scope.launch {
                    val zipId = folders.firstOrNull { path == "/" }?.id
                    if (zipId != null) save("folder.zip", api.folderZipBytes(zipId))
                    else notice = context.getString(R.string.files_nothing_to_zip)
                }
            }
            Box {
                KfSelect(sortLabel(context, sort)) { sortOpen = true }
                // The menu takes the button's width and the app's row height, and marks
                // the sort in use. Material's item is 48dp tall against the 44dp rows
                // everywhere else, and the menu hung 38px short of the button's right
                // edge with nothing saying which sort was on.
                DropdownMenu(
                    expanded = sortOpen,
                    onDismissRequest = { sortOpen = false },
                    modifier = Modifier.width(132.dp),
                ) {
                    for ((key, label) in listOf(
                        "name" to context.getString(R.string.files_sort_name),
                        "size" to context.getString(R.string.files_sort_size),
                        "date" to context.getString(R.string.files_sort_modified),
                        "type" to context.getString(R.string.files_sort_type),
                    )) {
                        val current = key == sort
                        Row(
                            Modifier
                                .fillMaxWidth()
                                .heightIn(min = tokens.rowHeight.dp)
                                .clickable { sortOpen = false; sort = key }
                                .padding(horizontal = tokens.space3.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                label,
                                style = kfText(),
                                color = if (current) tokens.fg else tokens.muted,
                                modifier = Modifier.weight(1f),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            if (current) {
                                Icon(
                                    painterResource(R.drawable.kf_check),
                                    contentDescription = context.getString(R.string.files_sorted_by, label),
                                    tint = tokens.fg, modifier = Modifier.size(tokens.space3.dp),
                                )
                            }
                        }
                    }
                }
            }
        }
        }

        // Sticky, not an ordinary item. The bar is the only way to act on a selection, and
        // as an item it scrolled away with the list: checking a file and scrolling to check
        // another left Share, Move to and Delete above the top of the screen until the
        // person scrolled all the way back (run 52285378807, selection-unverified.png - a
        // checked row with no bar above it). It pins to the top while a selection exists and
        // draws nothing when there is none.

        item(key = "notice") {
        // The server reports what the folder holds and the app shows what it is
        // showing. When those differ, this line says so: a file manager that shows
        // 500 of 1,000 files and says nothing is how a file gets lost.
        val shownItems = files.size + folders.size
        val allItems = totalFiles + totalFolders
        if (allItems > shownItems) {
            Text(
                context.getString(R.string.files_showing_first, shownItems, allItems),
                style = kfMono11(), modifier = Modifier.padding(top = tokens.space2.dp),
            )
        }
        error?.let { Text(it, color = tokens.danger, style = kfText(), modifier = Modifier.padding(top = tokens.space2.dp)) }

        }

        item(key = "pinned") {
        // pinned: the site shows the first four folders as cards, Trove only
        if (tokens.pinned && folders.isNotEmpty()) {
            Spacer(Modifier.height(tokens.space4.dp))
            for (chunk in folders.take(4).chunked(2)) {
                Row(horizontalArrangement = Arrangement.spacedBy(tokens.space2.dp), modifier = Modifier.fillMaxWidth()) {
                    for (folder in chunk) {
                        Column(
                            Modifier.weight(1f).clickable { path = folder.path }
                                .background(tokens.surface, RoundedCornerShape(tokens.radiusLg.dp))
                                .border(1.dp, tokens.line, RoundedCornerShape(tokens.radiusLg.dp))
                                .padding(tokens.space3.dp),
                        ) {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Icon(painterResource(R.drawable.kf_folder), contentDescription = null, tint = tokens.muted, modifier = Modifier.size(14.dp))
                                Spacer(Modifier.width(tokens.space2.dp))
                                KfLabel(context.getString(R.string.files_pinned))
                            }
                            Spacer(Modifier.height(tokens.space2.dp))
                            // The path is not printed here: the card sits directly above the
                            // folder's own row, and "/bot-uploads" under "bot-uploads" was the
                            // second half of the duplicate the audit found.
                            Text(folder.name, style = kfText(), maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                    }
                    if (chunk.size == 1) Spacer(Modifier.weight(1f))
                }
                Spacer(Modifier.height(tokens.space2.dp))
            }
            Spacer(Modifier.height(tokens.space2.dp))
        }

        }

        item(key = "loading") {
        if (loading && files.isEmpty() && folders.isEmpty()) {
            Row(Modifier.fillMaxWidth().padding(tokens.space5.dp), horizontalArrangement = Arrangement.Center) { CircularProgressIndicator() }
        }

        }

        if (!loading && files.isEmpty() && folders.isEmpty()) {
            item(key = "empty") {
            // No button here. The header's Upload is on screen at the same moment, does
            // the same thing, and is in the same place on every folder: two identical
            // primary buttons 200px apart is the duplicate removed from Shares and
            // Webhooks. The line under the title already says what to do.
            KfEmpty(
                if (query.isNotBlank()) context.getString(R.string.files_no_matches)
                else context.getString(R.string.files_folder_empty),
                if (query.isNotBlank()) context.getString(R.string.files_nothing_matches, query)
                else context.getString(R.string.files_upload_or_webhook),
            )
            }
        } else if (files.isNotEmpty() || folders.isNotEmpty()) {
            // No column header on a phone: the site hides it below md and gives the
            // width to the name. The rows still read as one card, drawn by the rows
            // themselves so the list can stay lazy.
            // The first four folders are the pinned strip in Trove. Drawing them again
            // as rows made one screen show "bot-uploads" twice with the same tap target.
            val pinnedIds = if (tokens.pinned) folders.take(4).map { it.id }.toSet() else emptySet()
            val listedFolders = folders.filterNot { it.id in pinnedIds }
            val total = listedFolders.size + files.size
            if (!gridView) {
            listedFolders.forEachIndexed { index, folder ->
                val key = "folder:${folder.id}"
                item(key = key) {
                StaggerIn(index, motion) {
                KfCardRow(first = index == 0, last = index == total - 1) {
                        KfCheck(key in selected, context.getString(R.string.files_select_named, folder.name)) { on ->
                            selected = if (on) selected + key else selected - key
                        }
                        // The folder glyph is decoration too: at a phone width the name is
                        // what the row is for, and the site drops the same glyph under 640 px.
                        if (wide) {
                            Box(Modifier.width(tokens.space6.dp), contentAlignment = Alignment.Center) {
                                Icon(painterResource(R.drawable.kf_folder), contentDescription = null, tint = tokens.muted, modifier = Modifier.size(tokens.space4.dp))
                            }
                        }
                        KfFileName(
                            folder.name,
                            modifier = Modifier.weight(1f).clickable { path = folder.path },
                        )
                        // One action per row. Three icons, one of them a play button
                        // that opened exactly what the row opens, are what pushed the
                        // name out of the row at 200%. With one button the name gets 48dp
                        // back at every scale, and the folder's zip and trash live in the
                        // sheet this opens.
                        KfIconBtn(R.drawable.kf_more, context.getString(R.string.files_more_about, folder.name)) { folderMenu = folder }
                }
                }
                }
            }
            files.forEachIndexed { index, file ->
                val position = listedFolders.size + index
                item(key = "file:${file.id}") {
                StaggerIn(position, motion) {
                KfCardRow(first = position == 0, last = position == total - 1) {
                        KfCheck(file.id in selected, context.getString(R.string.files_select_named, file.name)) { on ->
                            selected = if (on) selected + file.id else selected - file.id
                        }
                        // Where the row has room, the file's own icon is drawn first and the
                        // thumbnail covers it. Asking for the picture and drawing nothing until
                        // it arrived left the column empty: a hole beside six rows that carry a
                        // glyph reads as a row that failed to load (run 52310170456, 1-files.png
                        // - photo-of-the-roof.jpg with nothing where every neighbour has its
                        // icon), and on a server without ffmpeg the picture never comes at all.
                        // Underneath, there is never a moment without something in the column.
                        // On a phone the type glyph goes and the thumbnail stays: the glyph is
                        // decoration that costs the name the width it is read in (the site drops
                        // it under 640 px for the same reason), and a thumbnail is the file
                        // itself rather than a label for it. A row with no thumbnail starts at
                        // the name, which is where the width comes from.
                        if (wide || file.thumb) {
                        Box(Modifier.width(tokens.space6.dp), contentAlignment = Alignment.Center) {
                            // The glyph is drawn whenever the slot exists, not only on a wide
                            // window. A row whose thumbnail cannot be decoded kept the slot and
                            // drew nothing in it, so its name started at a margin no other row
                            // used - a row that is neither aligned with the list nor with the
                            // thumbnails (run 53001577943, selection-scrolled.png, the row for a
                            // 120-byte image). Underneath, there is never an empty slot: the
                            // picture covers the glyph when it arrives, and the glyph is what is
                            // left when it does not.
                            Icon(painterResource(R.drawable.kf_file), contentDescription = null, tint = tokens.muted, modifier = Modifier.size(tokens.space4.dp))
                            // The thumb route needs the same bearer token as every other
                            // call, so the request carries it.
                            if (file.thumb) {
                                AsyncImage(
                                    model = ImageRequest.Builder(context)
                                        .data(api.thumbUrl(file.id))
                                        .addHeader("Authorization", "Bearer " + (prefs.token ?: ""))
                                        .crossfade(true)
                                        .build(),
                                    contentDescription = null,
                                    contentScale = ContentScale.Crop,
                                    modifier = Modifier.size(tokens.space6.dp).clip(RoundedCornerShape(2.dp)),
                                )
                            }
                        }
                        }
                        // The row opens the file itself when the app can show it, and
                        // the facts sheet when it cannot. Before this the biggest target
                        // on the screen opened a description of a photo you could not
                        // look at, which is the one thing a person wants from a photo.
                        Column(Modifier.weight(1f).clickable {
                            if (previewable(file)) onOpenFile(file) else details = file
                        }) {
                            // Two lines, because the name is the row. At 200% one line
                            // held "bot-uploa..." and the list became a column of ellipses.
                            KfFileName(file.name)
                            Text(
                                humanSize(file.size) + " \u00b7 " + relativeTimeCompact(file.createdAt),
                                style = kfMono11(), maxLines = 1, overflow = TextOverflow.Ellipsis,
                            )
                        }
                        // No play button: it opened exactly what the row itself opens.
                        // Download is in this sheet, so the name keeps the width the
                        // second 48dp target would have taken.
                        KfIconBtn(R.drawable.kf_more, context.getString(R.string.files_more_about, file.name)) { details = file }
                }
                }
                }
            }
            } else {
                // Grid: two cards across, folders first, the order the list uses. It is
                // a row of two per lazy item rather than a nested lazy grid, so the
                // outer list stays lazy.
                val cells: List<Any> = folders.map { it as Any } + files.map { it as Any }
                val rowCount = (cells.size + 1) / 2
                for (r in 0 until rowCount) {
                    item(key = "grid:" + r) {
                        // 12dp between the cards, which is the site's gap-3: at 8dp the
                        // cards came out a shade wider than the site's and the pair
                        // showed it side by side.
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(tokens.space3.dp)) {
                            for (c in 0 until 2) {
                                val index = r * 2 + c
                                if (index < cells.size) {
                                    Box(Modifier.weight(1f)) {
                                        when (val cell = cells[index]) {
                                            is FolderDto -> KfGridCard(
                                                // The slot a file card gives its size. The web client puts when the
                                                // folder last changed here, and the glyph already says folder: the
                                                // word was a slot filled with the icon's own meaning. A folder with
                                                // no timestamp at all says nothing rather than "changed".
                                                name = cell.name,
                                                sub = if (cell.updatedAt > 0) {
                                                    context.getString(R.string.files_changed_ago, relativeTimeCompact(cell.updatedAt))
                                                } else "",
                                                iconRes = R.drawable.kf_folder, thumbUrl = null, token = prefs.token,
                                            ) { path = cell.path }
                                            is FileDto -> KfGridCard(
                                                name = cell.name, sub = humanSize(cell.size),
                                                iconRes = R.drawable.kf_file,
                                                thumbUrl = if (cell.thumb) api.thumbUrl(cell.id) else null,
                                                token = prefs.token,
                                            ) { details = cell }
                                            else -> Unit
                                        }
                                    }
                                } else {
                                    Spacer(Modifier.weight(1f))
                                }
                            }
                        }
                    }
                }
            }
        }

        // The drop zone adds to a folder that already holds something. In an empty
        // folder it competed with the empty state directly above it, two boxes both
        // saying "upload here", so it is drawn only when there is a list.
        if (files.isNotEmpty() || folders.isNotEmpty()) {
        item(key = "drop") {
        Spacer(Modifier.height(tokens.space3.dp))
        // The site's dashed drop zone, kept as an element and made the phone's
        // version of it: there is nothing to drag on a touch screen, so a tap opens
        // the picker.
        // The site says "Drop files to upload to" because a browser has drag and
        // drop. A phone does not, so this says what it does, and the second line
        // names the thing that really is a drop on Android: sharing a file to
        // KFiles from another app lands in the root folder.
        // The zone draws its title and then the path, so at the root the path is empty
        // and the title carries the whole sentence: "Tap to upload here", not
        // "Tap to upload to /".
        KfDropZone(
            if (path == "/") {
                context.getString(R.string.files_tap_to_upload_root)
            } else {
                context.getString(R.string.files_tap_to_upload)
            },
            // One line, because at 360 wide the site's longer sentence wraps to two and
            // the share note would then push the zone's last line below the fold. The
            // zone is three lines tall here, the same as the site's, and the test is
            // the screenshot: every line has to be readable without scrolling.
            context.getString(R.string.files_chunks_note),
            if (path == "/") "" else path,
            note = context.getString(R.string.files_share_note),
            onClick = onPickUpload,
        )
        }
        }
    }
    }

    if (newFolderOpen) {
        KfDialog(
            context.getString(R.string.files_new_folder),
            onDismiss = { newFolderOpen = false },
            actions = {
                KfBtn(context.getString(R.string.cancel)) { newFolderOpen = false }
                KfBtn(context.getString(R.string.files_create), primary = true) {
                    val name = newFolderName.trim()
                    newFolderOpen = false
                    newFolderName = ""
                    if (name.isNotEmpty()) {
                        scope.attempt({ notice = context.getString(R.string.files_could_not_create, name, it) }) {
                            api.newFolder(path, name)
                            notice = context.getString(R.string.files_created, name)
                            refresh()
                        }
                    }
                }
            },
        ) {
            KfLabel(context.getString(R.string.files_folder_name))
            KfInput(
                newFolderName, { newFolderName = it }, context.getString(R.string.files_folder_name),
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }

    confirmDelete?.let { key ->
        val isFolder = key.startsWith("folder:")
        val id = if (isFolder) key.removePrefix("folder:") else key
        val label = if (isFolder) folders.firstOrNull { it.id == id }?.name else files.firstOrNull { it.id == id }?.name
        KfDialog(
            if (isFolder) context.getString(R.string.files_move_folder_to_trash) else context.getString(R.string.files_move_to_trash),
            onDismiss = { confirmDelete = null },
            actions = {
                KfBtn(context.getString(R.string.cancel)) { confirmDelete = null }
                // The committing button of a dialog is the filled one, here in the danger
                // colour. It was the only confirm in the app still drawn as an outlined
                // white button, because this dialog uses KfDialog's action slot rather
                // than the confirmButton slot the others use.
                KfBtn(context.getString(R.string.files_move_to_trash), danger = true, primary = true) {
                    confirmDelete = null
                    scope.attempt({ notice = context.getString(R.string.files_could_not_move_to_trash, it) }) {
                        api.deleteFile(id)
                        notice = context.getString(R.string.files_moved_to_trash)
                        refresh()
                    }
                }
            },
        ) {
            Text(
                if (isFolder) {
                    context.getString(
                        R.string.files_move_folder_body,
                        label ?: context.getString(R.string.files_this_folder),
                    )
                } else {
                    context.getString(
                        R.string.files_move_file_body,
                        label ?: context.getString(R.string.files_this_file),
                    )
                },
                style = kfText(),
            )
        }
    }

    // Rename is its own sheet now. It used to be the whole row menu, which meant the
    // first thing a tap on the row's action showed was an editable text field over the
    // file's name, with the actual actions underneath it.
    renaming?.let { file ->
        var name by remember(file.id) { mutableStateOf(file.name) }
        KfDialog(
            context.getString(R.string.files_rename),
            onDismiss = { renaming = null },
            actions = {
                KfBtn(context.getString(R.string.cancel)) { renaming = null }
                KfBtn(context.getString(R.string.files_save_name), primary = true) {
                    val renamed = name.trim()
                    renaming = null
                    if (renamed.isNotEmpty() && renamed != file.name) {
                        scope.attempt({ notice = context.getString(R.string.files_could_not_rename, it) }) {
                            api.rename(file.id, renamed)
                            notice = context.getString(R.string.files_renamed_to, renamed)
                            refresh()
                        }
                    }
                }
            },
        ) {
            KfInput(name, { name = it }, context.getString(R.string.files_file_name), modifier = Modifier.fillMaxWidth())
        }
    }

    // A folder's two actions in one sheet, for the large-text row that can only
    // afford one button.
    folderMenu?.let { folder ->
        KfDialog(
            folder.name,
            onDismiss = { folderMenu = null },
            actions = { KfBtn(context.getString(R.string.files_close)) { folderMenu = null } },
        ) {
            KfBtn(
                context.getString(R.string.files_download_as_zip),
                modifier = Modifier.fillMaxWidth(), iconRes = R.drawable.kf_download, center = true,
            ) {
                folderMenu = null
                scope.launch { save("${folder.name}.zip", api.folderZipBytes(folder.id)) }
            }
            KfBtn(
                context.getString(R.string.files_move_to_trash),
                modifier = Modifier.fillMaxWidth(), danger = true, iconRes = R.drawable.kf_trash, center = true,
            ) {
                folderMenu = null
                confirmDelete = "folder:" + folder.id
            }
        }
    }

    // Share one file from here: the same expiry and optional password the Shares
    // screen and the site ask for, so a link can never be made unprotected by
    // accident on this path.
    shareFor?.let { file ->
        var hours by remember(file.id) { mutableStateOf("0") }
        var password by remember(file.id) { mutableStateOf("") }
        var expiryOpen by remember(file.id) { mutableStateOf(false) }
        var made by remember(file.id) { mutableStateOf<String?>(null) }
        KfDialog(
            context.getString(R.string.files_share_link),
            onDismiss = { shareFor = null },
            actions = {
                KfBtn(context.getString(R.string.files_close)) { shareFor = null }
                KfBtn(context.getString(R.string.files_create_link), primary = true) {
                    scope.launch {
                        runCatching {
                            api.createShare(file.id, hours.toIntOrNull()?.takeIf { it > 0 }, password.ifBlank { null })
                        }.onSuccess {
                            made = api.baseUrl.trimEnd('/') + "/s/" + it.slug
                            refresh()
                        }.onFailure {
                            notice = context.getString(R.string.files_could_not_create_link, reason(it))
                        }
                    }
                }
            },
        ) {
            KfLabel(context.getString(R.string.files_expires))
            Box {
                // Full width like the other two fields: as a 180dp box between two
                // full-width ones it was the narrow one of three widths on the sheet.
                KfSelect(expiryLabel(context, hours), fill = true) { expiryOpen = true }
                DropdownMenu(expanded = expiryOpen, onDismissRequest = { expiryOpen = false }) {
                    for ((value, label) in listOf(
                        "0" to context.getString(R.string.shares_no_expiry),
                        "1" to context.getString(R.string.files_one_hour),
                        "24" to context.getString(R.string.shares_one_day),
                        "168" to context.getString(R.string.shares_seven_days),
                        "720" to context.getString(R.string.shares_thirty_days),
                    )) {
                        DropdownMenuItem(text = { Text(label) }, onClick = { expiryOpen = false; hours = value })
                    }
                }
            }
            KfLabel(context.getString(R.string.shares_password))
            KfInput(
                password, { password = it }, context.getString(R.string.shares_optional_password),
                modifier = Modifier.fillMaxWidth(),
            )
            made?.let { url -> Text(url, style = kfMono11()) }
        }
    }

    if (moveOpen) {
        var target by remember { mutableStateOf("/") }
        KfDialog(
            context.getString(R.string.files_move_files),
            onDismiss = { moveOpen = false },
            actions = {
                KfBtn(context.getString(R.string.cancel)) { moveOpen = false }
                KfBtn(context.getString(R.string.files_move), primary = true) {
                    val ids = selected.filter { !it.startsWith("folder:") }
                    val destination = target.trim().ifBlank { "/" }
                    moveOpen = false
                    scope.launch {
                        runCatching { api.batch(ids, "move", destination) }
                            .onSuccess {
                                notice = context.resources.getQuantityString(
                                    R.plurals.files_moved_count, ids.size, ids.size,
                                )
                                selected = emptySet()
                                refresh()
                            }
                            .onFailure { notice = context.getString(R.string.files_could_not_move, reason(it)) }
                    }
                }
            },
        ) {
            KfLabel(context.getString(R.string.files_destination_folder))
            KfInput(target, { target = it }, "/photos/2026", modifier = Modifier.fillMaxWidth())
        }
    }

    // One sheet per file. The facts are what the row cannot show; the actions are what
    // the row's one button opens. Before this, tapping a row showed the facts and
    // tapping the button beside it showed a rename field, and neither showed both.
    details?.let { file ->
        KfDialog(
            file.name,
            onDismiss = { details = null },
            actions = { KfBtn(context.getString(R.string.files_close)) { details = null } },
        ) {
            // The site's sheet lists these six, with both times absolute. The app
            // had four rows, one of them relative, so the same file read
            // differently on the two clients.
            Text(context.getString(R.string.files_size, humanSize(file.size)), style = kfText())
            Text(context.getString(R.string.files_type, file.mime), style = kfText())
            Text(context.getString(R.string.files_path, file.path), style = kfText())
            Text(context.getString(R.string.files_created_at, absoluteTime(file.createdAt)), style = kfText())
            Text(context.getString(R.string.files_modified_at, absoluteTime(file.updatedAt)), style = kfText())
            if (file.sha256.isNotBlank()) {
                Text(context.getString(R.string.files_sha256, file.sha256), style = kfMono11())
            }

            Spacer(Modifier.height(tokens.space1.dp))
            if (previewable(file)) {
                KfBtn(
                    context.getString(R.string.files_open),
                    modifier = Modifier.fillMaxWidth(), iconRes = R.drawable.kf_play, center = true,
                ) {
                    details = null
                    onOpenFile(file)
                }
            }
            KfBtn(
                context.getString(R.string.files_download),
                modifier = Modifier.fillMaxWidth(), iconRes = R.drawable.kf_download, center = true,
            ) {
                details = null
                scope.launch { save(file.name, api.fileBytes(file.id)) }
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(tokens.space2.dp)) {
                KfBtn(
                    context.getString(R.string.shares_copy_link),
                    modifier = Modifier.weight(1f), iconRes = R.drawable.kf_copy, center = true,
                ) {
                    clipboard.setText(AnnotatedString(api.baseUrl.trimEnd('/') + "/api/files/" + file.id))
                    notice = context.getString(R.string.shares_link_copied)
                }
                KfBtn(
                    context.getString(R.string.files_share_link),
                    modifier = Modifier.weight(1f), iconRes = R.drawable.kf_share, center = true,
                ) {
                    details = null
                    shareFor = file
                }
            }
            KfBtn(context.getString(R.string.files_rename), modifier = Modifier.fillMaxWidth(), center = true) {
                details = null
                renaming = file
            }
            // One tap and an Undo, not a dialog and no way back: the file goes to the
            // server's trash either way, and the trash is what makes this reversible.
            KfBtn(
                context.getString(R.string.files_move_to_trash),
                modifier = Modifier.fillMaxWidth(), danger = true, iconRes = R.drawable.kf_trash, center = true,
            ) {
                details = null
                scope.attempt({ notice = context.getString(R.string.files_could_not_move_to_trash, it) }) {
                    api.deleteFile(file.id)
                    refresh()
                    onUndoable(context.getString(R.string.files_moved_to_trash_named, file.name)) {
                        scope.launch {
                            runCatching { api.restore(file.id) }
                            refresh()
                        }
                    }
                }
            }
        }
    }

    shareLink?.let { link ->
        KfDialog(
            context.getString(R.string.files_shared_link),
            onDismiss = { shareLink = null },
            actions = { KfBtn(context.getString(R.string.wh_done), primary = true) { shareLink = null } },
        ) { Text(link, style = kfMono11()) }
    }
}

/**
 * The web client's QR carries JSON: { v, url, code, fp }. Anything else is not one
 * of ours, and saying so beats a pairing that fails with a confusing message.
 */
private fun parsePairPayload(text: String): Pair<String, String>? = runCatching {
    val obj = org.json.JSONObject(text)
    val url = obj.optString("url").trim()
    val code = obj.optString("code").trim()
    if (url.isBlank() || code.isBlank()) null else url to code
}.getOrNull()

/** A colour from the accent field, or null when it is blank or unreadable. */
private fun parseAccent(value: String): Color? {
    val clean = value.trim().removePrefix("#")
    if (clean.length != 6) return null
    val rgb = clean.toLongOrNull(16) ?: return null
    return Color(0xFF000000L or rgb)
}

private fun expiryLabel(context: android.content.Context, hours: String): String = when (hours) {
    "1" -> context.getString(R.string.files_one_hour)
    "24" -> context.getString(R.string.shares_one_day)
    "168" -> context.getString(R.string.shares_seven_days)
    "720" -> context.getString(R.string.shares_thirty_days)
    else -> context.getString(R.string.shares_no_expiry)
}

private fun sortLabel(context: android.content.Context, key: String): String = when (key) {
    "size" -> context.getString(R.string.files_sort_size)
    "date" -> context.getString(R.string.files_sort_modified)
    "type" -> context.getString(R.string.files_sort_type)
    else -> context.getString(R.string.files_sort_name)
}

/** "Dec 12, 2026, 1:20 AM", the shape the site's absoluteTime prints. */
private fun absoluteTime(unix: Long): String =
    java.text.SimpleDateFormat("MMM d, yyyy, h:mm a", java.util.Locale.getDefault())
        .format(java.util.Date(unix * 1000))

/** "in 3 h", the site's timeUntil. relativeTime answers the past; an expiry is ahead. */
private fun timeUntil(unix: Long): String {
    val diff = unix - System.currentTimeMillis() / 1000
    return when {
        diff <= 0 -> "expired"
        diff < 60 -> "in $diff s"
        diff < 3600 -> "in ${diff / 60} min"
        diff < 86400 -> "in ${diff / 3600} h"
        else -> "in ${diff / 86400} d"
    }
}

/**
 * The same age, short enough for a 360-wide row.
 *
 * "57 MB · 24 min ago" is what the site printed before it wrapped with "ago"
 * alone on a second line; the phone clipped it instead. The site now prints
 * "57 MB · 24m" and the app has to say the same thing, or two clients disagree
 * about the same file. The long form stays in the file details sheet, which has
 * room for words.
 */
private fun relativeTimeCompact(unix: Long): String {
    if (unix <= 0) return ""
    val diff = System.currentTimeMillis() / 1000 - unix
    return when {
        diff < 60 -> "now"
        diff < 3600 -> "${diff / 60}m"
        diff < 86400 -> "${diff / 3600}h"
        diff < 86400 * 30 -> "${diff / 86400}d"
        else -> "${diff / (86400 * 30)}mo"
    }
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
            Icon(
                Icons.Filled.MoreVert,
                contentDescription = LocalContext.current.getString(R.string.files_actions),
                tint = tokens.muted,
            )
        }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            DropdownMenuItem(
                text = { Text(LocalContext.current.getString(R.string.files_share_link)) },
                onClick = { open = false; onShare() },
            )
            DropdownMenuItem(
                text = { Text(LocalContext.current.getString(R.string.files_move_to_trash)) },
                onClick = { open = false; onDelete() },
            )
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
    val base = Modifier.fillMaxWidth().heightIn(min = tokens.rowHeight.dp)
    Row(
        if (onClick != null) base.clickable { onClick() } else base,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Spacer(Modifier.size(tokens.space5.dp))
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


// A name and a mono value on one line, hairline under it: the Ink row for the
// screens that are settings rather than files.
@Composable
private fun InkLine(name: String, value: String) {
    val tokens = LocalTokens.current
    Row(Modifier.fillMaxWidth().heightIn(min = tokens.rowHeight.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(name, modifier = Modifier.weight(1f))
        Text(value, style = MaterialTheme.typography.labelSmall, color = tokens.muted)
    }
    Divider(color = tokens.line)
}

@Composable
fun TransfersScreen(prefs: Prefs, onMessage: (String) -> Unit) {
    val tokens = LocalTokens.current
    val context = LocalContext.current
    // Every control writes a pref and then bumps this, so the screen shows the value
    // that is now stored rather than the one it captured on the way in.
    var tick by remember { mutableStateOf(0) }
    var folderOpen by remember { mutableStateOf(false) }
    var folderDraft by remember { mutableStateOf(prefs.cameraFolder) }
    val scope = rememberCoroutineScope()

    // The screen used to read the stored numbers once, at composition, so a run that
    // started while it was open never appeared: tapping "Back up now" and staying put
    // showed nothing at all, which is the same defect as a switch that changes nothing.
    // Two live sources fix it. WorkManager's own flow says when a run is queued or
    // running, and a prefs listener fires when the worker writes its counts at the end,
    // so the line updates in place without leaving and coming back.
    val workManager = remember { WorkManager.getInstance(context) }
    val oneShot by workManager.getWorkInfosForUniqueWorkFlow(CameraBackupWorker.ONE_SHOT_WORK)
        .collectAsState(initial = emptyList())
    val periodic by workManager.getWorkInfosForUniqueWorkFlow(CameraBackupWorker.PERIODIC_WORK)
        .collectAsState(initial = emptyList())
    // Only RUNNING counts as running. A periodic job sits ENQUEUED between its six
    // hour runs, so counting ENQUEUED made the screen say "Backing up now" forever and
    // never show the counts: the first attempt at this fix proved that on an emulator.
    val backupRunning = (oneShot + periodic).any { it.state == WorkInfo.State.RUNNING }
    // For the one-shot the button queues, ENQUEUED or BLOCKED means it is waiting on
    // its constraints (Wi-Fi only, charging only) rather than doing anything.
    val oneShotState = oneShot.lastOrNull()?.state
    val backupQueued = oneShotState == WorkInfo.State.ENQUEUED || oneShotState == WorkInfo.State.BLOCKED
    DisposableEffect(Unit) {
        val listener = android.content.SharedPreferences.OnSharedPreferenceChangeListener { _, _ ->
            // The worker writes from its own thread; state belongs on the main one.
            android.os.Handler(android.os.Looper.getMainLooper()).post { tick++ }
        }
        prefs.listen(listener)
        onDispose { prefs.unlisten(listener) }
    }

    fun reschedule() {
        CameraBackupWorker.schedule(context, prefs)
        tick++
    }

    val photoPermission = rememberLauncherForActivityResult(
        androidx.activity.result.contract.ActivityResultContracts.RequestPermission(),
    ) { granted ->
        if (granted) {
            prefs.cameraBackup = true
            reschedule()
            onMessage(context.getString(R.string.backup_on))
        } else {
            // Refused access is a real answer: the switch stays off and the screen says
            // why, rather than showing a backup that would find no photos.
            prefs.cameraBackup = false
            tick++
            onMessage(context.getString(R.string.backup_photo_refused))
        }
    }

    fun setCameraBackup(on: Boolean) {
        if (!on) {
            prefs.cameraBackup = false
            reschedule()
            onMessage(context.getString(R.string.backup_off))
            return
        }
        val permission = if (android.os.Build.VERSION.SDK_INT >= 33) {
            android.Manifest.permission.READ_MEDIA_IMAGES
        } else {
            android.Manifest.permission.READ_EXTERNAL_STORAGE
        }
        val granted = androidx.core.content.ContextCompat.checkSelfPermission(context, permission) ==
            android.content.pm.PackageManager.PERMISSION_GRANTED
        if (granted) {
            prefs.cameraBackup = true
            reschedule()
            onMessage(context.getString(R.string.backup_on))
        } else {
            photoPermission.launch(permission)
        }
    }

    // Read once per tick so a change is reflected immediately.
    val on = tick.let { prefs.cameraBackup }
    val folder = tick.let { prefs.cameraFolder }
    val wifiOnly = tick.let { prefs.wifiOnly }
    val chargingOnly = tick.let { prefs.chargingOnly }
    val lastRun = tick.let { prefs.lastBackedUpMillis }
    val lastAttempt = tick.let { prefs.lastAttemptMillis }
    val uploaded = tick.let { prefs.lastUploadedCount }
    val failed = tick.let { prefs.lastFailedCount }
    val skipped = tick.let { prefs.lastSkippedCount }
    val lastError = tick.let { prefs.lastBackupError }

    fun relative(millis: Long): String =
        if (millis == 0L) context.getString(R.string.backup_never)
        else android.text.format.DateUtils.getRelativeTimeSpanString(millis).toString()

    val statusLine = BackupStatus.line(
        running = backupRunning,
        queued = backupQueued,
        lastRunMillis = lastRun,
        lastAttemptMillis = lastAttempt,
        uploaded = uploaded,
        failed = failed,
        skipped = skipped,
        rel = { relative(it) },
    )

    val subtitle = context.getString(
        R.string.backups_subtitle,
        context.getString(if (on) R.string.backups_on else R.string.backups_off),
        context.getString(if (wifiOnly) R.string.backups_wifi_only_suffix else R.string.backup_empty),
        context.getString(if (chargingOnly) R.string.backups_charging_only_suffix else R.string.backup_empty),
    )

    fun backUpNow() {
        if (!on) {
            onMessage(context.getString(R.string.backup_turn_on_first))
            return
        }
        CameraBackupWorker.enqueueNow(context, prefs)
        onMessage(
            when {
                chargingOnly -> context.getString(R.string.backup_queued_charging)
                wifiOnly -> context.getString(R.string.backup_queued_wifi)
                else -> context.getString(R.string.backup_queued)
            },
        )
    }

    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState())
            .padding(start = tokens.space5.dp, end = tokens.space5.dp, top = tokens.space6.dp, bottom = 96.dp),
    ) {
        KfHeading(
            context.getString(R.string.backups_title),
            subtitle = subtitle,
            eyebrow = context.getString(R.string.backups_eyebrow),
        )

        Spacer(Modifier.height(tokens.space4.dp))

        if (tokens.rowRules) {
            Row(Modifier.fillMaxWidth().padding(bottom = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                Text(context.getString(R.string.backups_setting), style = kfMono11(), color = tokens.muted, modifier = Modifier.weight(1f))
                Text(context.getString(R.string.backups_state), style = kfMono11(), color = tokens.muted)
            }
            Divider(color = tokens.fg, thickness = 1.dp)
            BackupSwitchRow(
                context.getString(R.string.backup_camera_name),
                context.getString(R.string.backup_camera_hint),
                on,
            ) { setCameraBackup(it) }
            BackupFolderRow(folder) { folderDraft = folder; folderOpen = true }
            BackupSwitchRow(
                context.getString(R.string.backup_wifi_name),
                context.getString(R.string.backup_wifi_hint),
                wifiOnly,
            ) {
                prefs.wifiOnly = it; reschedule()
                onMessage(context.getString(if (it) R.string.backup_wifi_on else R.string.backup_wifi_off))
            }
            BackupSwitchRow(
                context.getString(R.string.backup_charging_name),
                context.getString(R.string.backup_charging_hint),
                chargingOnly,
            ) {
                prefs.chargingOnly = it; reschedule()
                onMessage(context.getString(if (it) R.string.backup_charging_on else R.string.backup_charging_off))
            }
        } else {
            KfCard {
                Column(Modifier.padding(tokens.space4.dp)) {
                    BackupSwitchRow(
                context.getString(R.string.backup_camera_name),
                context.getString(R.string.backup_camera_hint),
                on,
            ) { setCameraBackup(it) }
                    BackupFolderRow(folder) { folderDraft = folder; folderOpen = true }
                    BackupSwitchRow(
                        context.getString(R.string.backup_wifi_name),
                        context.getString(R.string.backup_wifi_hint),
                        wifiOnly,
                    ) {
                        prefs.wifiOnly = it; reschedule()
                        onMessage(context.getString(if (it) R.string.backup_wifi_on else R.string.backup_wifi_off))
                    }
                    BackupSwitchRow(
                        context.getString(R.string.backup_charging_name),
                        context.getString(R.string.backup_charging_hint),
                        chargingOnly,
                    ) {
                        prefs.chargingOnly = it; reschedule()
                        onMessage(context.getString(if (it) R.string.backup_charging_on else R.string.backup_charging_off))
                    }
                }
            }
        }

        Spacer(Modifier.height(tokens.space4.dp))
        Text(statusLine, style = if (tokens.statusMono) kfMono11() else kfText(), color = tokens.muted)
        lastError?.let {
            Spacer(Modifier.height(6.dp))
            Text(context.getString(R.string.backup_stopped_short, it), style = kfText(), color = tokens.danger)
        }

        Spacer(Modifier.height(tokens.space3.dp))
        Row(horizontalArrangement = Arrangement.spacedBy(tokens.space2.dp)) {
            KfBtn(context.getString(R.string.backup_now), primary = true, iconRes = R.drawable.kf_upload) { backUpNow() }
        }

        Spacer(Modifier.height(tokens.space4.dp))
        // What "already backed up" means is the one thing a user needs in order to
        // trust this screen: it is the server holding those exact bytes, checked by
        // content, not the file's name and not a date. Two sentences: how a photo is
        // skipped, and why a shared name does not merge two photos. Everything else
        // about older builds belongs in the release notes, not on a daily screen.
        Text(
            context.getString(R.string.backup_compare_note),
            style = if (tokens.statusMono) kfMono11() else kfText(), color = tokens.muted,
        )
    }

    if (folderOpen) {
        KfAlertDialog(
            onDismissRequest = { folderOpen = false },
            title = { Text(context.getString(R.string.backup_folder_title), style = kfDisplay(17)) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(tokens.space2.dp)) {
                    KfLabel(context.getString(R.string.backup_server_folder))
                    KfInput(
                        folderDraft, { folderDraft = it }, context.getString(R.string.backup_folder_hint),
                        modifier = Modifier.fillMaxWidth(),
                    )
                    Text(context.getString(R.string.backup_folder_note), style = kfText(), color = tokens.muted)
                }
            },
            confirmButton = {
                KfBtn(context.getString(R.string.backup_save), primary = true) {
                    val next = folderDraft.trim().ifBlank { "/Camera Roll" }
                    prefs.cameraFolder = if (next.startsWith("/")) next else "/$next"
                    folderOpen = false
                    tick++
                    onMessage(context.getString(R.string.backup_folder_now, prefs.cameraFolder))
                }
            },
            dismissButton = { KfBtn(context.getString(R.string.cancel)) { folderOpen = false } },
        )
    }
}

/** One row of the Backups table: a name, a hint, and a switch that really changes the rule. */
@Composable
private fun BackupSwitchRow(name: String, hint: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    val tokens = LocalTokens.current
    Row(
        Modifier.fillMaxWidth().padding(vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(tokens.space3.dp),
    ) {
        Column(Modifier.weight(1f)) {
            Text(name, style = kfText())
            Text(hint, style = kfMono11(), color = tokens.muted, modifier = Modifier.padding(top = 2.dp))
        }
        // A switch that changes a setting answers in the thumb, so the state change
        // is felt as well as seen.
        val haptics = LocalHapticFeedback.current
        Switch(
            checked = checked,
            onCheckedChange = {
                haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                onChange(it)
            },
        )
    }
    if (tokens.rowRules) Divider(color = tokens.line)
}

/**
 * One row, one button and one badge drawn with another design's tokens.
 *
 * It answers the question the picker could not: what does the other design look like.
 * Everything here is a specimen, so nothing takes a click, and the row's content is a
 * sample file rather than anything from the server.
 */
@Composable
private fun DesignSpecimen(tokens: KFilesTokens, modifier: Modifier = Modifier) {
    val context = LocalContext.current
    val shape = RoundedCornerShape(tokens.radius.dp)
    Column(
        modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(tokens.radiusLg.dp))
            .background(tokens.bg)
            .border(1.dp, tokens.line, RoundedCornerShape(tokens.radiusLg.dp))
            .padding(horizontal = tokens.space3.dp, vertical = tokens.space2.dp),
        verticalArrangement = Arrangement.spacedBy(tokens.space2.dp),
    ) {
        // The two designs differ in structure, not only in type: Trove draws the
        // eyebrow above the title and a grid of pinned folders above the list, and Ink
        // draws neither. The specimen shows the tokens' own flags rather than a
        // difference written here for the occasion.
        if (tokens.eyebrow) {
            Text(
                context.getString(R.string.settings_design_sample_eyebrow).uppercase(),
                style = TextStyle(
                    fontFamily = tokens.mono,
                    fontSize = 9.sp,
                    letterSpacing = 0.9.sp,
                ),
                color = tokens.muted,
                maxLines = 1,
            )
        }
        if (tokens.pinned) {
            // One line, not a card: a card inside the specimen inside the design card is
            // three boxes nested in each other, which reads as a diagram rather than a
            // sample. The tracked label and the folder name carry the same fact and cost
            // one line, which also keeps Trove's card within a row of Ink's.
            Row(
                Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(tokens.space2.dp),
            ) {
                Text(
                    context.getString(R.string.files_pinned).uppercase(),
                    style = TextStyle(
                        fontFamily = tokens.mono,
                        fontSize = 9.sp,
                        letterSpacing = 0.9.sp,
                    ),
                    color = tokens.muted,
                    maxLines = 1,
                )
                Text(
                    context.getString(R.string.settings_design_sample_folder),
                    style = TextStyle(fontFamily = tokens.ui, fontSize = 12.sp),
                    color = tokens.fg,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        // A minimum, not a fixed height. At 200% text the sample row's content is taller
        // than the row height the design uses at 1.0, and a fixed height let it draw over
        // the button row underneath: the Ink card showed the sample's metadata line with
        // the Upload button on top of it.
        Row(
            Modifier.fillMaxWidth().heightIn(min = tokens.rowHeight.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(tokens.space2.dp),
        ) {
            Box(
                Modifier.size(14.dp).clip(shape).border(1.dp, tokens.lineStrong, shape),
            )
            Column(Modifier.weight(1f)) {
                Text(
                    context.getString(R.string.settings_design_sample_file),
                    style = TextStyle(fontFamily = tokens.ui, fontSize = 13.sp),
                    color = tokens.fg,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    context.getString(R.string.settings_design_sample_meta),
                    style = TextStyle(fontFamily = tokens.mono, fontSize = 10.sp),
                    color = tokens.muted,
                    maxLines = 1,
                )
            }
        }
        // The same reason as the row above: the button grows with its word at a large
        // text scale instead of being clipped to a height chosen for 1.0.
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(tokens.space2.dp)) {
            Box(
                Modifier
                    .heightIn(min = 30.dp)
                    .clip(shape)
                    .background(tokens.accent)
                    .padding(horizontal = tokens.space3.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    context.getString(R.string.settings_design_sample_action),
                    style = TextStyle(fontFamily = tokens.ui, fontSize = 12.sp),
                    color = tokens.accentFg,
                    maxLines = 1,
                    modifier = Modifier.padding(vertical = 6.dp),
                )
            }
            Box(
                Modifier
                    .clip(RoundedCornerShape(999.dp))
                    .border(1.dp, tokens.lineStrong, RoundedCornerShape(999.dp))
                    .padding(horizontal = tokens.space2.dp, vertical = 1.dp),
            ) {
                Text(
                    context.getString(R.string.settings_design_sample_badge),
                    style = TextStyle(fontFamily = tokens.mono, fontSize = 9.sp),
                    color = tokens.muted,
                    maxLines = 1,
                )
            }
        }
    }
}

@Composable
private fun BackupFolderRow(folder: String, onEdit: () -> Unit) {
    val tokens = LocalTokens.current
    val context = LocalContext.current
    Row(
        Modifier.fillMaxWidth().padding(vertical = 10.dp).clickable { onEdit() },
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(context.getString(R.string.backup_folder_row), style = kfText())
            Text(
                context.getString(R.string.backup_folder_row_hint),
                style = kfMono11(), color = tokens.muted, modifier = Modifier.padding(top = 2.dp),
            )
        }
        Text(folder, style = kfMono11())
        Spacer(Modifier.width(6.dp))
        Icon(painterResource(R.drawable.kf_chevron), contentDescription = context.getString(R.string.backup_change_folder), tint = tokens.muted, modifier = Modifier.size(tokens.space3.dp))
    }
    if (tokens.rowRules) Divider(color = tokens.line)
}

@Composable
fun SharesScreen(api: Api) {
    val tokens = LocalTokens.current
    val clipboard = LocalClipboardManager.current
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var shares by remember { mutableStateOf<List<ShareDto>>(emptyList()) }
    var loaded by remember { mutableStateOf(false) }
    var pickable by remember { mutableStateOf<List<FileDto>>(emptyList()) }
    var newOpen by remember { mutableStateOf(false) }
    var chosen by remember { mutableStateOf<String?>(null) }
    var expiry by remember { mutableStateOf("0") }
    var expiryOpen by remember { mutableStateOf(false) }
    var fileOpen by remember { mutableStateOf(false) }
    var password by remember { mutableStateOf("") }
    var revoke by remember { mutableStateOf<ShareDto?>(null) }
    var shareMenu by remember { mutableStateOf<ShareDto?>(null) }
    var notice by remember { mutableStateOf<String?>(null) }

    suspend fun reload() {
        runCatching { shares = api.shares() }
        loaded = true
    }
    LaunchedEffect(Unit) { reload() }

    fun shareUrl(share: ShareDto): String = api.baseUrl.trimEnd('/') + "/s/" + share.slug

    fun openNewLink() {
        scope.launch {
            runCatching { api.list("/").files }.onSuccess { list ->
                pickable = list
                chosen = list.firstOrNull()?.id
                newOpen = list.isNotEmpty()
                if (list.isEmpty()) notice = context.getString(R.string.shares_upload_a_file_first)
            }
        }
    }

    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState())
            .padding(start = tokens.space5.dp, end = tokens.space5.dp, top = tokens.space6.dp, bottom = 96.dp),
    ) {
        KfHeading(
            context.getString(R.string.shares_title),
            // "Links anyone can open": the expiry and password clauses were a second
            // and third line of tracked capitals at 200%, and the rows already say
            // which link expires and which is protected.
            subtitle = context.getString(R.string.shares_subtitle),
            eyebrow = context.getString(R.string.shares_eyebrow),
            actions = {
                KfBtn(context.getString(R.string.shares_new_link), primary = true, iconRes = R.drawable.kf_plus) { openNewLink() }
            },
        )

        notice?.let { Text(it, style = kfText(), color = tokens.muted, modifier = Modifier.padding(bottom = tokens.space2.dp)) }

        if (loaded && shares.isEmpty()) {
            // No button here: "New link" in the header is the same action, always on
            // screen, and two of them made the screen look like it had two ways in.
            // The empty state carries the action: the header's New link is on screen too,
            // but the empty state is where the eye is when there is nothing else to read.
            KfEmpty(
                context.getString(R.string.shares_empty_title),
                context.getString(R.string.shares_empty_body),
            ) {
                KfBtn(context.getString(R.string.shares_new_link), primary = true, iconRes = R.drawable.kf_plus) {
                    openNewLink()
                }
            }
        }

        if (shares.isNotEmpty()) {
            // The subtitle wraps to two lines at 360 wide and the card used to start
            // flush against it, so the second line's descenders ran under its border.
            Spacer(Modifier.height(tokens.space3.dp))
            KfCard {
                shares.forEachIndexed { index, share ->
                    val url = shareUrl(share)
                    KfRow(last = index == shares.lastIndex) {
                        Column(Modifier.weight(1f)) {
                            Text(share.name.ifBlank { share.slug }, style = kfText(), maxLines = 1, overflow = TextOverflow.Ellipsis)
                            // The badge rides the URL line, which is the line that is the
                            // link and the only one that already ellipsizes: the name keeps
                            // its full width and the state line keeps all 316px it needs at
                            // 360 wide. Three icons on the right take a third of the row, so
                            // a badge on the name line cost a 15-character name its last
                            // character, and a badge at the end of the state line cut the
                            // state text in half.
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                // The row's job is to identify the link, and the part that
                                // identifies it is the path and the slug: "http://127.0.0.1:8787/s..."
                                // tells a reader nothing about which share this is. So the row
                                // prints the part that survives a narrow row, and the whole URL
                                // is still what Copy link and Open link use.
                                Text(
                                    context.getString(R.string.share_url_tail, share.slug), style = kfMono11(), maxLines = 1,
                                    overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f),
                                )
                            }
                            // The site gives these two their own columns; a phone has no
                            // room for columns, so they share one mono line.
                            // A password used to be the last word of this line, and at
                            // 360 wide the row clipped it away: the row said nothing, so a
                            // protected link and an open one looked identical on the device
                            // that made it. It is a badge at the end of the line now, the way
                            // the site marks it, where it cannot be pushed out of the row by
                            // a long name or a long URL.
                            Text(
                                context.resources.getQuantityString(
                                    R.plurals.shares_state_line,
                                    share.downloads,
                                    when {
                                        share.revoked -> context.getString(R.string.shares_revoked)
                                        share.expiresAt != null -> timeUntil(share.expiresAt)
                                        else -> context.getString(R.string.shares_no_expiry_row)
                                    },
                                    share.downloads,
                                ),
                                style = kfMono11(), maxLines = 1, overflow = TextOverflow.Ellipsis,
                            )
                        }
                        // The badge is a status, so it gets its own column: inside the URL
                        // line it truncated the URL to make room for itself.
                        if (share.password) {
                            KfBadge(context.getString(R.string.shares_password_badge))
                            Spacer(Modifier.width(tokens.space2.dp))
                        }
                        // Copy stays one tap because it is what a share row is for. Open
                        // and Revoke moved into this row's sheet: three 48dp targets left
                        // the name and the state line about a third of the row.
                        KfIconBtn(R.drawable.kf_copy, context.getString(R.string.shares_copy_link)) {
                            clipboard.setText(AnnotatedString(url))
                            notice = context.getString(R.string.shares_link_copied)
                        }
                        KfIconBtn(R.drawable.kf_more, context.getString(R.string.shares_more_about_this_link)) { shareMenu = share }
                    }
                }
            }
        }
    }

    shareMenu?.let { share ->
        val link = shareUrl(share)
        KfDialog(
            share.name.ifBlank { share.slug },
            onDismiss = { shareMenu = null },
            actions = { KfBtn(context.getString(R.string.shares_close)) { shareMenu = null } },
        ) {
            Text(context.getString(R.string.share_url_tail, share.slug), style = kfMono11())
            KfBtn(context.getString(R.string.shares_copy_link), modifier = Modifier.fillMaxWidth(), iconRes = R.drawable.kf_copy, center = true) {
                clipboard.setText(AnnotatedString(link))
                notice = context.getString(R.string.shares_link_copied)
                shareMenu = null
            }
            KfBtn(context.getString(R.string.shares_open_link), modifier = Modifier.fillMaxWidth(), iconRes = R.drawable.kf_chevron, center = true) {
                runCatching {
                    context.startActivity(
                        android.content.Intent(android.content.Intent.ACTION_VIEW, android.net.Uri.parse(link)),
                    )
                }
                shareMenu = null
            }
            KfBtn(context.getString(R.string.shares_revoke_link), modifier = Modifier.fillMaxWidth(), danger = true, iconRes = R.drawable.kf_trash, center = true) {
                shareMenu = null
                revoke = share
            }
        }
    }

    if (newOpen) {
        KfDialog(
            context.getString(R.string.shares_new_share_link),
            onDismiss = { newOpen = false },
            actions = {
                KfBtn(context.getString(R.string.cancel)) { newOpen = false }
                KfBtn(context.getString(R.string.shares_create), primary = true) {
                    val fileId = chosen
                    val hours = expiry.toIntOrNull()?.takeIf { it > 0 }
                    val pass = password.ifBlank { null }
                    newOpen = false
                    password = ""
                    expiry = "0"
                    if (fileId != null) {
                        scope.launch {
                            runCatching { api.createShare(fileId, hours, pass) }
                                .onSuccess {
                                    val url = api.baseUrl.trimEnd('/') + "/s/" + it.slug
                                    clipboard.setText(AnnotatedString(url))
                                    notice = context.getString(R.string.shares_link_created_copied)
                                    reload()
                                }
                                .onFailure { notice = context.getString(R.string.shares_could_not_create, reason(it)) }
                        }
                    }
                }
            },
        ) {
                    KfLabel(context.getString(R.string.shares_file))
                    Box {
                        // Every field on this sheet fills the width. They used to be
                        // 240, 180 and full, so one form had three right edges.
                        KfSelect(
                            pickable.firstOrNull { it.id == chosen }?.name ?: context.getString(R.string.shares_pick_a_file),
                            fill = true,
                        ) { fileOpen = true }
                        DropdownMenu(expanded = fileOpen, onDismissRequest = { fileOpen = false }) {
                            for (file in pickable.take(20)) {
                                DropdownMenuItem(
                                    text = { Text(context.getString(R.string.share_file_and_size, file.name, humanSize(file.size))) },
                                    onClick = { fileOpen = false; chosen = file.id },
                                )
                            }
                        }
                    }
                    KfLabel(context.getString(R.string.shares_expires))
                    Box {
                        KfSelect(expiryLabel(context, expiry), fill = true) { expiryOpen = true }
                        DropdownMenu(expanded = expiryOpen, onDismissRequest = { expiryOpen = false }) {
                            for ((value, label) in listOf(
                                "0" to context.getString(R.string.shares_no_expiry),
                                "24" to context.getString(R.string.shares_one_day),
                                "168" to context.getString(R.string.shares_seven_days),
                                "720" to context.getString(R.string.shares_thirty_days),
                            )) {
                                DropdownMenuItem(text = { Text(label) }, onClick = { expiryOpen = false; expiry = value })
                            }
                        }
                    }
                    KfLabel(context.getString(R.string.shares_password))
                    KfInput(
                        password, { password = it }, context.getString(R.string.shares_optional_password),
                        modifier = Modifier.fillMaxWidth(),
                    )
        }
    }

    revoke?.let { share ->
        KfAlertDialog(
            onDismissRequest = { revoke = null },
            title = { Text(context.getString(R.string.shares_revoke_link), style = kfDisplay(17)) },
            text = { Text(context.getString(R.string.shares_revoke_body), style = kfText()) },
            confirmButton = {
                KfBtn(context.getString(R.string.shares_revoke), danger = true, primary = true) {
                    revoke = null
                    scope.attempt({ notice = context.getString(R.string.shares_could_not_revoke, it) }) {
                        api.revokeShare(share.id)
                        notice = context.getString(R.string.shares_link_revoked)
                        reload()
                    }
                }
            },
            dismissButton = { KfBtn(context.getString(R.string.cancel)) { revoke = null } },
        )
    }
}

@Composable
fun TrashScreen(api: Api) {
    val tokens = LocalTokens.current
    val scope = rememberCoroutineScope()
    val context = LocalContext.current
    var files by remember { mutableStateOf<List<FileDto>>(emptyList()) }
    var folders by remember { mutableStateOf<List<FolderDto>>(emptyList()) }
    var retentionDays by remember { mutableStateOf(0) }
    var loaded by remember { mutableStateOf(false) }
    var notice by remember { mutableStateOf<String?>(null) }
    // Two destructive actions on this screen used to fire on the first tap, with no
    // question: emptying the whole trash and deleting one item for good. Every other
    // destructive action in the app goes through the filled danger confirm, and a
    // button that cannot be undone deserves the same one.
    var confirmEmpty by remember { mutableStateOf(false) }
    var confirmPurge by remember { mutableStateOf<FileDto?>(null) }

    suspend fun reload() {
        runCatching {
            val trash = api.trash()
            files = trash.files
            folders = trash.folders
            retentionDays = trash.retentionDays
        }
        loaded = true
    }
    LaunchedEffect(Unit) { reload() }

    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState())
            .padding(start = tokens.space5.dp, end = tokens.space5.dp, top = tokens.space6.dp, bottom = 96.dp),
    ) {
        KfHeading(
            context.getString(R.string.trash_title),
            subtitle = if (retentionDays > 0) {
                context.getString(R.string.trash_subtitle_days, retentionDays)
            } else {
                context.getString(R.string.trash_subtitle)
            },
            eyebrow = context.getString(R.string.trash_eyebrow),
            actions = {
                if (files.isNotEmpty() || folders.isNotEmpty()) {
                    KfBtn(context.getString(R.string.empty_trash), danger = true, iconRes = R.drawable.kf_trash) { confirmEmpty = true }
                }
            },
        )
        notice?.let {
            Text(it, style = kfText(), color = tokens.muted, modifier = Modifier.padding(bottom = tokens.space2.dp))
        }

        if (loaded && files.isEmpty() && folders.isEmpty()) {
            KfEmpty(context.getString(R.string.trash_empty_title), context.getString(R.string.trash_empty_body))
        } else if (files.isNotEmpty() || folders.isNotEmpty()) {
            KfCard {
                folders.forEachIndexed { index, folder ->
                    KfRow(last = index == folders.lastIndex && files.isEmpty()) {
                        Box(Modifier.width(tokens.space6.dp), contentAlignment = Alignment.Center) {
                            Icon(painterResource(R.drawable.kf_folder), contentDescription = null, tint = tokens.muted, modifier = Modifier.size(tokens.space4.dp))
                        }
                        Column(Modifier.weight(1f)) {
                            Text(folder.path, style = kfText(), maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Text(context.getString(R.string.folder), style = kfMono11())
                        }
                        KfBtn(context.getString(R.string.restore), small = true) {
                            scope.attempt({ notice = context.getString(R.string.could_not_restore_folder, it) }) {
                                api.restore(folder.id)
                                notice = context.getString(R.string.restored, folder.path)
                                reload()
                            }
                        }
                    }
                }
                files.forEachIndexed { index, file ->
                    KfRow(last = index == files.lastIndex) {
                        Box(Modifier.width(tokens.space6.dp), contentAlignment = Alignment.Center) {
                            Icon(painterResource(R.drawable.kf_file), contentDescription = null, tint = tokens.muted, modifier = Modifier.size(tokens.space4.dp))
                        }
                        Column(Modifier.weight(1f)) {
                            Text(file.name, style = kfText(), maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Text(humanSize(file.size), style = kfMono11())
                        }
                        KfBtn(context.getString(R.string.restore), small = true) {
                            scope.attempt({ notice = context.getString(R.string.could_not_restore_file, it) }) {
                                api.restore(file.id)
                                notice = context.getString(R.string.restored, file.name)
                                reload()
                            }
                        }
                        KfBtn(context.getString(R.string.delete), danger = true, small = true) {
                            confirmPurge = file
                        }
                    }
                }
            }
        }

        // Only when there is something in the trash: an empty trash already says its
        // retention in the subtitle above, and the same sentence twice on one screen
        // is what this line used to do.
        if (files.isNotEmpty() || folders.isNotEmpty()) {
            Text(
                stringResource(
                    R.string.trash_summary,
                    pluralStringResource(R.plurals.trash_files, files.size, files.size),
                    pluralStringResource(R.plurals.trash_folders, folders.size, folders.size),
                    pluralStringResource(R.plurals.retention_days, retentionDays, retentionDays),
                ),
                style = kfMono11(), modifier = Modifier.padding(top = tokens.space4.dp),
            )
        }
    }

    if (confirmEmpty) {
        val count = files.size + folders.size
        val items = context.resources.getQuantityString(R.plurals.trash_item_count, count, count)
        KfAlertDialog(
            onDismissRequest = { confirmEmpty = false },
            title = { Text(context.getString(R.string.empty_trash_title), style = kfDisplay(17)) },
            text = {
                Text(
                    context.getString(R.string.empty_trash_body, items),
                    style = kfText(),
                )
            },
            confirmButton = {
                KfBtn(context.getString(R.string.delete_n, items), danger = true, primary = true) {
                    confirmEmpty = false
                    scope.attempt({ notice = context.getString(R.string.could_not_empty_trash, it) }) {
                        api.emptyTrash()
                        notice = context.getString(R.string.trash_emptied)
                        reload()
                    }
                }
            },
            dismissButton = { KfBtn(context.getString(R.string.cancel)) { confirmEmpty = false } },
        )
    }

    confirmPurge?.let { doomed ->
        KfAlertDialog(
            onDismissRequest = { confirmPurge = null },
            title = { Text(context.getString(R.string.delete_for_good), style = kfDisplay(17)) },
            text = {
                Text(
                    context.getString(R.string.delete_for_good_body, doomed.name),
                    style = kfText(),
                )
            },
            confirmButton = {
                KfBtn(context.getString(R.string.delete_for_good), danger = true, primary = true) {
                    confirmPurge = null
                    scope.attempt({ notice = context.getString(R.string.could_not_delete_file, it) }) {
                        api.purge(doomed.id)
                        notice = context.getString(R.string.deleted_for_good, doomed.name)
                        reload()
                    }
                }
            },
            dismissButton = { KfBtn(context.getString(R.string.cancel)) { confirmPurge = null } },
        )
    }
}

@Composable
fun WebhooksScreen(api: Api) {
    val tokens = LocalTokens.current
    val clipboard = LocalClipboardManager.current
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var tokenList by remember { mutableStateOf<List<WebhookTokenDto>>(emptyList()) }
    var endpoints by remember { mutableStateOf<List<EndpointDto>>(emptyList()) }
    var loaded by remember { mutableStateOf(false) }
    var notice by remember { mutableStateOf<String?>(null) }
    var newTokenOpen by remember { mutableStateOf(false) }
    var newEndpointOpen by remember { mutableStateOf(false) }
    var createdCurl by remember { mutableStateOf<String?>(null) }
    var createdSecret by remember { mutableStateOf<String?>(null) }
    var curlFor by remember { mutableStateOf<WebhookTokenDto?>(null) }
    var logFor by remember { mutableStateOf<WebhookTokenDto?>(null) }
    var hits by remember { mutableStateOf<List<WebhookHitDto>>(emptyList()) }
    var deliveriesFor by remember { mutableStateOf<EndpointDto?>(null) }
    var deliveries by remember { mutableStateOf<List<DeliveryDto>>(emptyList()) }
    var confirmToken by remember { mutableStateOf<WebhookTokenDto?>(null) }
    var confirmEndpoint by remember { mutableStateOf<EndpointDto?>(null) }

    suspend fun reload() {
        runCatching { tokenList = api.webhookTokens() }
        runCatching { endpoints = api.endpoints() }
        loaded = true
    }
    LaunchedEffect(Unit) { reload() }

    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState())
            .padding(start = tokens.space5.dp, end = tokens.space5.dp, top = tokens.space6.dp, bottom = 96.dp),
    ) {
        KfHeading(
            context.getString(R.string.wh_title),
            subtitle = context.getString(R.string.wh_subtitle),
            eyebrow = context.getString(R.string.wh_eyebrow),
        )

        notice?.let { Text(it, style = kfText(), color = tokens.muted, modifier = Modifier.padding(bottom = tokens.space2.dp)) }

        KfSection(
            context.getString(R.string.wh_inbound),
            context.getString(R.string.wh_inbound_hint),
            action = {
                KfBtn(context.getString(R.string.wh_new_token), primary = true, iconRes = R.drawable.kf_plus) { newTokenOpen = true }
            },
        )
        if (loaded && tokenList.isEmpty()) {
            // One CTA per action, the same rule as Shares: the header already carries
            // "New token" and it is on screen whether or not the list is empty.
            KfEmpty(context.getString(R.string.wh_no_tokens_title), context.getString(R.string.wh_no_tokens_body))
        }
        if (tokenList.isNotEmpty()) {
            KfCard {
                tokenList.forEachIndexed { index, token ->
                    KfRow(last = index == tokenList.lastIndex) {
                        Column(Modifier.weight(1f)) {
                            Text(token.name, style = kfText(), maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Text(
                                token.prefix + "\u2026 \u2192 " + (token.path ?: "/") +
                                    if (token.maxBytes > 0) " \u00b7 max " + humanSize(token.maxBytes) else "",
                                style = kfMono11(), maxLines = 1, overflow = TextOverflow.Ellipsis,
                            )
                        }
                        KfBadge(
                            if (token.enabled) context.getString(R.string.wh_on) else context.getString(R.string.wh_off),
                            dot = if (token.enabled) tokens.success else tokens.muted,
                        )
                        KfIconBtn(R.drawable.kf_code, context.getString(R.string.wh_show_curl)) { curlFor = token }
                        KfIconBtn(R.drawable.kf_list, context.getString(R.string.wh_show_log)) {
                            logFor = token
                            scope.attempt({
                                notice = context.getString(R.string.wh_could_not_load_log, it)
                            }) { hits = api.webhookTokenLog(token.id) }
                        }
                        KfIconBtn(
                            R.drawable.kf_power,
                            if (token.enabled) context.getString(R.string.wh_disable_token) else context.getString(R.string.wh_enable_token),
                        ) {
                            scope.attempt({ notice = context.getString(R.string.wh_could_not_change_token, it) }) {
                                api.updateWebhookToken(token.id, !token.enabled)
                                notice = if (token.enabled) context.getString(R.string.wh_token_off) else context.getString(R.string.wh_token_on)
                                reload()
                            }
                        }
                        KfIconBtn(R.drawable.kf_trash, context.getString(R.string.wh_delete)) { confirmToken = token }
                    }
                }
            }
        }

        Spacer(Modifier.height(28.dp))

        KfSection(
            context.getString(R.string.wh_outbound),
            context.getString(R.string.wh_outbound_hint),
            action = {
                KfBtn(context.getString(R.string.wh_new_endpoint), iconRes = R.drawable.kf_plus) { newEndpointOpen = true }
            },
        )
        if (loaded && endpoints.isEmpty()) {
            // Same rule again: "New endpoint" is in the section header above and does
            // the identical thing, so the empty state carries no button.
            KfEmpty(
                context.getString(R.string.wh_no_endpoints_title),
                context.getString(R.string.wh_no_endpoints_body),
            )
        }
        if (endpoints.isNotEmpty()) {
            KfCard {
                endpoints.forEachIndexed { index, endpoint ->
                    KfRow(last = index == endpoints.lastIndex) {
                        Column(Modifier.weight(1f)) {
                            Text(endpoint.name, style = kfText(), maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Text(
                                endpoint.url + " \u00b7 " + endpoint.events.joinToString(", "),
                                style = kfMono11(), maxLines = 1, overflow = TextOverflow.Ellipsis,
                            )
                        }
                        KfBtn(context.getString(R.string.wh_test), small = true) {
                            scope.launch {
                                runCatching { api.testEndpoint(endpoint.id) }.onSuccess { result ->
                                    notice = if (result.ok) {
                                        context.getString(R.string.wh_ping_delivered, result.status.toString())
                                    } else {
                                        context.getString(
                                            R.string.wh_ping_failed,
                                            result.error ?: result.status.toString(),
                                        )
                                    }
                                }.onFailure { notice = it.message }
                                reload()
                            }
                        }
                        KfIconBtn(R.drawable.kf_list, context.getString(R.string.wh_show_deliveries)) {
                            deliveriesFor = endpoint
                            scope.attempt({
                                notice = context.getString(R.string.wh_could_not_load_deliveries, it)
                            }) { deliveries = api.endpointLog(endpoint.id) }
                        }
                        KfIconBtn(R.drawable.kf_trash, context.getString(R.string.wh_delete)) { confirmEndpoint = endpoint }
                    }
                }
            }
        }
    }

    if (newTokenOpen) {
        var name by remember { mutableStateOf("") }
        var folder by remember { mutableStateOf("/bot-uploads") }
        var maxMb by remember { mutableStateOf("") }
        var hours by remember { mutableStateOf("") }
        KfAlertDialog(
            onDismissRequest = { newTokenOpen = false },
            title = { Text(context.getString(R.string.wh_new_inbound_token), style = kfDisplay(17)) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(tokens.space2.dp)) {
                    KfLabel(context.getString(R.string.wh_name))
                    KfInput(name, { name = it }, context.getString(R.string.wh_name_token_hint), modifier = Modifier.fillMaxWidth())
                    KfLabel(context.getString(R.string.wh_folder))
                    KfInput(folder, { folder = it }, context.getString(R.string.wh_folder_hint), modifier = Modifier.fillMaxWidth())
                    KfLabel(context.getString(R.string.wh_max_size))
                    KfInput(maxMb, { maxMb = it }, context.getString(R.string.wh_no_cap), modifier = Modifier.fillMaxWidth())
                    KfLabel(context.getString(R.string.wh_expires_hours))
                    KfInput(hours, { hours = it }, context.getString(R.string.wh_never), modifier = Modifier.fillMaxWidth())
                }
            },
            confirmButton = {
                KfBtn(context.getString(R.string.wh_create), primary = true) {
                    val tokenName = name.trim().ifBlank { context.getString(R.string.wh_bot_default) }
                    val path = folder.trim().ifBlank { "/bot-uploads" }
                    val cap = (maxMb.trim().toLongOrNull() ?: 0L) * 1024L * 1024L
                    val expires = hours.trim().toIntOrNull() ?: 0
                    newTokenOpen = false
                    scope.launch {
                        runCatching { api.createWebhookToken(tokenName, path, cap, expires) }
                            .onSuccess { made ->
                                val curl = made.token?.curl ?: ""
                                createdCurl = curl
                                    .replace("\$KFILES_URL", api.baseUrl.trimEnd('/'))
                                    .replace("<token>", made.secret)
                                reload()
                            }
                            .onFailure { notice = context.getString(R.string.wh_could_not_create_token, reason(it)) }
                    }
                }
            },
            dismissButton = { KfBtn(context.getString(R.string.cancel)) { newTokenOpen = false } },
        )
    }

    createdCurl?.let { curl ->
        KfAlertDialog(
            onDismissRequest = { createdCurl = null },
            title = { Text(context.getString(R.string.wh_token_created), style = kfDisplay(17)) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(tokens.space2.dp)) {
                    Text(context.getString(R.string.wh_token_once), style = kfText())
                    Text(curl, style = kfMono11())
                    KfBtn(context.getString(R.string.wh_copy_curl), iconRes = R.drawable.kf_copy) {
                        clipboard.setText(AnnotatedString(curl))
                        notice = context.getString(R.string.wh_copied)
                    }
                }
            },
            confirmButton = { KfBtn(context.getString(R.string.wh_done), primary = true) { createdCurl = null } },
        )
    }

    curlFor?.let { token ->
        val curl = token.curl
            .replace("\$KFILES_URL", api.baseUrl.trimEnd('/'))
            .replace("<token>", "\u2026the token you saved\u2026")
        KfAlertDialog(
            onDismissRequest = { curlFor = null },
            title = { Text(token.name + " \u00b7 curl", style = kfDisplay(17)) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(tokens.space2.dp)) {
                    Text(context.getString(R.string.wh_curl_once), style = kfText())
                    Text(curl, style = kfMono11())
                    KfBtn(context.getString(R.string.wh_copy), iconRes = R.drawable.kf_copy) {
                        clipboard.setText(AnnotatedString(curl))
                        notice = context.getString(R.string.wh_copied)
                    }
                }
            },
            confirmButton = { KfBtn(context.getString(R.string.wh_close), primary = true) { curlFor = null } },
        )
    }

    logFor?.let { token ->
        KfAlertDialog(
            onDismissRequest = { logFor = null },
            title = { Text(context.getString(R.string.wh_hits_title, token.name), style = kfDisplay(17)) },
            text = {
                if (hits.isEmpty()) {
                    Text(context.getString(R.string.wh_no_hits), style = kfText())
                } else {
                    Column(verticalArrangement = Arrangement.spacedBy(tokens.space1.dp)) {
                        for (hit in hits.take(20)) {
                            Text(
                                relativeTime(hit.ts) + " \u00b7 " + (hit.filename ?: "\u2014") +
                                    " \u00b7 " + humanSize(hit.bytes) + " \u00b7 " + hit.status + " " + hit.result,
                                style = kfMono11(), maxLines = 2,
                            )
                        }
                    }
                }
            },
            confirmButton = { KfBtn(context.getString(R.string.wh_close), primary = true) { logFor = null } },
        )
    }

    deliveriesFor?.let { endpoint ->
        KfAlertDialog(
            onDismissRequest = { deliveriesFor = null },
            title = { Text(context.getString(R.string.wh_deliveries_title, endpoint.name), style = kfDisplay(17)) },
            text = {
                if (deliveries.isEmpty()) {
                    Text(context.getString(R.string.wh_nothing_delivered), style = kfText())
                } else {
                    Column(verticalArrangement = Arrangement.spacedBy(tokens.space1.dp)) {
                        for (delivery in deliveries.take(20)) {
                            Text(
                                relativeTime(delivery.createdAt) + " \u00b7 " + delivery.type +
                                    " \u00b7 \u00d7" + delivery.attempts + " \u00b7 " + delivery.state +
                                    (delivery.lastStatus?.let { " $it" } ?: ""),
                                style = kfMono11(), maxLines = 2,
                            )
                        }
                    }
                }
            },
            confirmButton = { KfBtn(context.getString(R.string.wh_close), primary = true) { deliveriesFor = null } },
        )
    }

    if (newEndpointOpen) {
        var name by remember { mutableStateOf("") }
        var url by remember { mutableStateOf("") }
        var events by remember { mutableStateOf("*") }
        KfAlertDialog(
            onDismissRequest = { newEndpointOpen = false },
            title = { Text(context.getString(R.string.wh_new_endpoint), style = kfDisplay(17)) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(tokens.space2.dp)) {
                    KfLabel(context.getString(R.string.wh_name))
                    KfInput(name, { name = it }, context.getString(R.string.wh_name_endpoint_hint), modifier = Modifier.fillMaxWidth())
                    KfLabel(context.getString(R.string.wh_url))
                    KfInput(url, { url = it }, context.getString(R.string.wh_url_hint), modifier = Modifier.fillMaxWidth())
                    KfLabel(context.getString(R.string.wh_events))
                    KfInput(events, { events = it }, context.getString(R.string.wh_events_hint), modifier = Modifier.fillMaxWidth())
                    Text(
                        context.getString(R.string.wh_events_list),
                        style = kfMono11(),
                    )
                }
            },
            confirmButton = {
                KfBtn(context.getString(R.string.wh_add), primary = true) {
                    val endpointName = name.trim().ifBlank { context.getString(R.string.wh_endpoint_default) }
                    val endpointUrl = url.trim()
                    val eventList = events.trim()
                    if (endpointUrl.isEmpty()) {
                        notice = context.getString(R.string.wh_url_required)
                    } else {
                        newEndpointOpen = false
                        scope.launch {
                            runCatching { api.createEndpoint(endpointName, endpointUrl, eventList) }
                                .onSuccess { secret ->
                                    createdSecret = secret
                                    reload()
                                }
                                .onFailure { notice = context.getString(R.string.wh_could_not_add_endpoint, reason(it)) }
                        }
                    }
                }
            },
            dismissButton = { KfBtn(context.getString(R.string.cancel)) { newEndpointOpen = false } },
        )
    }

    createdSecret?.let { secret ->
        KfAlertDialog(
            onDismissRequest = { createdSecret = null },
            title = { Text(context.getString(R.string.wh_endpoint_added), style = kfDisplay(17)) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(tokens.space2.dp)) {
                    Text(context.getString(R.string.wh_secret_once), style = kfText())
                    Text(secret, style = kfMono11())
                    KfBtn(context.getString(R.string.wh_copy_secret), iconRes = R.drawable.kf_copy) {
                        clipboard.setText(AnnotatedString(secret))
                        notice = context.getString(R.string.wh_copied)
                    }
                }
            },
            confirmButton = { KfBtn(context.getString(R.string.wh_done), primary = true) { createdSecret = null } },
        )
    }

    confirmToken?.let { token ->
        KfAlertDialog(
            onDismissRequest = { confirmToken = null },
            title = { Text(context.getString(R.string.wh_delete_token_title), style = kfDisplay(17)) },
            text = { Text(context.getString(R.string.wh_delete_token_body, token.prefix), style = kfText()) },
            confirmButton = {
                KfBtn(context.getString(R.string.wh_delete), danger = true, primary = true) {
                    confirmToken = null
                    scope.attempt({ notice = context.getString(R.string.wh_could_not_delete_token, it) }) {
                        api.deleteWebhookToken(token.id)
                        notice = context.getString(R.string.wh_token_deleted)
                        reload()
                    }
                }
            },
            dismissButton = { KfBtn(context.getString(R.string.cancel)) { confirmToken = null } },
        )
    }

    confirmEndpoint?.let { endpoint ->
        KfAlertDialog(
            onDismissRequest = { confirmEndpoint = null },
            title = { Text(context.getString(R.string.wh_delete_endpoint_title), style = kfDisplay(17)) },
            text = { Text(context.getString(R.string.wh_delete_endpoint_body), style = kfText()) },
            confirmButton = {
                KfBtn(context.getString(R.string.wh_delete), danger = true, primary = true) {
                    confirmEndpoint = null
                    scope.attempt({ notice = context.getString(R.string.wh_could_not_delete_endpoint, it) }) {
                        api.deleteEndpoint(endpoint.id)
                        notice = context.getString(R.string.wh_endpoint_deleted)
                        reload()
                    }
                }
            },
            dismissButton = { KfBtn(context.getString(R.string.cancel)) { confirmEndpoint = null } },
        )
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
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var stats by remember { mutableStateOf<StatsDto?>(null) }
    var notice by remember { mutableStateOf<String?>(null) }
    var accentOpen by remember { mutableStateOf(false) }
    // The name this phone gives the server when it claims a pairing code, and the name it
    // appears under in the server's paired devices. Nothing in the app could set it or show
    // it, so two phones paired from the same model were indistinguishable and neither could
    // be named.
    var deviceOpen by remember { mutableStateOf(false) }
    var deviceDraft by remember { mutableStateOf(prefs.deviceName) }

    fun api(): Api = Api(prefs.serverUrl, prefs.token)

    suspend fun loadStats() {
        runCatching { stats = api().stats() }
    }
    LaunchedEffect(Unit) { loadStats() }

    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState())
            .padding(start = tokens.space5.dp, end = tokens.space5.dp, top = tokens.space6.dp, bottom = 96.dp),
    ) {
        KfHeading(
            context.getString(R.string.settings_title),
            subtitle = context.getString(R.string.settings_subtitle),
            eyebrow = context.getString(R.string.settings_eyebrow),
        )

        notice?.let { Text(it, style = kfText(), color = tokens.muted, modifier = Modifier.padding(bottom = tokens.space2.dp)) }

        // ---- design ----
        val designs = remember(prefs.designsCache) { designsFromJson(prefs.designsCache) }
        // The same rule KFilesTheme uses, so a specimen is drawn in the light or dark
        // palette the app is actually in.
        val dark = when (prefs.theme) {
            "dark" -> true
            "light" -> false
            else -> isSystemInDarkTheme()
        }
        Text(context.getString(R.string.settings_design), style = kfDisplay(17), modifier = Modifier.padding(bottom = tokens.space3.dp))
        // Whatever the server sends, in the order it sends it. The list used to be two
        // names written here, which meant a design that arrived as tokens alone could
        // never appear on the phone.
        for ((id, dto) in designs) {
            val active = prefs.design == id
            // The card in use says so twice: its border takes the foreground colour, the
            // way the site rings the chosen design, and it carries an "In use" badge. A
            // plain card among plain cards told a person nothing about which design the
            // app is actually wearing.
            val shape = RoundedCornerShape(tokens.radiusLg.dp)
            Column(
                Modifier.padding(bottom = tokens.space2.dp).fillMaxWidth().clip(shape)
                    .background(tokens.surface)
                    .border(if (active) 2.dp else 1.dp, if (active) tokens.fg else tokens.line, shape)
                    .clickable { prefs.design = id; onChanged() }
                    .padding(tokens.space4.dp),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(tokens.space2.dp)) {
                    Text(dto.name.ifBlank { id }, style = kfDisplay(15))
                    if (active) KfBadge(context.getString(R.string.settings_in_use))
                }
                Text(dto.blurb ?: "", style = TextStyle(fontFamily = tokens.ui, fontSize = 12.sp), color = tokens.muted, modifier = Modifier.padding(top = tokens.space1.dp))
                // A design is a thing you look at, and this card used to ask a person to
                // read two paragraphs and then walk the whole app to see the difference.
                // The specimen below is drawn with the other design's own tokens: its
                // type, its radii, its accent. Nothing in it is pressable.
                DesignSpecimen(
                    tokens = tokensFor(
                        design = id,
                        dark = dark,
                        density = prefs.density,
                        scale = prefs.scale,
                        accent = prefs.accent,
                        designs = designs,
                    ),
                    modifier = Modifier.padding(top = tokens.space3.dp),
                )
            }
        }
        KfSettingRow(context.getString(R.string.settings_theme), context.getString(R.string.settings_theme_hint)) {
            KfSegmented(
                listOf(
                    "light" to context.getString(R.string.theme_light),
                    "dark" to context.getString(R.string.theme_dark),
                    "system" to context.getString(R.string.theme_system),
                ),
                prefs.theme,
            ) { prefs.theme = it; onChanged() }
        }
        KfSettingRow(context.getString(R.string.settings_neutral), context.getString(R.string.settings_neutral_hint)) {
            KfSegmented(
                listOf(
                    "zinc" to context.getString(R.string.scale_zinc),
                    "stone" to context.getString(R.string.scale_stone),
                    "neutral" to context.getString(R.string.scale_neutral),
                    "slate" to context.getString(R.string.scale_slate),
                ),
                prefs.scale,
            ) { prefs.scale = it; onChanged() }
        }
        KfSettingRow(context.getString(R.string.settings_accent), context.getString(R.string.settings_accent_hint)) {
            // A bare swatch is a square that does not look pressable and does not say
            // what it is. This is one bordered control, the same shape as the site's:
            // its label, the colour it will set, and the value in use.
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(tokens.space2.dp)) {
                Row(
                    Modifier.heightIn(min = 34.dp)
                        .clip(RoundedCornerShape(tokens.radius.dp))
                        .border(1.dp, tokens.line, RoundedCornerShape(tokens.radius.dp))
                        .clickable { accentOpen = true }
                        .padding(horizontal = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(tokens.space2.dp),
                ) {
                    Text(context.getString(R.string.settings_custom), style = kfMono11(), color = tokens.muted)
                    Box(
                        Modifier.size(tokens.space4.dp).clip(RoundedCornerShape(tokens.radiusSm.dp))
                            .background(parseAccent(prefs.accent) ?: tokens.accent)
                            .border(1.dp, tokens.line, RoundedCornerShape(tokens.radiusSm.dp)),
                    )
                    Text(
                        prefs.accent.ifBlank { context.getString(R.string.settings_design_default) },
                        style = kfMono11(), color = tokens.muted,
                    )
                }
                if (prefs.accent.isNotBlank()) {
                    KfBtn(context.getString(R.string.settings_reset)) { prefs.accent = ""; onChanged() }
                }
            }
        }
        KfSettingRow(context.getString(R.string.settings_density), context.getString(R.string.settings_density_hint)) {
            KfSegmented(
                listOf(
                    "comfortable" to context.getString(R.string.density_comfortable),
                    "compact" to context.getString(R.string.density_compact),
                ),
                prefs.density,
            ) { prefs.density = it; onChanged() }
        }
        KfSettingRow(context.getString(R.string.settings_motion), context.getString(R.string.settings_motion_hint)) {
            KfSegmented(
                listOf(
                    "auto" to context.getString(R.string.motion_follow),
                    "reduce" to context.getString(R.string.motion_reduce),
                ),
                prefs.reducedMotion,
            ) { prefs.reducedMotion = it; onChanged() }
        }

        Spacer(Modifier.height(28.dp))

        // ---- the screen the bar does not carry ----
        // Webhooks used to be here, reached from Settings because the bar did not carry it.
        // The bar carries it now, and Back from it goes to Files the way every primary tab
        // does, so a row here would lead somewhere Back does not return from: the site has
        // no such row either.
        Text(context.getString(R.string.settings_more), style = kfDisplay(17), modifier = Modifier.padding(bottom = tokens.space3.dp))
        KfCard {
            // The row opens as well as the button: on a phone the whole row is the
            // target people aim at, and the button alone is a small hit area.
            KfRow(last = true, onClick = { onOpen("backups") }) {
                Column(Modifier.weight(1f)) {
                    Text(context.getString(R.string.settings_backups), style = kfText())
                    Text(
                        context.getString(R.string.settings_backups_hint),
                        style = TextStyle(fontFamily = tokens.ui, fontSize = 12.sp), color = tokens.muted,
                    )
                }
                KfBtn(context.getString(R.string.settings_open)) { onOpen("backups") }
            }
        }

        Spacer(Modifier.height(28.dp))

        // ---- storage ----
        Text(context.getString(R.string.settings_storage), style = kfDisplay(17), modifier = Modifier.padding(bottom = tokens.space3.dp))
        KfCard {
            Column(Modifier.padding(tokens.space4.dp)) {
                val storage = stats?.storage
                for (chunk in listOf(
                    listOf(
                        context.getString(R.string.storage_files) to
                            (storage?.files?.toString() ?: context.getString(R.string.storage_dash)),
                        context.getString(R.string.storage_stored) to
                            (storage?.logicalBytes?.let { humanSize(it) } ?: context.getString(R.string.storage_dash)),
                    ),
                    listOf(
                        // The disk holds the trash too, until the retention clears it.
                        context.getString(R.string.storage_on_disk) to
                            (storage?.let { humanSize(it.storedBytes + it.trashBytes) } ?: context.getString(R.string.storage_dash)),
                        context.getString(R.string.storage_saved_by_dedup) to
                            (storage?.savedBytes?.let { humanSize(it) } ?: context.getString(R.string.storage_dash)),
                    ),
                )) {
                    Row(Modifier.fillMaxWidth().padding(bottom = tokens.space3.dp), horizontalArrangement = Arrangement.spacedBy(tokens.space4.dp)) {
                        for ((label, value) in chunk) {
                            Column(Modifier.weight(1f)) {
                                KfLabel(label, modifier = Modifier.padding(bottom = tokens.space1.dp))
                                Text(value, style = TextStyle(fontFamily = tokens.mono, fontSize = 15.sp), color = tokens.fg)
                            }
                        }
                    }
                }
            }
        }
        // Same sentence the site prints under the tiles, so the two clients explain
        // the same figure the same way.
        val trashBytes = stats?.storage?.trashBytes ?: 0
        if (trashBytes > 0) {
            Spacer(Modifier.height(tokens.space2.dp))
            Text(
                context.getString(
                    R.string.settings_on_disk_trash,
                    humanSize(trashBytes),
                    context.resources.getQuantityString(
                        R.plurals.trash_total,
                        stats?.storage?.trashFiles ?: 0,
                        stats?.storage?.trashFiles ?: 0,
                    ),
                ),
                style = if (tokens.statusMono) kfMono11() else kfText(), color = tokens.muted,
            )
        }

        val byType = stats?.byType.orEmpty()
        if (byType.isNotEmpty()) {
            Spacer(Modifier.height(tokens.space2.dp))
            KfCard {
                Column(Modifier.padding(tokens.space4.dp)) {
                    KfLabel(context.getString(R.string.storage_by_type), modifier = Modifier.padding(bottom = tokens.space2.dp))
                    for (type in byType) {
                        Row(Modifier.fillMaxWidth().padding(vertical = tokens.space1.dp)) {
                            Text(type.mime, style = TextStyle(fontFamily = tokens.mono, fontSize = 12.sp), color = tokens.fg, modifier = Modifier.weight(1f))
                            Text(
                                type.files.toString() + " \u00b7 " + humanSize(type.bytes),
                                style = TextStyle(fontFamily = tokens.mono, fontSize = 12.sp), color = tokens.muted,
                            )
                        }
                    }
                }
            }
        }

        Spacer(Modifier.height(28.dp))

        // ---- export and backup ----
        Text(context.getString(R.string.settings_export_section), style = kfDisplay(17), modifier = Modifier.padding(bottom = tokens.space1.dp))
        KfSettingRow(
            context.getString(R.string.settings_export_all),
            context.getString(R.string.settings_export_all_hint),
        ) {
            KfBtn(context.getString(R.string.settings_export_all), iconRes = R.drawable.kf_download) {
                scope.launch {
                    runCatching { api().exportAllBytes() }
                        .onSuccess { bytes ->
                            val where = runCatching { saveToDownloads(context, "kfiles-export.zip", bytes) }.getOrNull()
                            notice = if (where != null) {
                                context.getString(R.string.settings_exported)
                            } else {
                                context.getString(R.string.settings_export_failed_save)
                            }
                        }
                        .onFailure { notice = context.getString(R.string.settings_export_failed, reason(it)) }
                }
            }
        }
        KfSettingRow(
            context.getString(R.string.settings_backup_all),
            context.getString(R.string.settings_backup_all_hint),
        ) {
            KfBtn(context.getString(R.string.settings_backup_all), iconRes = R.drawable.kf_download) {
                scope.launch {
                    val estimate = runCatching { api().backupEstimate() }.getOrNull()
                    notice = if (estimate != null) {
                        context.getString(R.string.settings_backup_started_size, humanSize(estimate))
                    } else {
                        context.getString(R.string.settings_backup_started)
                    }
                    runCatching { api().backupAllBytes() }
                        .onSuccess { bytes ->
                            val where = runCatching { saveToDownloads(context, "kfiles-backup.zip", bytes) }.getOrNull()
                            notice = if (where != null) {
                                context.getString(R.string.settings_backup_saved)
                            } else {
                                context.getString(R.string.settings_backup_failed_save)
                            }
                        }
                        .onFailure { notice = context.getString(R.string.settings_backup_failed, reason(it)) }
                }
            }
        }

        Spacer(Modifier.height(28.dp))

        // ---- this device ----
        Text(context.getString(R.string.settings_this_device), style = kfDisplay(17), modifier = Modifier.padding(bottom = tokens.space1.dp))
        KfSettingRow(
            context.getString(R.string.settings_device_name),
            context.getString(R.string.settings_device_name_hint),
        ) {
            KfBtn(context.getString(R.string.settings_rename)) { deviceDraft = prefs.deviceName; deviceOpen = true }
        }
        Text(prefs.deviceName, style = kfMono11(), color = tokens.muted, modifier = Modifier.padding(bottom = tokens.space2.dp))
        if (deviceOpen) {
            KfAlertDialog(
                onDismissRequest = { deviceOpen = false },
                title = { Text(context.getString(R.string.settings_device_name), style = kfDisplay(17)) },
                text = {
                    Column(verticalArrangement = Arrangement.spacedBy(tokens.space2.dp)) {
                        KfLabel(context.getString(R.string.settings_device_name_label))
                        KfInput(
                            deviceDraft, { deviceDraft = it }, context.getString(R.string.settings_device_name_hint),
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                },
                confirmButton = {
                    KfBtn(context.getString(R.string.backup_save), primary = true) {
                        val next = deviceDraft.trim().ifBlank { android.os.Build.MODEL ?: "Android device" }
                        prefs.deviceName = next
                        deviceOpen = false
                        onChanged()
                        notice = context.getString(R.string.settings_device_saved, next)
                    }
                },
                dismissButton = { KfBtn(context.getString(R.string.cancel)) { deviceOpen = false } },
            )
        }

        Spacer(Modifier.height(28.dp))

        // ---- danger zone ----
        Text(context.getString(R.string.settings_danger), style = kfDisplay(17), modifier = Modifier.padding(bottom = tokens.space1.dp))
        KfSettingRow(context.getString(R.string.empty_trash), context.getString(R.string.settings_empty_trash_hint)) {
            KfBtn(context.getString(R.string.empty_trash), danger = true) {
                scope.launch {
                    runCatching { api().emptyTrash() }
                        .onSuccess { notice = context.getString(R.string.trash_emptied) }
                        .onFailure { notice = context.getString(R.string.could_not_empty_trash, reason(it)) }
                }
            }
        }
        KfSettingRow(context.getString(R.string.settings_unpair), context.getString(R.string.settings_unpair_hint)) {
            KfBtn(context.getString(R.string.settings_unpair_action), danger = true) { onSignOut() }
        }
        KfSettingRow(context.getString(R.string.settings_camera_backup), context.getString(R.string.settings_camera_backup_hint)) {
            KfBtn(context.getString(R.string.backup_now)) { onBackupNow() }
        }
        Spacer(Modifier.height(tokens.space3.dp))
        Text(context.getString(R.string.settings_server, prefs.serverUrl), style = kfMono11())
    }

    if (accentOpen) {
        var hex by remember { mutableStateOf(prefs.accent.ifBlank { "#18181B" }) }
        // The site uses the system colour picker. Android has none in Compose, so
        // this is a small set of accents plus a hex field, and it stores the same
        // value the site stores, so a colour set on one client shows on the other.
        val swatches = listOf("#18181B", "#1C1917", "#B42318", "#1B6B33", "#1D4ED8", "#8A5300", "#6D28D9", "#0E7490")
        KfAlertDialog(
            onDismissRequest = { accentOpen = false },
            title = { Text(context.getString(R.string.settings_accent), style = kfDisplay(17)) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    // Eight swatches with nothing saying which one is the accent in use left
                    // a person reading the hex to find out. The one that matches the field
                    // carries a 2dp ring in the foreground colour and the app's check glyph.
                    for (row in listOf(swatches.take(4), swatches.drop(4))) {
                        Row(horizontalArrangement = Arrangement.spacedBy(tokens.space2.dp)) {
                            for (swatch in row) {
                                val inUse = hex.trim().equals(swatch, ignoreCase = true)
                                Box(
                                    Modifier.size(32.dp).clip(RoundedCornerShape(tokens.radius.dp))
                                        .background(parseAccent(swatch) ?: tokens.accent)
                                        .border(
                                            if (inUse) 2.dp else 1.dp,
                                            if (inUse) tokens.fg else tokens.line,
                                            RoundedCornerShape(tokens.radius.dp),
                                        )
                                        .clickable { hex = swatch },
                                    contentAlignment = Alignment.Center,
                                ) {
                                    if (inUse) {
                                        Icon(
                                            painterResource(R.drawable.kf_check),
                                            contentDescription = context.getString(R.string.settings_accent_in_use),
                                            tint = tokens.surface, modifier = Modifier.size(14.dp),
                                        )
                                    }
                                }
                            }
                        }
                    }
                    KfLabel(context.getString(R.string.settings_hex))
                    KfInput(hex, { hex = it }, "#18181B", modifier = Modifier.fillMaxWidth())
                }
            },
            confirmButton = {
                KfBtn(context.getString(R.string.settings_use_colour), primary = true) {
                    val chosen = hex.trim()
                    accentOpen = false
                    if (chosen.isBlank() || parseAccent(chosen) != null) {
                        prefs.accent = chosen
                        onChanged()
                    } else {
                        notice = context.getString(R.string.settings_not_a_colour)
                    }
                }
            },
            dismissButton = { KfBtn(context.getString(R.string.cancel)) { accentOpen = false } },
        )
    }
}

@Composable
fun DevicesList(devices: List<DeviceDto>) {
    val tokens = LocalTokens.current
    val context = LocalContext.current
    Column {
        devices.forEach { device ->
            Row(Modifier.fillMaxWidth().padding(vertical = tokens.space2.dp)) {
                Text(device.name, Modifier.weight(1f))
                Text(platformLabel(context, device.platform), style = MaterialTheme.typography.labelSmall, color = LocalTokens.current.muted)
            }
            Divider(color = LocalTokens.current.line)
        }
    }
}

/**
 * One card in the grid: the site's kf-grid-card, a 4:3 tile with the file's
 * thumbnail or its glyph, then the name and a mono second line.
 */
@Composable
private fun KfGridCard(
    name: String,
    sub: String,
    iconRes: Int,
    thumbUrl: String?,
    token: String?,
    onClick: () -> Unit,
) {
    val t = LocalTokens.current
    Column(
        Modifier
            .clip(RoundedCornerShape(t.radiusLg.dp))
            .background(t.surface)
            .border(1.dp, t.line, RoundedCornerShape(t.radiusLg.dp))
            .clickable(onClick = onClick),
    ) {
        // One surface, not a grey media panel with a white strip under it. The site's
        // kf-thumb is surface-2 in the stylesheet, but the site's card samples as a
        // single white surface with the hairline as its only edge, and that is what
        // the app has to look like: measured 255,255,255 across the site card against
        // 245,245,244 here.
        Box(
            Modifier.fillMaxWidth().aspectRatio(4f / 3f).background(t.surface),
            contentAlignment = Alignment.Center,
        ) {
            if (thumbUrl != null) {
                AsyncImage(
                    model = ImageRequest.Builder(LocalContext.current).data(thumbUrl)
                        .addHeader("Authorization", "Bearer " + (token ?: ""))
                        .crossfade(true)
                        .build(),
                    contentDescription = null,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier.fillMaxSize(),
                )
            } else {
                Icon(painterResource(iconRes), contentDescription = null, tint = t.muted, modifier = Modifier.size(22.dp))
            }
        }
        Column(Modifier.padding(t.space2.dp)) {
            Text(name, style = kfText().copy(fontSize = 12.sp), maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(sub, style = kfMono11(), maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
    }
}

/**
 * How much of a text file the viewer reads.
 *
 * It read the whole file and laid every character out in one Text. A 5 MB log is five
 * million characters for Compose to measure and draw, which is a stall rather than a
 * viewer, and nothing on screen said the file was long: the run that released this
 * checked the text viewer with a four-word file only. The first 256 KB, at most 2000
 * lines, are what is shown now, with a line above that says how much of the file that is.
 */
private const val PREVIEW_BYTES = 256 * 1024
private const val PREVIEW_LINES = 2000
// How long the "Opening <file>…" line stays even when the file arrives instantly.
private const val PDF_OPENING_MS = 1200L
// How long a page may take to draw before the screen stops saying it is drawing. A page of a
// normal document draws in well under a second on this emulator; ten is the point where waiting
// longer tells a person nothing except that the app is stuck.
private const val PDF_DRAW_STALL_MS = 10_000L

/** What the app can show rather than describe. */
private fun isImage(file: FileDto): Boolean = file.mime.startsWith("image/")

private fun isText(file: FileDto): Boolean {
    if (file.mime.startsWith("text/")) return true
    val name = file.name.lowercase()
    return listOf(".md", ".csv", ".json", ".txt", ".log", ".yml", ".yaml", ".toml", ".sh", ".kt", ".ts", ".js")
        .any { name.endsWith(it) }
}

/** A PDF: the app draws its pages itself rather than handing it to another app. */
private fun isPdf(file: FileDto): Boolean =
    file.mime == "application/pdf" || file.name.lowercase().endsWith(".pdf")

/**
 * A failure sentence, built so that a bad format string cannot take the process down.
 *
 * The PDF page-failed sentence takes a page number and a count, and the shared renderer passes
 * the file name first: that mismatch reached a phone as a crash at the moment a page failed to
 * draw, which is the worst possible moment to lose the app. The format is tried, and if it does
 * not fit the sentence says so plainly instead of dying.
 */
private fun failureSentence(context: android.content.Context, res: Int, name: String, args: Array<out Any>): String =
    try {
        context.getString(res, name, *args)
    } catch (e: Throwable) {
        android.util.Log.e("KFilesPdf", "the failure sentence itself could not be built", e)
        context.getString(R.string.files_preview_failed_generic, name)
    }

private fun previewable(file: FileDto): Boolean = isImage(file) || isText(file) || isPdf(file)

/**
 * What the viewer has to show for an image, and why when it cannot.
 *
 * The old viewer handed the URL to an image library and, on any error at all, printed
 * "It may not be an image" - a claim about the file the app had never established. Run
 * 52441205867 showed a good seeded photo over that sentence. The app now fetches the
 * bytes itself, so it knows which of three things happened: the server did not send
 * them, they arrived and are not an image this app draws, or they arrived as an image
 * and the decoder refused them. Each gets its own sentence, and none of them blames a
 * file for a failure the app cannot attribute.
 */
sealed interface PreviewImage {
    data object Loading : PreviewImage
    class Drawn(val bitmap: Bitmap) : PreviewImage
    class NotDrawn(val sentence: Int, val args: Array<out Any> = emptyArray()) : PreviewImage
}

/**
 * Whether a decoded bitmap can put anything on the screen at all.
 *
 * Zero-sized bitmaps are empty by definition. A bitmap whose every sampled pixel is fully
 * transparent draws the same nothing, so a grid of samples decides it, and the grid is 32 by 32:
 * one thousand and twenty-four reads on a failure path, which is cheaper than photographing a
 * blank screen and calling it a picture.
 *
 * The first version sampled 8 by 8 - sixty-four pixels - and that is a limit worth writing down
 * rather than leaving implied: a detail smaller than a thirty-second of the image's width or
 * height can sit between two samples, and a picture with one small opaque mark on a large
 * transparent canvas would be called empty. At 32 by 32 the miss needs a detail under ~3% of the
 * image in each direction. What this cannot do is prove a picture is visible; it can only say
 * there is nothing to see. A bitmap that cannot be read at all keeps the old answer, because
 * failing to inspect it is not evidence that it draws nothing.
 */
private fun drawsSomething(bitmap: Bitmap): Boolean {
    if (bitmap.width < 1 || bitmap.height < 1) return false
    return runCatching {
        val cols = 32
        val rows = 32
        for (row in 0 until rows) {
            val y = (row * (bitmap.height - 1)) / (rows - 1).coerceAtLeast(1)
            for (col in 0 until cols) {
                val x = (col * (bitmap.width - 1)) / (cols - 1).coerceAtLeast(1)
                if (bitmap.getPixel(x, y) ushr 24 != 0) return@runCatching true
            }
        }
        false
    }.getOrDefault(true)
}

/** Fetches and decodes one image for the viewer. Never throws: every failure is a state. */
private suspend fun loadPreviewImage(file: FileDto, api: Api): PreviewImage {
    val bytes = try {
        api.fileBytes(file.id)
    } catch (e: Api.ApiException) {
        return PreviewImage.NotDrawn(R.string.files_preview_fetch_failed_status, arrayOf(e.status))
    } catch (e: Exception) {
        return PreviewImage.NotDrawn(R.string.files_preview_fetch_failed)
    }
    if (bytes.isEmpty()) return PreviewImage.NotDrawn(R.string.files_preview_fetch_failed)
    val decoded = withContext(Dispatchers.IO) {
        try {
            BitmapFactory.decodeByteArray(bytes, 0, bytes.size)
        } catch (e: OutOfMemoryError) {
            null
        } catch (e: Exception) {
            null
        }
    }
    // A bitmap is not a picture. A file cut short can decode into a bitmap with no pixels in
    // it, and the viewer drew it: an empty white page with the file's name above it and no
    // sentence, which is the one thing the three sentences exist to prevent (run 53019795108,
    // file-truncated-preview.png - 120 bytes of a JPEG named .png, open, blank, silent).
    if (decoded != null) {
        // Two different facts, two different sentences. A decoder that refused is not the same
        // as a file that decoded perfectly and has nothing visible in it: telling someone their
        // image could not be decoded when it decoded exactly as it was written is a false
        // sentence about their file.
        return if (drawsSomething(decoded)) PreviewImage.Drawn(decoded)
        else PreviewImage.NotDrawn(R.string.files_preview_nothing_visible)
    }
    // The bytes are here and the decoder said no. Which sentence is honest depends on
    // what the bytes are, not on what the name says.
    return if (ImageSniff.looksLikeImage(bytes)) {
        PreviewImage.NotDrawn(R.string.files_preview_decode_failed)
    } else {
        PreviewImage.NotDrawn(R.string.files_preview_not_an_image)
    }
}

/**
 * A PDF opened for the viewer, one page at a time.
 *
 * The platform's own renderer draws the pages, so nothing is handed to another app and no
 * service is asked: the file arrives over the same authenticated request as any other, is
 * written to the cache, and is drawn here. It closes the renderer and deletes the copy when
 * the viewer goes away, because a viewer that leaves a temp file per PDF behind is a cache
 * that grows forever.
 */
class PdfDoc(
    private val copy: File,
    private val renderer: PdfRenderer,
    // Held, not just passed: PdfRenderer reads through this descriptor for the life of the
    // document, and a ParcelFileDescriptor that nothing references is closed by its own
    // finalizer. The run that showed "Drawing page 1 of 2…" for ever is what that looks like
    // from outside - the document opened, its page count was right, and then drawing failed.
    private val descriptor: ParcelFileDescriptor,
) {
    val pageCount: Int = renderer.pageCount

    // A document can be abandoned while a page is being drawn: Try again replaces the whole
    // document, and closing it under the platform's native render is the one thing here that
    // could take the process down. So the close is deferred until the render in flight returns,
    // and a document with nothing in flight closes at once.
    private var rendering = 0
    private var pendingClose = false
    private var closed = false

    @Synchronized
    private fun closeWhenIdle() {
        if (closed) return
        if (rendering > 0) {
            pendingClose = true
            android.util.Log.e("KFilesPdf", "the previous document is closed when its page render returns")
        } else {
            android.util.Log.e("KFilesPdf", "the previous document is closed now")
            close()
        }
    }

    /** Drop this document: now if nothing is drawing, otherwise the moment the drawing returns. */
    fun drop() = closeWhenIdle()

    /**
     * Hold the document open from the moment a render is scheduled, not from the moment it starts.
     *
     * Between setting the state that carries this document and the drawing coroutine actually
     * entering render(), the counter was still zero - so a composition that went away in that
     * window dropped the document and the render then failed with "Already closed", which is
     * exactly what the evidence run photographed as "page 1 of 2 could not be drawn". Pinning
     * before the launch closes that window.
     */
    fun pin() {
        synchronized(this) { rendering++ }
    }

    fun unpin() {
        val closeNow = synchronized(this) {
            rendering--
            if (rendering == 0 && pendingClose) {
                pendingClose = false
                true
            } else {
                false
            }
        }
        if (closeNow) close()
    }

    fun render(index: Int, targetWidth: Int): Bitmap {
        val page = renderer.openPage(index)
        try {
            val height = (targetWidth.toFloat() * page.height / page.width).toInt().coerceAtLeast(1)
            val bitmap = Bitmap.createBitmap(targetWidth, height, Bitmap.Config.ARGB_8888)
            // A PDF page has no background of its own, and a bitmap starts transparent: the
            // page is drawn onto white, which is what the page is.
            bitmap.eraseColor(android.graphics.Color.WHITE)
            page.render(bitmap, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)
            return bitmap
        } finally {
            page.close()
        }
    }

    @Synchronized
    fun close() {
        if (closed) return
        closed = true
        runCatching { renderer.close() }
        runCatching { descriptor.close() }
        runCatching { copy.delete() }
    }
}

/** What the viewer has for a PDF: the open document, or the reason it could not open it. */
sealed interface PdfPreview {
    data object Loading : PdfPreview
    class Open(val doc: PdfDoc) : PdfPreview
    class NotDrawn(val sentence: Int, val args: Array<out Any> = emptyArray()) : PdfPreview
}

/**
 * Fetches a PDF and opens it for drawing. Never throws: a file the platform's renderer will
 * not open is a sentence on the screen, not a crash, and it is a different sentence from a
 * file the server did not send.
 */
private suspend fun loadPdf(file: FileDto, api: Api, cacheDir: File): PdfPreview {
    val bytes = try {
        api.fileBytes(file.id)
    } catch (e: Api.ApiException) {
        return PdfPreview.NotDrawn(R.string.files_preview_fetch_failed_status, arrayOf(e.status))
    } catch (e: Exception) {
        return PdfPreview.NotDrawn(R.string.files_preview_fetch_failed)
    }
    if (bytes.isEmpty()) return PdfPreview.NotDrawn(R.string.files_preview_fetch_failed)
    return withContext(Dispatchers.IO) {
        val copy = try {
            File.createTempFile("preview", ".pdf", cacheDir)
        } catch (e: Exception) {
            return@withContext PdfPreview.NotDrawn(R.string.files_preview_pdf_failed)
        }
        try {
            copy.writeBytes(bytes)
            val pfd = ParcelFileDescriptor.open(copy, ParcelFileDescriptor.MODE_READ_ONLY)
            val renderer = try {
                PdfRenderer(pfd)
            } catch (e: Exception) {
                runCatching { pfd.close() }
                copy.delete()
                return@withContext PdfPreview.NotDrawn(R.string.files_preview_pdf_failed)
            }
            if (renderer.pageCount < 1) {
                // A document with no pages cannot be drawn, and rendering page 0 of it would
                // throw: the viewer would sit on "Loading the file" for ever.
                runCatching { renderer.close() }
                copy.delete()
                return@withContext PdfPreview.NotDrawn(R.string.files_preview_pdf_failed)
            }
            PdfPreview.Open(PdfDoc(copy, renderer, pfd))
        } catch (e: Exception) {
            runCatching { copy.delete() }
            PdfPreview.NotDrawn(R.string.files_preview_pdf_failed)
        }
    }
}

/**
 * The file itself, full screen, drawn in the app's own window.
 *
 * The web client opens an image or a text file in the page; the app could only list a
 * file's facts and download it, so looking at a photo meant downloading it and leaving the
 * app. An image is drawn to fit and can be pinched up to 6x; a text file is read from the
 * server and shown in the mono face, scrollable.
 *
 * It is an overlay rather than a Dialog for a measured reason: a full-screen dialog paints
 * its own decor behind the system bars, so the viewer came out with a grey band over the
 * status bar and another over the navigation bar whatever the dialog's properties said
 * (runs 52226604863 and 52241437337). And an image that cannot be drawn says so instead of
 * leaving an empty screen: the evidence run seeded 240 KB of random bytes under a .jpg name
 * and the viewer showed a header, a close button and nothing else.
 */
@Composable
fun FilePreview(file: FileDto, api: Api, prefs: Prefs, onDismiss: () -> Unit) {
    val t = LocalTokens.current
    val context = LocalContext.current
    var scale by remember(file.id) { mutableStateOf(1f) }
    var pan by remember(file.id) { mutableStateOf(Offset.Zero) }
    var text by remember(file.id) { mutableStateOf<String?>(null) }
    var totalBytes by remember(file.id) { mutableStateOf(0L) }
    var cutShort by remember(file.id) { mutableStateOf(false) }
    var failed by remember(file.id) { mutableStateOf(false) }
    var attempt by remember(file.id) { mutableStateOf(0) }
    var drawn by remember(file.id) { mutableStateOf<PreviewImage>(PreviewImage.Loading) }
    // The viewer could show a file and nothing else: no way to keep it, no way to see what it
    // is, only Close. A photo you are looking at is the one thing you might want to save, so
    // the save lives here now, on the same path the sheet uses.
    var saved by remember(file.id) { mutableStateOf<String?>(null) }
    val scope = rememberCoroutineScope()
    suspend fun download() {
        val bytes = runCatching { api.fileBytes(file.id) }.getOrNull()
        val where = bytes?.let { runCatching { saveToDownloads(context, file.name, it) }.getOrNull() }
        saved = if (where != null) context.getString(R.string.files_saved, file.name)
        else context.getString(R.string.files_could_not_save, file.name)
    }
    var pdf by remember(file.id) { mutableStateOf<PdfPreview>(PdfPreview.Loading) }
    var page by remember(file.id) { mutableStateOf(0) }
    var pageBitmap by remember(file.id) { mutableStateOf<Bitmap?>(null) }
    // True while a page is taking longer than it should. The sentence changes; the render is
    // not cancelled, so a page that does arrive is drawn rather than thrown away.
    var stalled by remember(file.id) { mutableStateOf(false) }
    // The page is drawn at the window's own width: a page rendered at a fixed 1080 would be
    // soft on a wide window and wasteful on a phone.
    val renderWidth = with(LocalDensity.current) {
        LocalConfiguration.current.screenWidthDp.dp.roundToPx()
    }.coerceIn(480, 2000)

    LaunchedEffect(file.id, attempt) {
        if (isImage(file)) {
            drawn = PreviewImage.Loading
            drawn = loadPreviewImage(file, api)
        }
        if (isPdf(file)) {
            // Try again replaces the document. The one being replaced is dropped here rather
            // than left to a leak: drop() closes it now, or as soon as the page render that is
            // still running returns, and says which of the two happened in the log.
            (pdf as? PdfPreview.Open)?.doc?.drop()
            pageBitmap = null
            stalled = false
            pdf = PdfPreview.Loading
            page = 0
            val started = System.currentTimeMillis()
            val loaded = loadPdf(file, api, context.cacheDir)
            // A line that appears for two hundred milliseconds is a flicker, not an explanation:
            // the sentence saying the file is opening is held long enough to be read, and a run
            // can photograph the state instead of racing it.
            val shown = System.currentTimeMillis() - started
            if (shown < PDF_OPENING_MS) delay(PDF_OPENING_MS - shown)
            pdf = loaded
        }
    }

    LaunchedEffect(pdf, page, renderWidth) {
        val open = pdf as? PdfPreview.Open ?: return@LaunchedEffect
        val wanted = page.coerceIn(0, open.doc.pageCount - 1)
        // A render that throws used to be swallowed by runCatching{}.getOrNull(), which left the
        // viewer saying "Drawing page 1 of 2…" for ever with no page and nothing in the log: run
        // 52897449972 photographed exactly that. A failure now says so on the screen, offers the
        // same Try again the other failures do, and puts the reason in logcat where the evidence
        // run can read it.
        // "Drawing page 1 of 2…" is a claim that work is happening, so it may not stay on the
        // screen for ever when the work stops happening: a render that neither finishes nor
        // throws leaves a person waiting with no reason, which is the same fault as a spinner
        // with no words. The drawing runs in its own coroutine and this one waits a bounded
        // time for it; the deadline wins, the screen says it is stuck, and the render that is
        // still running is not waited for.
        var settled = false
        open.doc.pin()
        val drawing = launch(Dispatchers.IO) {
          try {
            val result = try {
                open.doc.render(wanted, renderWidth)
            } catch (e: Throwable) {
                android.util.Log.e("KFilesPdf", "could not draw page ${wanted + 1} of ${open.doc.pageCount}", e)
                // The log is not a reliable channel for this: logcat rotates, and two runs
                // photographed "page 1 of 2 could not be drawn" with no reason in a whole-buffer
                // capture taken minutes later. The stack goes into the app's own cache as well,
                // where the evidence run can read it with run-as however long the run takes.
                runCatching {
                    java.io.File(context.cacheDir, "pdf-error.txt").writeText(
                        "page ${wanted + 1} of ${open.doc.pageCount}\n" +
                            android.util.Log.getStackTraceString(e),
                    )
                }
                null
            }
            withContext(Dispatchers.Main) {
                if (!settled) {
                    settled = true
                    if (result == null) {
                        pdf = PdfPreview.NotDrawn(
                            R.string.files_preview_pdf_page_failed,
                            arrayOf(wanted + 1, open.doc.pageCount),
                        )
                    } else {
                        pageBitmap = result
                        stalled = false
                    }
                }
            }
          } finally {
            open.doc.unpin()
          }
        }
        delay(PDF_DRAW_STALL_MS)
        if (!settled) {
            // Not cancelled, and the document is not closed: a page that arrives after this
            // point is drawn, and the sentence goes away with it. Cancelling would have left the
            // render running with nothing listening, and closing the document under a native
            // render that is still going is the one thing here that could take the process down.
            stalled = true
            android.util.Log.e(
                "KFilesPdf",
                "page ${wanted + 1} of ${open.doc.pageCount} has not drawn within ${PDF_DRAW_STALL_MS} ms; still drawing",
            )
        }
    }

    // The renderer and the cache copy belong to the viewer, so they go when it does - and the
    // effect is keyed on the document, not on the file id. Keyed on the id it captured the value
    // the state had at first composition, which was Loading, so nothing was ever closed: the
    // renderer and the temp file would have leaked on every retry and every file.
    // Rule, both directions: an effect captures the value it will dispose and drops that value,
    // never the state. Reading the state at dispose time closes whatever is on screen by then -
    // here the document the render had just been handed, so every open killed its own first page
    // with "Already closed". The mirror mistake is the same bug: capturing too little closes
    // nothing and leaks. The capture below is what makes the effect own exactly one document.
    DisposableEffect(pdf) {
        val held = pdf
        onDispose {
            // Same rule as the reload: never close under a live render, and never leak either -
            // drop() decides which of the two applies and logs it.
            (held as? PdfPreview.Open)?.doc?.drop()
        }
    }

    LaunchedEffect(file.id) {
        if (!isImage(file)) {
            runCatching { api.fileBytes(file.id) }
                .onSuccess { bytes ->
                    totalBytes = bytes.size.toLong()
                    val kept = if (bytes.size > PREVIEW_BYTES) bytes.copyOf(PREVIEW_BYTES) else bytes
                    var body = String(kept, Charsets.UTF_8)
                    // The cut can land inside a character, and the half that was kept
                    // draws as a replacement mark, so it goes.
                    if (kept.size < bytes.size) body = body.trimEnd { it == '\uFFFD' }
                    val lines = body.lineSequence().take(PREVIEW_LINES).toList()
                    cutShort = kept.size < bytes.size || lines.size >= PREVIEW_LINES
                    text = lines.joinToString("\n")
                }
                .onFailure { failed = true }
        }
    }

    Box(Modifier.fillMaxSize().background(t.bg)) {
        Column(Modifier.fillMaxSize().systemBarsPadding().padding(t.space3.dp)) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                KfFileName(file.name, modifier = Modifier.weight(1f))
                KfIconBtn(
                    R.drawable.kf_download,
                    context.getString(R.string.files_download),
                    size = 18,
                ) { scope.launch { download() } }
                KfIconBtn(
                    R.drawable.kf_close,
                    context.getString(R.string.files_close),
                    size = 18,
                ) { onDismiss() }
            }
            // What the thing is, under its name. The viewer knew the file it was holding and
            // said none of it: not the size, not when it changed. A person deciding whether to
            // keep a photo or send it on had to leave the viewer to find out how big it was.
            Text(
                humanSize(file.size) + " \u00b7 " + relativeTimeCompact(file.updatedAt),
                style = kfMono11(), color = t.muted, modifier = Modifier.padding(top = t.space1.dp),
            )
            // The save's answer, where the save was asked for.
            saved?.let { Text(it, style = kfMono11(), color = t.muted, modifier = Modifier.padding(top = t.space1.dp)) }
            Spacer(Modifier.height(t.space2.dp))
            when {
                failed -> Text(context.getString(R.string.files_preview_failed, file.name), style = kfText())
                isImage(file) -> Box(
                    Modifier.fillMaxSize().clipToBounds().pointerInput(file.id) {
                        detectTransformGestures { _, move, zoom, _ ->
                            scale = (scale * zoom).coerceIn(1f, 6f)
                            pan = if (scale <= 1.01f) Offset.Zero else pan + move
                        }
                    },
                    contentAlignment = Alignment.Center,
                ) {
                    when (val state = drawn) {
                        PreviewImage.Loading -> Text(
                            context.getString(R.string.files_preview_loading),
                            style = kfText(),
                        )
                        is PreviewImage.Drawn -> Image(
                            bitmap = state.bitmap.asImageBitmap(),
                            contentDescription = file.name,
                            contentScale = ContentScale.Fit,
                            modifier = Modifier.fillMaxSize().graphicsLayer {
                                scaleX = scale
                                scaleY = scale
                                translationX = pan.x
                                translationY = pan.y
                            },
                        )
                        is PreviewImage.NotDrawn -> Column(
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(t.space2.dp),
                        ) {
                            Text(
                                failureSentence(context, state.sentence, file.name, state.args),
                                style = kfText(),
                            )
                            KfBtn(
                                context.getString(R.string.files_preview_retry),
                                onClick = { attempt += 1 },
                            )
                        }
                    }
                }
                isPdf(file) -> Column(
                    Modifier.fillMaxSize(),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    val state = pdf
                    val bitmap = pageBitmap
                    if (state is PdfPreview.NotDrawn) {
                        Text(
                            failureSentence(context, state.sentence, file.name, state.args),
                            style = kfText(),
                        )
                        Spacer(Modifier.height(t.space2.dp))
                        KfBtn(
                            context.getString(R.string.files_preview_retry),
                            onClick = { attempt += 1 },
                        )
                    } else if (bitmap == null) {
                        // Two different waits, said in two different sentences. The file is
                        // arriving, or the renderer has it and is drawing the page: "Loading
                        // the file…" for both told a person nothing about a long PDF, and the
                        // count is known as soon as the document is open.
                        val opened = state as? PdfPreview.Open
                        Text(
                            when {
                                opened == null -> context.getString(R.string.files_preview_pdf_opening, file.name)
                                stalled -> context.getString(
                                    R.string.files_preview_pdf_stuck,
                                    page + 1, opened.doc.pageCount,
                                )
                                else -> context.getString(
                                    R.string.files_preview_pdf_drawing,
                                    page + 1, opened.doc.pageCount,
                                )
                            },
                            style = kfText(),
                        )
                        if (stalled) {
                            Spacer(Modifier.height(t.space2.dp))
                            KfBtn(
                                context.getString(R.string.files_preview_retry),
                                onClick = { attempt += 1 },
                            )
                        }
                    } else {
                        val count = (state as? PdfPreview.Open)?.doc?.pageCount ?: 1
                        Box(Modifier.weight(1f).fillMaxWidth().clipToBounds(), contentAlignment = Alignment.Center) {
                            Image(
                                bitmap = bitmap.asImageBitmap(),
                                contentDescription = file.name,
                                contentScale = ContentScale.Fit,
                                modifier = Modifier.fillMaxSize(),
                            )
                        }
                        // A page counter and the two buttons only exist when there is more than
                        // one page: one page is the whole document and a pager for it is noise.
                        if (count > 1) {
                            Row(
                                Modifier.fillMaxWidth().padding(top = t.space2.dp),
                                horizontalArrangement = Arrangement.spacedBy(t.space2.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                KfBtn(
                                    context.getString(R.string.files_preview_previous_page),
                                    modifier = Modifier.weight(1f),
                                    center = true,
                                ) { if (page > 0) page -= 1 }
                                Text(
                                    context.getString(R.string.files_preview_page, page + 1, count),
                                    style = kfMono11(),
                                )
                                KfBtn(
                                    context.getString(R.string.files_preview_next_page),
                                    modifier = Modifier.weight(1f),
                                    center = true,
                                ) { if (page < count - 1) page += 1 }
                            }
                        }
                    }
                }
                else -> Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
                    if (cutShort) {
                        Text(
                            context.getString(
                                R.string.files_preview_truncated,
                                humanSize(PREVIEW_BYTES.toLong()),
                                humanSize(totalBytes),
                            ),
                            style = kfMono11(),
                        )
                        Spacer(Modifier.height(t.space2.dp))
                    }
                    val body = text
                    Text(
                        when {
                            body == null -> context.getString(R.string.files_preview_loading)
                            body.isEmpty() -> context.getString(R.string.files_preview_empty)
                            else -> body
                        },
                        style = kfMono11(),
                    )
                }
            }
        }
    }
}
