package com.kokofiles.app.work

import android.content.Context
import android.provider.MediaStore
import androidx.work.Constraints
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.ExistingWorkPolicy
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import com.kokofiles.app.data.Api
import com.kokofiles.app.data.Prefs
import java.io.File
import java.util.concurrent.TimeUnit

/**
 * Camera backup: incremental by name + size against the server's index for the camera
 * folder, then a chunked, resumable upload per file.
 *
 * The three rules on the Backups screen are real: Wi-Fi only becomes a network
 * constraint, charging only becomes a charging constraint, and the folder is where
 * the files land. Before this, the screen printed both switches as facts the worker
 * never read, which is worse than not having them: it told the user his data would
 * not go over cellular when nothing stopped it.
 */
class CameraBackupWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {

    override suspend fun doWork(): Result {
        val prefs = Prefs(applicationContext)
        prefs.lastAttemptMillis = System.currentTimeMillis()

        if (!prefs.cameraBackup) return finish(prefs, 0, 0, null, clean = false)
        if (prefs.serverUrl.isBlank() || prefs.token == null) {
            return finish(prefs, 0, 0, "This phone is not paired with a server", clean = false)
        }

        val api = Api(prefs.serverUrl, prefs.token)
        val folder = prefs.cameraFolder

        // The backup folder may not exist yet on a fresh server. Make it once
        // rather than retrying forever against a 404.
        val existing = runCatching { api.list(folder) }.getOrElse { err ->
            if (err is Api.ApiException && err.status == 404 && folder.trim('/').isNotEmpty()) {
                val parent = folder.substringBeforeLast('/', "/").ifBlank { "/" }
                val name = folder.trim('/').substringAfterLast('/')
                runCatching { api.newFolder(parent, name) }
                runCatching { api.list(folder) }.getOrElse { again ->
                    val message = "The server would not open $folder: ${again.message ?: again::class.simpleName}"
                    return if (runAttemptCount < 3) {
                        prefs.lastBackupError = message
                        Result.retry()
                    } else {
                        finish(prefs, 0, 0, message, clean = false)
                    }
                }
            } else {
                val message = "Could not list $folder: ${err.message ?: err::class.simpleName}"
                return if (runAttemptCount < 3) {
                    prefs.lastBackupError = message
                    Result.retry()
                } else {
                    finish(prefs, 0, 0, message, clean = false)
                }
            }
        }
        val known = existing.files.map { "${it.name}:${it.size}" }.toHashSet()

        val projection = arrayOf(MediaStore.Images.Media._ID, MediaStore.Images.Media.DISPLAY_NAME, MediaStore.Images.Media.SIZE)
        val selection = "${MediaStore.Images.Media.DATE_ADDED} > ?"
        val args = arrayOf((prefs.lastBackedUpMillis / 1000 - 3600).toString())
        var uploaded = 0
        var failed = 0
        var firstError: String? = null
        var stoppedEarly = false

        applicationContext.contentResolver.query(
            MediaStore.Images.Media.EXTERNAL_CONTENT_URI, projection, selection, args,
            "${MediaStore.Images.Media.DATE_ADDED} ASC",
        )?.use { cursor ->
            val idIndex = cursor.getColumnIndexOrThrow(MediaStore.Images.Media._ID)
            val nameIndex = cursor.getColumnIndexOrThrow(MediaStore.Images.Media.DISPLAY_NAME)
            val sizeIndex = cursor.getColumnIndexOrThrow(MediaStore.Images.Media.SIZE)
            while (cursor.moveToNext()) {
                val name = cursor.getString(nameIndex) ?: continue
                val size = cursor.getLong(sizeIndex)
                if ("$name:$size" in known) continue
                if (uploaded >= PER_RUN_LIMIT) {
                    // There is more to do than one run should take. The mark stays
                    // where it was, so the next run picks these up; advancing it here
                    // would skip every file past the limit for good.
                    stoppedEarly = true
                    break
                }
                val uri = android.content.ContentUris.withAppendedId(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, cursor.getLong(idIndex))
                val cache = File(applicationContext.cacheDir, name)
                val outcome = runCatching {
                    applicationContext.contentResolver.openInputStream(uri)?.use { input ->
                        cache.outputStream().use { output -> input.copyTo(output) }
                    } ?: error("Could not open $name")
                    api.uploadFile(cache, folder) { }
                }
                cache.delete()
                outcome.fold(
                    onSuccess = { uploaded++ },
                    onFailure = { err ->
                        failed++
                        if (firstError == null) firstError = "$name: ${err.message ?: err::class.simpleName}"
                    },
                )
            }
        } ?: return finish(prefs, 0, 0, "This phone would not list its photos (permission?)", clean = false)

        // A pass is clean when everything it saw went up and nothing was left over.
        val clean = failed == 0 && !stoppedEarly
        return finish(prefs, uploaded, failed, firstError, clean)
    }

    private fun finish(prefs: Prefs, uploaded: Int, failed: Int, error: String?, clean: Boolean): Result {
        prefs.lastUploadedCount = uploaded
        prefs.lastFailedCount = failed
        prefs.lastBackupError = error
        if (clean) prefs.lastBackedUpMillis = System.currentTimeMillis()
        return if (failed > 0 && uploaded == 0 && runAttemptCount < 3) Result.retry() else Result.success()
    }

    companion object {
        private const val PERIODIC = "kfiles-camera-backup"
        private const val ONE_SHOT = "kfiles-camera-backup-now"

        /** How many photos one run will upload before it hands back to the next run. */
        const val PER_RUN_LIMIT = 40

        /**
         * The two switches, as WorkManager constraints. Pulled out so a unit test can
         * assert them without an emulator: Wi-Fi only must be UNMETERED, charging only
         * must require charging, and neither must be true by default.
         */
        fun constraintsFor(wifiOnly: Boolean, chargingOnly: Boolean): Constraints {
            val builder = Constraints.Builder().setRequiredNetworkType(
                if (wifiOnly) NetworkType.UNMETERED else NetworkType.CONNECTED,
            )
            if (chargingOnly) builder.setRequiresCharging(true)
            return builder.build()
        }

        /** Schedules the periodic job the way the settings say it should run. */
        fun schedule(context: Context, prefs: Prefs) {
            val manager = WorkManager.getInstance(context)
            if (!prefs.cameraBackup) {
                manager.cancelUniqueWork(PERIODIC)
                return
            }
            val request = PeriodicWorkRequestBuilder<CameraBackupWorker>(6, TimeUnit.HOURS)
                .setConstraints(constraintsFor(prefs.wifiOnly, prefs.chargingOnly))
                .build()
            // UPDATE, not KEEP: changing Wi-Fi only or charging only has to change the
            // job that is already queued, or the switch would apply to nothing until
            // the next install.
            manager.enqueueUniquePeriodicWork(PERIODIC, ExistingPeriodicWorkPolicy.UPDATE, request)
        }

        fun enqueueNow(context: Context, prefs: Prefs) {
            val request = OneTimeWorkRequestBuilder<CameraBackupWorker>()
                .setConstraints(constraintsFor(prefs.wifiOnly, prefs.chargingOnly))
                .build()
            WorkManager.getInstance(context)
                .enqueueUniqueWork(ONE_SHOT, ExistingWorkPolicy.REPLACE, request)
        }
    }
}
