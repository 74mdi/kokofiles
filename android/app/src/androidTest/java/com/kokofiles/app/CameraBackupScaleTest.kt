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
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest

/**
 * Camera backup in a folder bigger than one page.
 *
 * The worker decided what was already backed up from a single listing, and the
 * server returns at most 2,000 rows per request, so in a folder past that size the
 * older rows were invisible: those photos looked new on every pass, were attempted
 * again, and could spend the pass's forty uploads before a genuinely new photo was
 * reached. This test is the scale proof, not a unit test of the walk: it needs a
 * real folder of more than 2,040 files, so it seeds one through the API and then
 * fails, rather than skips, when the folder is not there.
 */
@RunWith(AndroidJUnit4::class)
class CameraBackupScaleTest {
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
        val ok = runCatching {
            val conn = URL("$base/api/health").openConnection() as HttpURLConnection
            conn.connectTimeout = 3000
            conn.readTimeout = 3000
            val code = conn.responseCode
            conn.disconnect()
            code == 200
        }.getOrDefault(false)
        assertTrue("no KFiles server on $base: this test measures a folder of 2,040 files and proves nothing without one", ok)
    }

    /**
     * An API for this test, and the prefs that make the worker use it.
     *
     * The worker reads the server, the token, the folder and whether backup is on from prefs,
     * and this test used to set only the folder: it uploaded nothing and then blamed the
     * folder for not growing, because whichever camera test ran before it owned the other
     * three values. A precondition the test cannot see is not a precondition.
     */
    private fun authedApi(): Api = runBlocking {
        val api = Api(base, null)
        api.login("owner", password)
        prefs.serverUrl = base
        prefs.token = api.createApiToken("scale test")
        prefs.cameraBackup = true
        api
    }

    /** Every file in the camera folder, walked page by page. */
    private fun folderFiles(api: Api, folder: String): List<com.kokofiles.app.data.FileDto> = runBlocking {
        val out = mutableListOf<com.kokofiles.app.data.FileDto>()
        api.eachFile(folder) { page -> out.addAll(page) }
        out
    }

    private fun sha256(bytes: ByteArray): String =
        MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }

    private fun insertPhoto(name: String, bytes: ByteArray) {
        val values = ContentValues().apply {
            put(MediaStore.Images.Media.DISPLAY_NAME, name)
            put(MediaStore.Images.Media.MIME_TYPE, "image/jpeg")
            put(MediaStore.Images.Media.DATE_ADDED, System.currentTimeMillis() / 1000)
            put(MediaStore.Images.Media.RELATIVE_PATH, "Pictures/KFilesScale")
        }
        val uri = context.contentResolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, values)
        checkNotNull(uri) { "MediaStore refused the insert" }
        context.contentResolver.openOutputStream(uri)?.use { it.write(bytes) }
    }

    /**
     * Upload [count] files into [folder] through the API, each with its own bytes.
     *
     * Distinct bytes matter: identical bytes are one blob and one hash, and the point
     * of the folder is 2,041 hashes the worker has to see past the first page.
     */
    private fun seed(api: Api, folder: String, count: Int) = runBlocking {
        val stamp = System.currentTimeMillis()
        for (i in 0 until count) {
            val local = File(context.cacheDir, "camera-seed-$stamp-$i.jpg")
            local.writeBytes("camera-seed-$stamp-$i".toByteArray())
            try {
                api.uploadFile(local, folder)
            } finally {
                local.delete()
            }
        }
    }

    private fun runWorker(): ListenableWorker.Result {
        val worker = TestListenableWorkerBuilder<CameraBackupWorker>(context).build()
        return runBlocking { worker.doWork() }
    }

    @Test
    fun aFolderPastThePageSizeStillBacksUpOnlyWhatIsNew() {
        val api = authedApi()
        // Its own folder, named by this test. It used to read prefs.cameraFolder, and
        // that pref belongs to whichever camera test ran last: CameraBackupRaceTest
        // leaves it pointing at a folder of exactly 24 photos, which is the 24 this
        // test reported. A test that reads another test's leftovers is not measuring
        // what it says it measures.
        val folder = "/scale-${System.currentTimeMillis()}"
        prefs.cameraFolder = folder
        // The test makes its own folder big enough. It used to lean on the evidence
        // script seeding /Camera Roll before the tests ran, and that failed in a way
        // the test could not explain: the script proved 2,000 rows in the folder and
        // the test still saw 24. A precondition the test cannot see is not a
        // precondition, so it seeds through its own token and then counts.
        // Which server, which account, which folder. Three things can disagree here and
        // a count alone cannot tell them apart, so the run prints all three.
        val rootCount = runBlocking { api.list("/").files.size }
        println(
            "SCALE PROBE api=$base app=${prefs.serverUrl.ifEmpty { "(unset)" }} " +
                "folder='$folder' root_files=$rootCount",
        )
        var seeded = folderFiles(api, folder)
        println("SCALE PROBE folder_files_before_seeding=${seeded.size}")
        if (seeded.size <= 2040) {
            seed(api, folder, 2041 - seeded.size)
            seeded = folderFiles(api, folder)
        }
        assertTrue(
            "the camera folder holds ${seeded.size} files after seeding, this test needs more than 2,040",
            seeded.size > 2040,
        )

        // A photo the server does not have yet still lands, even though the folder's
        // older rows are past the first page.
        val bytes = ("scale-" + System.currentTimeMillis()).toByteArray()
        val name = "kfiles-scale-${System.currentTimeMillis()}.jpg"
        insertPhoto(name, bytes)

        // One pass uploads at most forty files, and the emulator's own gallery is queued
        // ahead of this photo, so drain until a pass uploads nothing rather than assume a
        // single pass empties the queue. That is the product's behaviour, not a workaround:
        // a phone with a thousand new photos takes many passes.
        var firstPassUploaded = 0
        var passes = 0
        do {
            runWorker()
            firstPassUploaded += prefs.lastUploadedCount
            passes++
        } while (prefs.lastUploadedCount > 0 && passes < 20)

        val afterFirst = folderFiles(api, folder)
        assertTrue("the new photo is not in the folder", afterFirst.any { it.name == name })
        assertTrue("the new photo did not land: the folder still holds ${afterFirst.size}", afterFirst.size >= seeded.size + 1)
        assertTrue("no pass uploaded anything", firstPassUploaded >= 1)

        // The next pass has nothing new to do: every hash in the folder is visible to
        // it, including the rows past the first page.
        runWorker()
        val secondPassUploaded = prefs.lastUploadedCount
        assertEquals("a second pass uploaded again, so the folder is not fully visible to it", 0, secondPassUploaded)

        // And the folder did not grow: no duplicate rows from repeated attempts.
        val afterSecond = folderFiles(api, folder)
        assertEquals("the row count moved on a pass that had nothing to upload", afterFirst.size, afterSecond.size)

        // The numbers, where the run can read them. A passing test in the Gradle log
        // says only that it passed; Gradle shows a test's stdout when it fails, so a
        // green run had no way to report what it measured. This file is pulled into
        // the evidence artifact, and the parent asks for these three numbers by name.
        val result = buildString {
            appendLine("folder=$folder")
            appendLine("seeded=${seeded.size}")
            appendLine("after_first_pass=${afterFirst.size}")
            appendLine("first_pass_uploaded=$firstPassUploaded")
            appendLine("after_second_pass=${afterSecond.size}")
            appendLine("second_pass_uploaded=$secondPassUploaded")
            appendLine("new_photo=$name")
            appendLine("new_photo_in_folder=${afterFirst.any { it.name == name }}")
        }
        context.filesDir.mkdirs()
        File(context.filesDir, "scale-result.txt").writeText(result)
        println("SCALE RESULT\n$result")
    }
}
