package com.kokofiles.app

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createComposeRule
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
    private val offline = Api("http://127.0.0.1:9", null)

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

    @Test
    fun settingsScreenRenders() {
        composeScreen { SettingsScreen(prefs, onChanged = {}, onSignOut = {}, onBackupNow = {}) }
        compose.onNodeWithText("Settings").assertIsDisplayed()
    }
}
