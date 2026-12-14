package com.kokofiles.app.ui

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.provider.Settings
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import androidx.camera.core.Preview
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalLifecycleOwner
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.content.ContextCompat
import com.google.zxing.BarcodeFormat
import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.MultiFormatReader
import com.google.zxing.NotFoundException
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.common.HybridBinarizer
import com.kokofiles.app.R
import com.kokofiles.app.ui.theme.LocalTokens
import kotlinx.coroutines.delay

/**
 * Reads the pairing QR the web client shows on its Connect screen.
 *
 * CameraX runs the preview and the frame analysis; zxing core does the decode.
 * That pair is deliberate: zxing core is pure Java with no Google Play Services,
 * so the scan works on a phone with no Google account, which a self-hosted file
 * server cannot assume. ML Kit's barcode scanner would be less glue code but it
 * either bundles a model or needs Play Services at runtime.
 *
 * Every way this can fail says which one it was. A silent camera view that never
 * reads anything is the failure that wastes someone's afternoon.
 */
@Composable
fun QrScanner(onCode: (String) -> Unit, onClose: () -> Unit) {
    val tokens = LocalTokens.current
    val context = LocalContext.current
    val hasCamera = remember {
        context.packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY)
    }
    var granted by remember {
        mutableStateOf(
            ContextCompat.checkSelfPermission(context, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED,
        )
    }
    var asked by remember { mutableStateOf(false) }
    var decoded by remember { mutableStateOf(false) }
    var timedOut by remember { mutableStateOf(false) }
    var attempt by remember { mutableStateOf(0) }

    val permission = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { ok ->
        granted = ok
    }

    // Ask once, on arrival, rather than waiting for a tap: the user already chose
    // to scan, and the explanation is on the screen behind the system prompt.
    LaunchedEffect(Unit) {
        if (hasCamera && !granted && !asked) {
            asked = true
            permission.launch(Manifest.permission.CAMERA)
        }
    }

    // A camera that never finds a code is a real outcome, so it gets a message and
    // a way to try again instead of an endless preview.
    LaunchedEffect(granted, attempt) {
        if (granted) {
            timedOut = false
            delay(25_000)
            if (!decoded) timedOut = true
        }
    }

    Column(
        Modifier.fillMaxWidth().padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(context.getString(R.string.qr_scan_title), style = kfDisplay(17))
        Text(
            context.getString(R.string.qr_point_camera),
            style = TextStyle(fontFamily = tokens.ui, fontSize = 13.sp),
            color = tokens.muted,
        )

        when {
            !hasCamera -> {
                Text(
                    context.getString(R.string.qr_no_camera),
                    style = TextStyle(fontFamily = tokens.ui, fontSize = 13.sp),
                    color = tokens.danger,
                )
                KfBtn(context.getString(R.string.qr_close), primary = true) { onClose() }
            }

            !granted -> {
                Text(
                    context.getString(R.string.qr_needs_camera),
                    style = TextStyle(fontFamily = tokens.ui, fontSize = 13.sp),
                    color = tokens.muted,
                )
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    KfBtn(context.getString(R.string.qr_allow_camera), primary = true, iconRes = R.drawable.kf_qr) {
                        permission.launch(Manifest.permission.CAMERA)
                    }
                    KfBtn(context.getString(R.string.qr_app_settings)) {
                        runCatching {
                            context.startActivity(
                                Intent(
                                    Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                                    Uri.fromParts("package", context.packageName, null),
                                ),
                            )
                        }
                    }
                }
                Text(
                    context.getString(R.string.qr_camera_off),
                    style = TextStyle(fontFamily = tokens.ui, fontSize = 12.sp),
                    color = tokens.muted,
                )
                KfBtn(context.getString(R.string.qr_close)) { onClose() }
            }

            else -> {
                Box(
                    Modifier
                        .fillMaxWidth()
                        .height(260.dp)
                        .clip(RoundedCornerShape(tokens.radiusLg.dp)),
                ) {
                    CameraPreview(
                        onResult = { text ->
                            if (!decoded) {
                                decoded = true
                                onCode(text)
                            }
                        },
                        restartKey = attempt,
                    )
                }
                if (timedOut) {
                    Text(
                        "No QR code yet. Hold the phone steady and fill the frame with the code.",
                        style = TextStyle(fontFamily = tokens.ui, fontSize = 13.sp),
                        color = tokens.danger,
                    )
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        KfBtn("Try again", primary = true) {
                            timedOut = false
                            attempt += 1
                        }
                        KfBtn("Type the code instead") { onClose() }
                    }
                } else {
                    Text("Looking for a code\u2026", style = kfMono11())
                    KfBtn("Cancel") { onClose() }
                }
            }
        }
        Spacer(Modifier.height(4.dp))
    }
}

/** The preview and the analyzer, bound to the screen's lifecycle. */
@Composable
private fun CameraPreview(onResult: (String) -> Unit, restartKey: Int) {
    val context = LocalContext.current
    val lifecycleOwner = LocalLifecycleOwner.current
    var provider by remember { mutableStateOf<ProcessCameraProvider?>(null) }

    // Leaving the screen has to stop the camera: a preview still running behind a
    // closed sheet drains the battery and keeps the indicator on.
    DisposableEffect(restartKey) {
        onDispose { provider?.unbindAll() }
    }

    AndroidView(
        modifier = Modifier.fillMaxWidth(),
        factory = { ctx ->
            val previewView = PreviewView(ctx).apply {
                scaleType = PreviewView.ScaleType.FILL_CENTER
            }
            val future = ProcessCameraProvider.getInstance(ctx)
            future.addListener({
                runCatching {
                    val cameraProvider = future.get()
                    provider = cameraProvider
                    val preview = Preview.Builder().build().also {
                        it.setSurfaceProvider(previewView.surfaceProvider)
                    }
                    val analysis = ImageAnalysis.Builder()
                        .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
                        .build()
                        .also { it.setAnalyzer(ContextCompat.getMainExecutor(ctx), QrAnalyzer(onResult)) }
                    cameraProvider.unbindAll()
                    cameraProvider.bindToLifecycle(
                        lifecycleOwner,
                        CameraSelector.DEFAULT_BACK_CAMERA,
                        preview,
                        analysis,
                    )
                }
            }, ContextCompat.getMainExecutor(ctx))
            previewView
        },
    )
}

/**
 * One frame in, one decoded string out.
 *
 * This is the whole of the scanning logic, and it is separate from the camera on
 * purpose: the analyzer below hands every frame to it, and the instrumented test hands
 * it a frame built from a QR bitmap. That makes the payload path a measured claim
 * without a camera, and it still does not make a real scan measured: a phone in hand is
 * the only thing that can prove the camera, the autofocus and the person pointing it.
 */
object QrDecoder {
    private val reader = MultiFormatReader().apply {
        setHints(
            mapOf(
                DecodeHintType.POSSIBLE_FORMATS to listOf(BarcodeFormat.QR_CODE),
                DecodeHintType.TRY_HARDER to true,
            ),
        )
    }

    /**
     * [data] is the frame's luminance plane and [stride] its row stride in bytes, which
     * is usually wider than [width]: passing the width as the stride skews the image and
     * the decode never fires.
     */
    fun decode(data: ByteArray, stride: Int, width: Int, height: Int): String? {
        val source = PlanarYUVLuminanceSource(data, stride, height, 0, 0, width, height, false)
        return try {
            reader.decodeWithState(BinaryBitmap(HybridBinarizer(source))).text?.takeIf { it.isNotBlank() }
        } catch (_: NotFoundException) {
            // no code in this frame
            null
        } catch (_: Throwable) {
            // a frame that cannot be read is not an error worth surfacing
            null
        } finally {
            reader.reset()
        }
    }
}

/** One frame in, one decoded string out, then it stops reading. */
private class QrAnalyzer(private val onResult: (String) -> Unit) : ImageAnalysis.Analyzer {
    @Volatile
    private var done = false

    override fun analyze(image: ImageProxy) {
        if (done) {
            image.close()
            return
        }
        try {
            val plane = image.planes[0]
            // The plane's row stride is usually wider than the frame, so the buffer is
            // copied whole and the stride is handed to zxing with it.
            val stride = plane.rowStride
            val data = ByteArray(stride * image.height)
            plane.buffer.get(data)
            val text = QrDecoder.decode(data, stride, image.width, image.height)
            if (text != null) {
                done = true
                onResult(text)
            }
        } finally {
            image.close()
        }
    }
}
