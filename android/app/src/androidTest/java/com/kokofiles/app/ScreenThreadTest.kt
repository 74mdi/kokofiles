package com.kokofiles.app

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.kokofiles.app.data.Api
import com.kokofiles.app.data.Prefs
import com.kokofiles.app.ui.SharesScreen
import com.kokofiles.app.ui.theme.KFilesTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import java.net.ServerSocket
import java.net.Socket

/**
 * One screen that fetches on the dispatcher production uses.
 *
 * The smoke tests pass their Api Unconfined so a screen's effect never leaves the test thread.
 * That is right for what they ask - what a screen renders - but it means they can no longer see
 * the failure that started this: run 52541345191 threw CalledFromWrongThreadException on
 * sharesScreenRenders, from an apply the Compose test rule performed on the coroutines worker
 * that finished Api.send's withContext(Dispatchers.IO). A suite that only ever runs the effect
 * inline would never have found it, so this test keeps one eye on the production dispatcher.
 *
 * It answers the one request the screen makes from a socket on the loopback and asserts the row
 * from that answer is on screen, which can only happen if the worker's result came back through
 * the composition while the test rule was watching it.
 */
@RunWith(AndroidJUnit4::class)
class ScreenThreadTest {
    @get:Rule
    val compose = createComposeRule()

    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val prefs = Prefs(context)

    private fun answer(socket: Socket, body: String) {
        val bytes = body.toByteArray()
        val head = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n" +
            "Content-Length: ${bytes.size}\r\nConnection: close\r\n\r\n"
        socket.getOutputStream().write(head.toByteArray())
        socket.getOutputStream().write(bytes)
        socket.getOutputStream().flush()
    }

    @Test
    fun aScreenThatFetchesOnTheWorkerStillRenders() {
        val body = """{"shares":[{"id":"sh1","slug":"abc12345","name":"budget-2026.csv","downloads":2}]}"""
        ServerSocket(0).use { server ->
            val port = server.localPort
            val serving = Thread {
                // Two, because a screen that asks again must not be left waiting on a socket
                // nobody answers: the row below has to be there for the right reason.
                repeat(2) {
                    runCatching { server.accept().use { socket -> answer(socket, body) } }
                }
            }
            serving.isDaemon = true
            serving.start()

            compose.setContent {
                KFilesTheme(design = prefs.design, theme = prefs.theme) {
                    SharesScreen(Api("http://127.0.0.1:$port", null))
                }
            }
            compose.waitUntil(10_000) {
                compose.onAllNodesWithText("budget-2026.csv").fetchSemanticsNodes().isNotEmpty()
            }
            compose.onNodeWithText("Shares").assertIsDisplayed()
            compose.onNodeWithText("budget-2026.csv").assertIsDisplayed()
        }
    }
}
