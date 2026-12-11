package com.kokofiles.app

import android.content.Intent
import android.net.Uri
import android.util.Log
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

/**
 * Files handed to KFiles by another app.
 *
 * A phone has no drag and drop onto an app, so the phone's version of "drop files
 * here" is the share sheet: Gallery, Files, Drive and the rest can send a file to
 * KFiles, which uploads it and shows it. The intent arrives on the activity, and the
 * activity has no uploader, so the URIs wait here until the app is composed.
 */
object ShareIntake {
    private val _pending = MutableStateFlow<List<Uri>>(emptyList())
    val pending: StateFlow<List<Uri>> = _pending

    fun offer(intent: Intent?) {
        val uris = when (intent?.action) {
            Intent.ACTION_SEND -> listOfNotNull(
                @Suppress("DEPRECATION") (intent.getParcelableExtra(Intent.EXTRA_STREAM) as? Uri),
            )
            Intent.ACTION_SEND_MULTIPLE -> @Suppress("DEPRECATION") (
                intent.getParcelableArrayListExtra<Uri>(Intent.EXTRA_STREAM)?.filterNotNull() ?: emptyList()
                )
            else -> emptyList()
        }
        Log.i("KFiles", "share intake: action=${intent?.action} uris=${uris.size}")
        if (uris.isNotEmpty()) _pending.value = _pending.value + uris
    }

    /** Hands the queued URIs over and empties the queue, so nothing uploads twice. */
    fun take(): List<Uri> {
        val uris = _pending.value
        _pending.value = emptyList()
        return uris
    }
}
