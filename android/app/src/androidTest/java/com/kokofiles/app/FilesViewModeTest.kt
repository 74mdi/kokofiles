package com.kokofiles.app

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.kokofiles.app.data.Api
import com.kokofiles.app.data.Prefs
import com.kokofiles.app.ui.FilesScreen
import com.kokofiles.app.ui.theme.KFilesTheme
import kotlinx.coroutines.Dispatchers
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The Files screen's view mode outlives the process.
 *
 * It used to live only in rememberSaveable, which the activity carries and a
 * force-stop throws away with the task: run 53083452292 left the app on the grid,
 * killed it, started it, and the screen came back as the list. The emulator step
 * proves the cold start; these three hold the same contract without an emulator, so
 * a later change cannot quietly take it back to remembered-only, and cannot move the
 * default a phone with nothing stored opens on.
 *
 * The second test reads the value through a fresh Prefs instance on purpose: that
 * is the only thing a start with no saved state can see.
 */
@RunWith(AndroidJUnit4::class)
class FilesViewModeTest {

    @get:Rule
    val prefsReset = PrefsResetRule()

    @get:Rule
    val compose = createComposeRule()

    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val prefs = Prefs(context)
    // The closed port the smoke test uses: every call fails at once, so nothing
    // is blocked by running it inline.
    private val offline = Api("http://127.0.0.1:9", null, Dispatchers.Unconfined)

    private fun composeScreen() {
        compose.setContent {
            KFilesTheme(design = prefs.design, theme = prefs.theme) {
                FilesScreen(offline, prefs, onPickUpload = {}, uploadLabel = "Upload")
            }
        }
        compose.waitForIdle()
    }

    @Test
    fun theStoredViewModeIsWhatTheScreenStartsWith() {
        prefs.filesGrid = true
        composeScreen()
        // The toggle is named for the view it switches to: "Switch to list" is on
        // screen only while the grid is.
        compose.onNodeWithContentDescription(context.getString(R.string.files_switch_to_list))
            .assertIsDisplayed()
    }

    /**
     * A phone that has never stored a view mode opens on the list. That is the same
     * default the screen had before the mode was stored at all, so the first start
     * after this update looks like the start before it - and the day someone changes
     * the default for another reason, this fails instead of quietly moving every
     * person who has never touched the toggle.
     */
    @Test
    fun aPhoneWithNoStoredViewModeStartsOnTheList() {
        context.getSharedPreferences("kfiles", android.content.Context.MODE_PRIVATE)
            .edit().remove("files_grid").apply()
        assertFalse(
            "a store with no files_grid key read back as a grid, so the default is no longer the list",
            Prefs(context).filesGrid,
        )
        composeScreen()
        compose.onNodeWithContentDescription(context.getString(R.string.files_switch_to_grid))
            .assertIsDisplayed()
    }

    @Test
    fun theToggleIsStoredForTheNextStart() {
        prefs.filesGrid = false
        composeScreen()
        compose.onNodeWithContentDescription(context.getString(R.string.files_switch_to_grid))
            .performClick()
        compose.waitForIdle()
        assertTrue(
            "the toggle did not leave the grid in prefs, so a start with no saved state comes back as the list",
            Prefs(context).filesGrid,
        )
    }
}
