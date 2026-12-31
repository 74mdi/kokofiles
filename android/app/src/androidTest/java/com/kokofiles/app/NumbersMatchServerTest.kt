package com.kokofiles.app

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.performScrollToNode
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
    /** What the screen is showing, so a failure says more than "not found". */
    private fun screenTexts(): String {
        val texts = androidx.compose.ui.semantics.SemanticsProperties.Text
        return compose.onAllNodes(hasText("", substring = true))
            .fetchSemanticsNodes()
            .filter { it.config.contains(texts) }
            .map { node -> node.config[texts].joinToString(" ") { it.text } }
            .filter { it.isNotBlank() }
            .take(12)
            .joinToString(" | ")
    }

    /**
     * Scroll the screen until this row is composed.
     *
     * The root lists folders before files, so a file's row moves further down as
     * folders appear above it, and a row outside the composed window is invisible to
     * every assertion in this file. On 2026-12-28 the sweep's empty folder made the
     * second file's row the fifth in the list, and "2.0 KB was not on the Files screen"
     * was a statement about the viewport rather than about the app. Scrolling to the row
     * is what a person does, and the claim is unchanged: the row shows the server's size.
     */
    private fun scrollToRow(name: String) {
        // The first scrollable on this screen is not always the list: the filter chip row
        // scrolls sideways, and searching it for a file row fails with "No node found ... in
        // scrollable container" - a message that says nothing about whether the row is missing
        // or merely in a different container. So every scrollable is tried, and a failure names
        // what the screen was actually showing.
        val scrollables = compose.onAllNodes(hasScrollAction())
        val count = scrollables.fetchSemanticsNodes().size
        var last: AssertionError? = null
        for (i in 0 until count) {
            try {
                scrollables[i].performScrollToNode(hasText(name, substring = true))
                compose.waitForIdle()
                return
            } catch (e: AssertionError) {
                last = e
            }
        }
        throw AssertionError(
            "the row for $name could not be reached in any of the $count scrollable container(s); " +
                "the screen showed: ${screenTexts()}",
            last,
        )
    }

    /**
     * How many file rows the screen has composed, by the control every row carries.
     *
     * A deadline that runs out has two completely different meanings and this file used to
     * report both with the same sentence: the list was still loading, which is a slow screen,
     * or the list was there and the file was not in it, which is a defect. Run 52605887276
     * failed with "the screen showed: Files | Folder | Upload | Search this folder | Zip |
     * Name | Showing the first 2008 of 2222 items" - not one row - and that message read the
     * same as a missing file would have.
     */
    private fun rowCount(): Int {
        val desc = SemanticsProperties.ContentDescription
        val matcher = SemanticsMatcher("a file row's own control") { node ->
            node.config.getOrNull(desc)?.any { it.startsWith("More about") } == true
        }
        return compose.onAllNodes(matcher).fetchSemanticsNodes().size
    }

    private fun awaitText(text: String, what: String) {
        val deadline = System.currentTimeMillis() + 60_000
        while (System.currentTimeMillis() < deadline) {
            compose.waitForIdle()
            if (shows(text)) return
            Thread.sleep(250)
        }
        val rows = rowCount()
        val why = if (rows == 0) {
            "$what never showed [$text] and the screen had not rendered one row when the " +
                "deadline ran out: the list was still loading, not wrong"
        } else {
            "$what never showed [$text] among the $rows row(s) the screen did render: the " +
                "list was there and the file was not in it"
        }
        throw AssertionError("$why; the screen showed: ${screenTexts()}")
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
        // Wait for the list to arrive, then scroll to the row rather than assume it is in the
        // first window: the screen caps what it composes and says so ("Showing the first 2008 of
        // 2220 items"), and this test failed twice on that cap while the app was right. The
        // claim is unchanged - the row shows the server's size.
        awaitText("Showing the first", "the Files list")
        scrollToRow("000-numbers-big.bin")
        assertTrue("1.5 MB was not on the Files screen; it showed: ${screenTexts()}", shows("1.5 MB"))
        scrollToRow("000-numbers-small.bin")
        assertTrue("2.0 KB was not on the Files screen; it showed: ${screenTexts()}", shows("2.0 KB"))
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
