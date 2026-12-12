package com.kokofiles.app.work

/**
 * The one line under the switches on the Backups screen.
 *
 * It exists as its own pure function because the screen got this wrong in a way no
 * screenshot caught: the line was composed once, so a run that started while the
 * screen was open never appeared, and a person who tapped "Back up now" and waited
 * watched nothing happen. The screen now feeds this the live work state, and the
 * cases here are pinned by a unit test so "Backing up now" cannot quietly go away.
 */
object BackupStatus {

    fun line(
        running: Boolean,
        queued: Boolean,
        lastRunMillis: Long,
        lastAttemptMillis: Long,
        uploaded: Int,
        failed: Int,
        skipped: Int,
        rel: (Long) -> String,
    ): String = buildString {
        if (running) {
            append("Backing up now")
            return@buildString
        }
        // A queued one-shot is the button the user just tapped waiting on its
        // constraints, usually Wi-Fi. Saying "backing up now" then would be a lie, and
        // saying nothing is the defect this screen is being fixed for.
        if (queued) {
            append("Queued, waiting to start")
            return@buildString
        }
        append(if (lastRunMillis == 0L) "No clean run yet" else "Last clean run " + rel(lastRunMillis))
        if (lastAttemptMillis != 0L && lastAttemptMillis != lastRunMillis) {
            append(" \u00b7 last attempt " + rel(lastAttemptMillis))
        }
        if (uploaded > 0 || failed > 0 || skipped > 0) {
            append(" \u00b7 " + uploaded + " uploaded, " + failed + " failed, " + skipped + " already there")
        }
    }
}
