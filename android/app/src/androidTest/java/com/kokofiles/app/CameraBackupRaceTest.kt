package com.kokofiles.app

import android.content.ContentValues
import android.provider.MediaStore
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import androidx.work.testing.TestListenableWorkerBuilder
import com.kokofiles.app.data.Api
import com.kokofiles.app.data.Prefs
import com.kokofiles.app.work.CameraBackupWorker
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import java.net.HttpURLConnection
import java.net.URL

/**
 * Two passes at once, which is what a user gets by turning camera backup on and
 * tapping "Back up now": enabling enqueues the periodic job and WorkManager runs it
 * immediately, so the button's one-shot starts while that pass is still working.
 *
 * On an emulator with 24 photos this produced 37 file records, twelve of them named
 * "roof-13 (2).jpg" and so on. The bytes were deduplicated on the server, so nothing
 * was lost, but the camera roll showed the same photo twice. The fix has two halves
 * and this test asserts the outcome rather than either half: the worker runs one pass
 * at a time, and the server treats the same bytes under the same name in the same
 * folder as one record.
 *
 * Skips itself when no server answers, so a run without one is a skip, never a pass.
 */
@RunWith(AndroidJUnit4::class)
class CameraBackupRaceTest {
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
        api.createApiToken("instrumented race test")
    }

    private fun insertPhoto(name: String, bytes: ByteArray) {
        val values = ContentValues().apply {
            put(MediaStore.Images.Media.DISPLAY_NAME, name)
            put(MediaStore.Images.Media.MIME_TYPE, "image/jpeg")
            put(MediaStore.Images.Media.DATE_ADDED, System.currentTimeMillis() / 1000)
            put(MediaStore.Images.Media.RELATIVE_PATH, "Pictures/KFilesRace")
        }
        val uri = context.contentResolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, values)
        checkNotNull(uri) { "MediaStore refused the insert" }
        context.contentResolver.openOutputStream(uri)?.use { it.write(bytes) }
    }

    @Test
    fun twoOverlappingPassesDoNotDuplicateRecords() = runBlocking {
        val token = mintToken()
        val folder = "/race-${System.currentTimeMillis()}"
        val prefix = "race-${System.currentTimeMillis()}"

        prefs.serverUrl = base
        prefs.token = token
        prefs.cameraBackup = true
        prefs.cameraFolder = folder
        prefs.lastBackedUpMillis = 0

        val count = 24
        for (i in 1..count) {
            // Distinct bytes per photo, so the server cannot dedupe them into one.
            insertPhoto("$prefix-$i.jpg", ByteArray(200_000) { ((it + i) % 251).toByte() })
        }

        // Two passes started together, which is the race the emulator found.
        coroutineScope {
            val a = async(Dispatchers.IO) {
                TestListenableWorkerBuilder<CameraBackupWorker>(context).build().doWork()
            }
            val b = async(Dispatchers.IO) {
                TestListenableWorkerBuilder<CameraBackupWorker>(context).build().doWork()
            }
            a.await()
            b.await()
        }

        val names = Api(base, token).list(folder).files.map { it.name }
        val mine = names.filter { it.startsWith(prefix) }
        val duplicated = mine.filter { it.contains(" (2)") }
        assertEquals("no photo should appear twice, got $duplicated", emptyList<String>(), duplicated)
        assertEquals("every photo should appear exactly once", count, mine.size)
    }
}
