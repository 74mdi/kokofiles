package com.kokofiles.app

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.kokofiles.app.data.Api
import com.kokofiles.app.data.Prefs
import com.kokofiles.app.ui.ConnectScreen
import com.kokofiles.app.ui.FilesScreen
import com.kokofiles.app.ui.SettingsScreen
import com.kokofiles.app.ui.SharesScreen
import com.kokofiles.app.ui.TransfersScreen
import com.kokofiles.app.ui.TrashScreen
import com.kokofiles.app.ui.WebhooksScreen
import kotlinx.coroutines.Dispatchers
import com.kokofiles.app.ui.theme.KFilesTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * One smoke test per screen: it composes, it renders its own heading, and it
 * does not throw. The api points at a closed port on purpose, so every network
 * call fails the way it would on a phone with no server reachable: the screen
 * still has to come up and say so.
 */
@RunWith(AndroidJUnit4::class)
class ScreenSmokeTest {
    // Puts the app's prefs back after each test, so no test's leftovers
    // decide what the next test measures.
    @get:Rule
    val prefsReset = PrefsResetRule()


    @get:Rule
    val compose = createComposeRule()

    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val prefs = Prefs(context)
    // Unconfined, so the screen's own effect never resumes from a coroutines worker. The
    // Compose test rule applies pending changes on whatever thread resumed a continuation, and
    // a view touched from a worker is a CalledFromWrongThreadException: run 52541345191 threw
    // exactly that on sharesScreenRenders, and the stack named no app frame at all - the apply
    // was the rule's, on the worker that finished Api's withContext(Dispatchers.IO). The port
    // is closed, so every call fails at once and nothing is blocked by running it inline.
    private val offline = Api("http://127.0.0.1:9", null, Dispatchers.Unconfined)

    private fun composeScreen(block: @androidx.compose.runtime.Composable () -> Unit) {
        compose.setContent { KFilesTheme(design = prefs.design, theme = prefs.theme) { block() } }
        compose.waitForIdle()
    }

    @Test
    fun connectScreenRenders() {
        composeScreen { ConnectScreen(prefs) {} }
        compose.onNodeWithText("Connect server").assertIsDisplayed()
    }

    @Test
    fun filesScreenRenders() {
        composeScreen { FilesScreen(offline, prefs, onPickUpload = {}, uploadLabel = "Upload") }
        compose.onNodeWithText("Files").assertIsDisplayed()
    }

    @Test
    fun transfersScreenRenders() {
        composeScreen { TransfersScreen(prefs) {} }
        compose.onNodeWithText("Backups").assertIsDisplayed()
        // The four rules are controls now, not facts printed beside a worker that
        // ignored them: the screen has to offer each one.
        compose.onNodeWithText("Camera backup").assertIsDisplayed()
        compose.onNodeWithText("Wi-Fi only").assertIsDisplayed()
        compose.onNodeWithText("Charging only").assertIsDisplayed()
        compose.onNodeWithText("Back up now").assertIsDisplayed()
    }

    @Test
    fun sharesScreenRenders() {
        composeScreen { SharesScreen(offline) }
        compose.onNodeWithText("Shares").assertIsDisplayed()
    }

    @Test
    fun webhooksScreenRenders() {
        composeScreen { WebhooksScreen(offline) }
        compose.onNodeWithText("Webhooks").assertIsDisplayed()
    }

    @Test
    fun trashScreenRenders() {
        composeScreen { TrashScreen(offline) }
        compose.onNodeWithText("Trash").assertIsDisplayed()
    }

    /**
     * The viewer showed the file and offered only Close: no way to keep the thing you are
     * looking at. It is the one screen where a person is most likely to want the file, and
     * run 52668131444's own viewer dumps carry no control named Download at all.
     */
    @Test
    fun fileViewerOffersDownload() {
        val file = com.kokofiles.app.data.FileDto(
            id = "f1", name = "photo-of-the-roof.jpg", size = 2048,
            mime = "image/jpeg", sha256 = "abc",
        )
        composeScreen { com.kokofiles.app.ui.FilePreview(file, offline, prefs) {} }
        compose.onNodeWithContentDescription("Download").assertIsDisplayed()
    }

    /**
     * The viewer knew the file's size and never said it. A person looking at a photo could not
     * tell whether it was 40 KB or 40 MB without leaving the viewer, and the facts sheet was
     * the only place that said so.
     */
    @Test
    fun fileViewerSaysHowBigTheFileIs() {
        val file = com.kokofiles.app.data.FileDto(
            id = "f2", name = "photo-of-the-roof.jpg", size = 2048,
            mime = "image/jpeg", sha256 = "abc",
        )
        composeScreen { com.kokofiles.app.ui.FilePreview(file, offline, prefs) {} }
        compose.onNodeWithText("2.0 KB", substring = true).assertIsDisplayed()
    }

    /**
     * The device name is what the server calls this phone when it pairs, and nothing in the
     * app showed it or let it be changed: two phones of the same model paired from here were
     * indistinguishable in the server's paired devices list.
     */
    @Test
    fun settingsShowsTheDeviceName() {
        prefs.deviceName = "Roof phone"
        composeScreen { SettingsScreen(prefs, onChanged = {}, onSignOut = {}, onBackupNow = {}) }
        // Settings scrolls, and this section sits below the fold on the test screen: the node
        // exists but is not displayed until the column is scrolled to it.
        compose.onNodeWithText("Roof phone").performScrollTo().assertIsDisplayed()
    }

    @Test
    fun settingsScreenRenders() {
        composeScreen { SettingsScreen(prefs, onChanged = {}, onSignOut = {}, onBackupNow = {}) }
        compose.onNodeWithText("Settings").assertIsDisplayed()
    }
}
