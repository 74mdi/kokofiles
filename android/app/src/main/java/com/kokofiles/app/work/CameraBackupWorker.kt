package com.kokofiles.app.work

import android.content.Context
import android.provider.MediaStore
import androidx.work.Constraints
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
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
 * Camera backup: incremental by name + size against the server's index for the camera folder,
 * then a chunked, resumable upload per file. Rules come from Prefs (Wi-Fi, charging).
 */
class CameraBackupWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {

    override suspend fun doWork(): Result {
        val prefs = Prefs(applicationContext)
        if (!prefs.cameraBackup) return Result.success()
        if (prefs.serverUrl.isBlank() || prefs.token == null) return Result.success()

        val api = Api(prefs.serverUrl, prefs.token)
        val folder = prefs.cameraFolder

        // The backup folder may not exist yet on a fresh server. Make it once
        // rather than retrying forever against a 404.
        val existing = runCatching { api.list(folder) }.getOrElse { err ->
            if (err is Api.ApiException && err.status == 404 && folder.trim('/').isNotEmpty()) {
                val parent = folder.substringBeforeLast('/', "/").ifBlank { "/" }
                val name = folder.trim('/').substringAfterLast('/')
                runCatching { api.newFolder(parent, name) }
                runCatching { api.list(folder) }.getOrElse {
                    return if (runAttemptCount < 3) Result.retry() else Result.failure()
                }
            } else {
                return if (runAttemptCount < 3) Result.retry() else Result.failure()
            }
        }
        val known = existing.files.map { "${it.name}:${it.size}" }.toHashSet()

        val projection = arrayOf(MediaStore.Images.Media._ID, MediaStore.Images.Media.DISPLAY_NAME, MediaStore.Images.Media.SIZE)
        val selection = "${MediaStore.Images.Media.DATE_ADDED} > ?"
        val args = arrayOf((prefs.lastBackedUpMillis / 1000 - 3600).toString())
        var uploaded = 0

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
                val uri = android.content.ContentUris.withAppendedId(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, cursor.getLong(idIndex))
                val cache = File(applicationContext.cacheDir, name)
                runCatching {
                    applicationContext.contentResolver.openInputStream(uri)?.use { input ->
                        cache.outputStream().use { output -> input.copyTo(output) }
                    }
                    api.uploadFile(cache, folder) { }
                    uploaded++
                }
                cache.delete()
                if (uploaded >= 40) break
            }
        }

        prefs.lastBackedUpMillis = System.currentTimeMillis()
        return Result.success()
    }

    companion object {
        private const val PERIODIC = "kfiles-camera-backup"
        private const val ONE_SHOT = "kfiles-camera-backup-now"

        fun schedule(context: Context) {
            val constraints = Constraints.Builder()
                .setRequiredNetworkType(NetworkType.CONNECTED)
                .build()
            val request = PeriodicWorkRequestBuilder<CameraBackupWorker>(6, TimeUnit.HOURS)
                .setConstraints(constraints)
                .build()
            WorkManager.getInstance(context).enqueueUniquePeriodicWork(PERIODIC, ExistingPeriodicWorkPolicy.KEEP, request)
        }

        fun enqueueNow(context: Context) {
            val request = OneTimeWorkRequestBuilder<CameraBackupWorker>()
                .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
                .build()
            WorkManager.getInstance(context).enqueueUniqueWork(ONE_SHOT, androidx.work.ExistingWorkPolicy.REPLACE, request)
        }
    }
}
