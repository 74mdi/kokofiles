package com.kokofiles.app

import android.content.ContentValues
import android.provider.MediaStore
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import androidx.work.ListenableWorker
import androidx.work.testing.TestListenableWorkerBuilder
import com.kokofiles.app.data.Api
import com.kokofiles.app.data.Prefs
import com.kokofiles.app.work.CameraBackupWorker
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import java.net.HttpURLConnection
import java.net.URL

/**
 * Camera backup, end to end: a real photo in MediaStore, the real worker, a real
 * KFiles server running on the host (the emulator reaches it at 10.0.2.2). The
 * worker has to find the photo, upload it, and move its "last backed up" mark.
 *
 * Skips itself when no server answers, so a run without one is a skip and never
 * a false pass.
 */
@RunWith(AndroidJUnit4::class)
class CameraBackupTest {
    // Puts the app's prefs back after each test, so no test's leftovers
    // decide what the next test measures.
    @get:Rule
    val prefsReset = PrefsResetRule()


    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val prefs = Prefs(context)
    private val base = "http://10.0.2.2:8787"
    private val password = "benchpass"

    @Before
    fun requireServer() {
        assumeTrue("no KFiles server on $base, skipping", serverAnswers())
    }

    private fun serverAnswers(): Boolean = runCatching {
        val conn = URL("$base/api/health").openConnection() as HttpURLConnection
        conn.connectTimeout = 3000
        conn.readTimeout = 3000
        val code = conn.responseCode
        conn.disconnect()
        code == 200
    }.getOrDefault(false)

    private fun mintToken(): String = runBlocking {
        val api = Api(base, null)
        api.login("owner", password)
        api.createApiToken("instrumented test")
    }

    private fun insertPhoto(name: String, bytes: ByteArray) {
        val values = ContentValues().apply {
            put(MediaStore.Images.Media.DISPLAY_NAME, name)
            put(MediaStore.Images.Media.MIME_TYPE, "image/jpeg")
            put(MediaStore.Images.Media.DATE_ADDED, System.currentTimeMillis() / 1000)
            put(MediaStore.Images.Media.RELATIVE_PATH, "Pictures/KFilesTest")
        }
        val uri = context.contentResolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, values)
        checkNotNull(uri) { "MediaStore refused the insert" }
        context.contentResolver.openOutputStream(uri)?.use { it.write(bytes) }
    }

    /**
     * The switches have to reach the queued job, not just the prefs file. This asks
     * WorkManager what it is actually holding for the camera backup work.
     */
    @Test
    fun theSwitchesBecomeTheConstraintsOfWorkAlreadyQueued() {
        prefs.cameraBackup = true
        prefs.wifiOnly = true
        prefs.chargingOnly = true
        CameraBackupWorker.schedule(context, prefs)

        val infos = androidx.work.WorkManager.getInstance(context)
            .getWorkInfosForUniqueWork("kfiles-camera-backup").get()
        assertTrue("the job should be queued", infos.isNotEmpty())
        val constraints = infos.first().constraints
        assertEquals(androidx.work.NetworkType.UNMETERED, constraints.requiredNetworkType)
        assertTrue("charging only should require charging", constraints.requiresCharging())

        // and turning it off takes the job away rather than leaving it queued
        prefs.cameraBackup = false
        CameraBackupWorker.schedule(context, prefs)
        val after = androidx.work.WorkManager.getInstance(context)
            .getWorkInfosForUniqueWork("kfiles-camera-backup").get()
        assertTrue("cancelled work should not be queued", after.isEmpty() || after.all { it.state.isFinished })
    }

    @Test
    fun theWorkerUploadsANewPhotoAndRecordsIt() = runBlocking {
        val token = mintToken()
        val folder = "/camera"
        val name = "kfiles-backup-${System.currentTimeMillis()}.jpg"

        prefs.serverUrl = base
        prefs.token = token
        prefs.cameraBackup = true
        prefs.cameraFolder = folder
        prefs.lastBackedUpMillis = 0

        insertPhoto(name, ByteArray(4096) { (it % 251).toByte() })

        val before = prefs.lastBackedUpMillis
        val worker = TestListenableWorkerBuilder<CameraBackupWorker>(context).build()
        val result = worker.doWork()
        assertEquals(ListenableWorker.Result.success(), result)

        val after = prefs.lastBackedUpMillis
        assertTrue("the last backed up mark should move forward", after > before)

        val listed = Api(base, token).list(folder).files.map { it.name }
        assertTrue("the photo should be on the server, got $listed", listed.contains(name))
    }
}
