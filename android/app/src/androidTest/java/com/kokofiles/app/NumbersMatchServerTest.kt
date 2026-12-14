package com.kokofiles.app

import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodes
import androidx.compose.ui.test.onAllNodesWithText
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.kokofiles.app.data.Api
import com.kokofiles.app.data.FileDto
import com.kokofiles.app.data.Prefs
import com.kokofiles.app.ui.FilesScreen
import com.kokofiles.app.ui.SharesScreen
import com.kokofiles.app.ui.TrashScreen
import com.kokofiles.app.ui.theme.KFilesTheme
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File
import java.net.HttpURLConnection
import java.net.URL

/**
 * The figures on the screens have to be the server's figures.
 *
 * Every screen was photographed against seeded data, which proves the screen came
 * up and proves nothing about the numbers on it: a size printed one unit out, or a
 * download count stuck at zero, photographs just as nicely as the right one. So
 * each screen here is driven against a live server holding files of known size,
 * and the expected text is worked out in the test from the byte count. The app's
 * own formatter is never asked what the answer should be.
 *
 * Skips itself when no server answers, so a run without one is a skip and never a
 * false pass.
 */
@RunWith(AndroidJUnit4::class)
class NumbersMatchServerTest {
    // Puts the app's prefs back after each test, so no test's leftovers
    // decide what the next test measures.
    @get:Rule
    val prefsReset = PrefsResetRule()


    @get:Rule
    val compose = createComposeRule()

    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val prefs = Prefs(context)
    private val base = "http://10.0.2.2:8787"
    private val password = "benchpass"

    /**
     * No server is a failure here, not a skip. The camera backup tests may skip,
     * because they test the worker against whatever the phone has; this one exists
     * only to compare a screen to a live server, so without one it proves nothing
     * and a green result would be a lie.
     */
    @Before
    fun requireServer() {
        assertTrue("no KFiles server on $base: this test compares the screens to a live server and proves nothing without one", serverAnswers())
    }

    private fun serverAnswers(): Boolean = runCatching {
        val conn = URL("$base/api/health").openConnection() as HttpURLConnection
        conn.connectTimeout = 3000
        conn.readTimeout = 3000
        val code = conn.responseCode
        conn.disconnect()
        code == 200
    }.getOrDefault(false)

    private fun authedApi(): Api = runBlocking {
        val api = Api(base, null)
        api.login("owner", password)
        api.createApiToken("numbers test")
        api
    }

    /** A file of exactly [bytes] bytes, named so it sorts above whatever the run seeded. */
    private fun local(name: String, bytes: Int): File {
        val f = File(context.cacheDir, name)
        f.writeBytes(ByteArray(bytes) { 0x41 })
        return f
    }

    private fun upload(api: Api, name: String, bytes: Int): FileDto = runBlocking {
        api.uploadFile(local(name, bytes), "/")
    }

    private fun composeScreen(block: @androidx.compose.runtime.Composable () -> Unit) {
        compose.setContent { KFilesTheme(design = prefs.design, theme = prefs.theme) { block() } }
        compose.waitForIdle()
    }

    /** True when the screen is showing this text somewhere, visible or not. */
    private fun shows(text: String): Boolean =
        compose.onAllNodesWithText(text, substring = true).fetchSemanticsNodes().isNotEmpty()

    /**
     * Wait for a string, and say what the screen was showing when it never arrived.
     *
     * Twenty seconds was not enough on a loaded emulator: the same build passed this test
     * in one run and failed it in the next with no application change between them, which
     * is a flaky test rather than a defect, and a flaky test on the release gate is worse
     * than a slow one. The deadline is a minute now, and the failure carries the texts
     * that were on the screen, so the next failure says what the screen showed instead of
     * only what was missing.
     */
    private fun awaitText(text: String, what: String) {
        val deadline = System.currentTimeMillis() + 60_000
        while (System.currentTimeMillis() < deadline) {
            compose.waitForIdle()
            if (shows(text)) return
            Thread.sleep(250)
        }
        val texts = androidx.compose.ui.semantics.SemanticsProperties.Text
        val seen = compose.onAllNodes(androidx.compose.ui.test.hasText("", substring = true))
            .fetchSemanticsNodes()
            .filter { it.config.contains(texts) }
            .map { node -> node.config[texts].joinToString(" ") { it.text } }
            .filter { it.isNotBlank() }
            .take(12)
        throw AssertionError("$what never showed [$text]; the screen showed: ${seen.joinToString(" | ")}")
    }

    /**
     * 1,572,864 bytes is 1.5 MB and 2,048 is 2.0 KB. Both are worked out from the
     * byte count here; the screen has to agree.
     */
    @Test
    fun filesShowTheServersSizes() {
        val api = authedApi()
        upload(api, "000-numbers-big.bin", 1_572_864)
        upload(api, "000-numbers-small.bin", 2_048)

        composeScreen { FilesScreen(api, prefs, onPickUpload = {}, uploadLabel = "Upload") }
        awaitText("000-numbers-big.bin", "the uploaded file")
        assertTrue("1.5 MB was not on the Files screen", shows("1.5 MB"))
        assertTrue("2.0 KB was not on the Files screen", shows("2.0 KB"))
    }

    @Test
    fun trashShowsTheServersSizes() {
        val api = authedApi()
        val big = upload(api, "000-numbers-trash-big.bin", 1_572_864)
        val small = upload(api, "000-numbers-trash-small.bin", 2_048)
        runBlocking {
            api.deleteFile(big.id)
            api.deleteFile(small.id)
        }

        composeScreen { TrashScreen(api) }
        awaitText("000-numbers-trash-big.bin", "the deleted file")
        assertTrue("1.5 MB was not on the Trash screen", shows("1.5 MB"))
        assertTrue("2.0 KB was not on the Trash screen", shows("2.0 KB"))
        assertTrue("the trash row offers no way to put the file back", shows("Restore"))
    }

    @Test
    fun sharesShowExpiryDownloadsAndPassword() {
        val api = authedApi()
        val file = upload(api, "000-numbers-share.bin", 2_048)
        runBlocking {
            api.createShare(file.id, 24, "opensesame")
            api.createShare(file.id, null, null)
        }

        composeScreen { SharesScreen(api) }
        awaitText("000-numbers-share.bin", "the shared file")
        assertTrue("a fresh link did not read as zero downloads", shows("0 downloads"))
        assertTrue("the protected link did not say it has a password", shows("password"))
        assertTrue("the open link did not say it has no expiry", shows("no expiry"))
    }
}
