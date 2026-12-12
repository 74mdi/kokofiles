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
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import java.util.concurrent.TimeUnit

/**
 * Camera backup: decided by content, then a chunked, resumable upload per file.
 *
 * Two earlier builds got this wrong and both failures were silent. Deciding by name
 * and size skipped a real photo whenever two photos shared a name and a size. And
 * deciding by a saved timestamp meant photos older than that mark were never looked
 * at again, which is what an upgraded install would have carried forward: the mark
 * had already been moved past photos that were never uploaded.
 *
 * The three rules on the Backups screen are real: Wi-Fi only becomes a network
 * constraint, charging only becomes a charging constraint, and the folder is where
 * the files land. Before this, the screen printed both switches as facts the worker
 * never read, which is worse than not having them: it told the user his data would
 * not go over cellular when nothing stopped it.
 */
class CameraBackupWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {

    /**
     * One pass at a time, inside this process.
     *
     * Turning the switch on enqueues the periodic job and WorkManager runs it
     * immediately, so a tap on "Back up now" can start a second pass while the first
     * is still walking the photos. Each pass reads what the server holds once, at its
     * start, so both saw "not there yet" and both uploaded: on an emulator with 24
     * photos that produced twelve duplicate records, roof-13 (2).jpg and its
     * neighbours. The bytes were deduplicated on the server, so nothing was lost and
     * nothing extra was stored, but the user's folder showed the same photo twice.
     * The lock is what stops that; the listing is re-read inside it, so the second
     * pass starts from what the first one actually wrote.
     */
    override suspend fun doWork(): Result = passLock.withLock { runPass() }

    private suspend fun runPass(): Result {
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
        // What the server holds, by content. This, and only this, decides whether a
        // photo is already backed up, so it has to be the whole folder: one request
        // returns a page, and a folder past the page size used to hide its older
        // rows here. Every photo beyond that page looked new on every pass, was
        // attempted again, and could spend the pass's upload allowance before the
        // genuinely new photos were reached.
        val serverSha = existing.files.map { it.sha256 }.filter { it.isNotBlank() }.toHashSet()
        if (existing.files.size >= Api.LIST_LIMIT) {
            runCatching {
                api.eachFile(folder) { page ->
                    for (f in page) if (f.sha256.isNotBlank()) serverSha.add(f.sha256)
                }
            }
        }

        // Every image, not just the ones newer than a mark: an install that ran an
        // older build has photos below that mark that were never sent, and the only
        // way to find them is to look at all of them.
        val projection = arrayOf(
            MediaStore.Images.Media._ID,
            MediaStore.Images.Media.DISPLAY_NAME,
            MediaStore.Images.Media.SIZE,
            MediaStore.Images.Media.DATE_MODIFIED,
        )
        val index = prefs.backupIndex.mapNotNull { entry ->
            val at = entry.indexOf('=')
            if (at <= 0) null else entry.substring(0, at) to entry.substring(at + 1)
        }.toMap().toMutableMap()
        var skipped = 0
        var uploaded = 0
        var failed = 0
        var firstError: String? = null
        var stoppedEarly = false

        applicationContext.contentResolver.query(
            MediaStore.Images.Media.EXTERNAL_CONTENT_URI, projection, null, null,
            "${MediaStore.Images.Media.DATE_ADDED} ASC",
        )?.use { cursor ->
            val idIndex = cursor.getColumnIndexOrThrow(MediaStore.Images.Media._ID)
            val nameIndex = cursor.getColumnIndexOrThrow(MediaStore.Images.Media.DISPLAY_NAME)
            val sizeIndex = cursor.getColumnIndexOrThrow(MediaStore.Images.Media.SIZE)
            val modifiedIndex = cursor.getColumnIndexOrThrow(MediaStore.Images.Media.DATE_MODIFIED)
            while (cursor.moveToNext()) {
                val name = cursor.getString(nameIndex) ?: continue
                val size = cursor.getLong(sizeIndex)
                val id = cursor.getLong(idIndex)
                val modified = cursor.getLong(modifiedIndex)
                val key = BackupPlan.localKey(id, modified, size)
                // The index only saves re-hashing a photo that has not changed. If the
                // server no longer holds that content, the photo is hashed and sent
                // again, because a stale index entry must never stand in for a backup.
                if (BackupPlan.indexSaysBackedUp(index[key], serverSha)) { skipped++; continue }
                if (uploaded >= PER_RUN_LIMIT) {
                    // More to do than one run should take. Nothing is marked done, and
                    // the next run walks from the start and skips what is up, so the
                    // remainder is picked up rather than skipped for good.
                    stoppedEarly = true
                    break
                }
                val uri = android.content.ContentUris.withAppendedId(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, id)
                val cache = File(applicationContext.cacheDir, name)
                val outcome = runCatching {
                    applicationContext.contentResolver.openInputStream(uri)?.use { input ->
                        cache.outputStream().use { output -> input.copyTo(output) }
                    } ?: error("Could not open $name")
                    val sha = api.sha256Of(cache)
                    val decision = BackupPlan.decide(sha, serverSha, index[key])
                    if (decision.upload) {
                        api.uploadFile(cache, folder) { }
                        serverSha.add(sha)
                    }
                    decision
                }
                cache.delete()
                outcome.fold(
                    onSuccess = { decision ->
                        index[key] = decision.remember ?: ""
                        if (decision.upload) uploaded++ else skipped++
                    },
                    onFailure = { err ->
                        failed++
                        if (firstError == null) firstError = "$name: ${err.message ?: err::class.simpleName}"
                    },
                )
            }
        } ?: return finish(prefs, 0, 0, "This phone would not list its photos (permission?)", clean = false)

        // Keep the index bounded, and drop entries for content the server no longer
        // holds, so a deleted-on-server photo is re-examined rather than trusted.
        val kept = BackupPlan.prune(index.filterValues { it.isNotBlank() }, serverSha)
        prefs.backupIndex = kept.map { (k, v) -> "$k=$v" }.toSet()

        // A pass is clean when everything it saw went up and nothing was left over.
        val clean = BackupPlan.shouldAdvanceMark(failed, stoppedEarly)
        return finish(prefs, uploaded, failed, firstError, clean, skipped)
    }

    private fun finish(prefs: Prefs, uploaded: Int, failed: Int, error: String?, clean: Boolean, skipped: Int = 0): Result {
        prefs.lastUploadedCount = uploaded
        prefs.lastFailedCount = failed
        prefs.lastSkippedCount = skipped
        prefs.lastBackupError = error
        if (clean) prefs.lastBackedUpMillis = System.currentTimeMillis()
        return if (failed > 0 && uploaded == 0 && runAttemptCount < 3) Result.retry() else Result.success()
    }

    companion object {
        private val passLock = Mutex()

        // Public: the Backups screen watches these two unique-work names so a run in
        // progress shows on screen instead of being invisible until the screen is
        // closed and reopened.
        const val PERIODIC_WORK = "kfiles-camera-backup"
        const val ONE_SHOT_WORK = "kfiles-camera-backup-now"
        private const val PERIODIC = PERIODIC_WORK
        private const val ONE_SHOT = ONE_SHOT_WORK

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
