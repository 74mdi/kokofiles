package com.kokofiles.app

import android.content.ContentValues
import android.provider.MediaStore
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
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
import java.security.MessageDigest

/**
 * The upgrade path, reproduced rather than reasoned about.
 *
 * An install that ran alpha.9 has a "last backed up" mark that was advanced after a
 * pass which stopped at 40 photos and after passes whose uploads failed. Those
 * photos are below the mark. This test builds exactly that state on the emulator: a
 * library of 45 new photos, then the mark set to now, as if a previous version had
 * just finished. The current worker has to find and upload every one of them anyway,
 * because it decides from content and walks the whole library.
 *
 * It also proves the identification: two different photos that share a name and a
 * size are two photos, not one, and both have to reach the server.
 *
 * Skips itself when no server answers, so a run without one is a skip and never a
 * false pass.
 */
@RunWith(AndroidJUnit4::class)
class CameraBackupUpgradeTest {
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
        api.createApiToken("upgrade test")
    }

    private fun insertPhoto(name: String, bytes: ByteArray): String {
        val values = ContentValues().apply {
            put(MediaStore.Images.Media.DISPLAY_NAME, name)
            put(MediaStore.Images.Media.MIME_TYPE, "image/jpeg")
            put(MediaStore.Images.Media.DATE_ADDED, System.currentTimeMillis() / 1000)
            put(MediaStore.Images.Media.RELATIVE_PATH, "Pictures/KFilesUpgrade")
        }
        val uri = context.contentResolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, values)
        checkNotNull(uri) { "MediaStore refused the insert" }
        context.contentResolver.openOutputStream(uri)?.use { it.write(bytes) }
        return sha256(bytes)
    }

    private fun sha256(bytes: ByteArray): String =
        MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }

    /** Runs the worker until it has nothing left to send, so the per-run limit is exercised. */
    private suspend fun drain(folder: String): Int {
        var runs = 0
        repeat(8) {
            val worker = TestListenableWorkerBuilder<CameraBackupWorker>(context).build()
            worker.doWork()
            runs++
            if (prefs.lastUploadedCount == 0) return runs
        }
        return runs
    }

    @Test
    fun anInstallWhoseMarkIsAlreadyAdvancedStillUploadsTheOlderPhotos() = runBlocking {
        val token = mintToken()
        val folder = "/upgrade-${System.currentTimeMillis()}"
        prefs.serverUrl = base
        prefs.token = token
        prefs.cameraBackup = true
        prefs.cameraFolder = folder
        prefs.backupIndex = emptySet()

        // 45 photos, more than one pass will take, all inserted before the mark is set.
        val stamp = System.currentTimeMillis()
        val expected = (1..45).map { n ->
            insertPhoto("upgrade-$stamp-$n.jpg", ByteArray(2048 + n) { (it * n % 251).toByte() })
        }

        // This is the alpha.9 state: a mark that already sits at now, above every photo.
        prefs.lastBackedUpMillis = System.currentTimeMillis()

        val runs = drain(folder)

        val onServer = Api(base, token).list(folder).files.map { it.sha256 }.toSet()
        val missing = expected.filterNot { it in onServer }
        assertEquals("every photo below the old mark should be on the server; runs=$runs missing=${missing.size}", 0, missing.size)
        assertTrue("the mark should move once a pass is clean", prefs.lastBackedUpMillis > 0)
    }

    @Test
    fun twoPhotosWithTheSameNameAndSizeBothGoUp() = runBlocking {
        val token = mintToken()
        val folder = "/samename-${System.currentTimeMillis()}"
        prefs.serverUrl = base
        prefs.token = token
        prefs.cameraBackup = true
        prefs.cameraFolder = folder
        prefs.backupIndex = emptySet()
        prefs.lastBackedUpMillis = 0

        // Same name, same length, different bytes: a name-and-size check calls these
        // the same photo and silently drops the second one.
        val name = "burst-${System.currentTimeMillis()}.jpg"
        val a = insertPhoto(name, ByteArray(4096) { 1 })
        val b = insertPhoto(name, ByteArray(4096) { 2 })
        assertTrue("the test needs two different contents", a != b)

        drain(folder)

        val onServer = Api(base, token).list(folder).files.map { it.sha256 }.toSet()
        assertTrue("the first photo should be on the server", a in onServer)
        assertTrue("the second photo has the same name and size but different content, so it must be there too", b in onServer)
    }
}
