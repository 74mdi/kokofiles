package com.kokofiles.app

import android.content.Context
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.rules.TestRule
import org.junit.runner.Description
import org.junit.runners.model.Statement

/**
 * Puts the app's preferences back the way the test found them.
 *
 * Every camera test writes the same prefs (serverUrl, token, cameraFolder, the backup
 * mark, the index) and none of them used to put anything back, so a test's meaning
 * depended on which test ran before it. CameraBackupRaceTest leaves cameraFolder
 * pointing at a folder of 24 photos, and CameraBackupScaleTest read that folder and
 * reported 24 files where it expected a folder of its own. Nothing was broken in the
 * app; two tests were sharing a preference without saying so.
 *
 * Fixing that one test's folder is not the fix. Any test can leak any key, and the
 * number of tests that touch these prefs only grows, so the reset lives here and every
 * test class that touches prefs takes it as a rule:
 *
 *     @get:Rule val prefs = PrefsResetRule()
 *
 * The snapshot is taken before each test method and restored after it, including when
 * the test fails, so a red test cannot poison the tests after it either.
 */
class PrefsResetRule : TestRule {

    private val context: Context = InstrumentationRegistry.getInstrumentation().targetContext
    private var snapshot: Map<String, Any?> = emptyMap()

    override fun apply(base: Statement, description: Description): Statement =
        object : Statement() {
            override fun evaluate() {
                snapshot = HashMap(context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).all)
                try {
                    base.evaluate()
                } finally {
                    restore()
                }
            }
        }

    private fun restore() {
        val sp = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        val edit = sp.edit().clear()
        for ((key, value) in snapshot) {
            when (value) {
                is Boolean -> edit.putBoolean(key, value)
                is Int -> edit.putInt(key, value)
                is Long -> edit.putLong(key, value)
                is Float -> edit.putFloat(key, value)
                is String -> edit.putString(key, value)
                is Set<*> -> edit.putStringSet(key, value.filterIsInstance<String>().toSet())
                null -> edit.remove(key)
                else -> error("prefs key $key holds a ${value.javaClass.name}, which this rule does not know how to put back")
            }
        }
        // commit, not apply: the next test starts as soon as this returns.
        check(edit.commit()) { "could not restore the app's preferences" }
    }

    private companion object {
        const val PREFS = "kfiles"
    }
}
