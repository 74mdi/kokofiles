package com.kokofiles.app.work

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The Backups screen showed nothing at all while a run was in progress, because the
 * line was composed once and never re-read. These cases pin the three states a person
 * can be looking at, so the running state cannot quietly disappear again.
 */
class BackupStatusTest {

    private val rel: (Long) -> String = { if (it == 1_000L) "1 minute ago" else "5 minutes ago" }

    @Test
    fun aRunInProgressSaysSoInsteadOfShowingTheLastRun() {
        val line = BackupStatus.line(
            running = true,
            queued = false,
            lastRunMillis = 1_000L,
            lastAttemptMillis = 1_000L,
            uploaded = 0,
            failed = 0,
            skipped = 0,
            rel = rel,
        )
        assertEquals("Backing up now", line)
    }

    @Test
    fun aQueuedRunSaysItIsWaitingRatherThanPretendingToWork() {
        val line = BackupStatus.line(
            running = false,
            queued = true,
            lastRunMillis = 1_000L,
            lastAttemptMillis = 1_000L,
            uploaded = 0,
            failed = 0,
            skipped = 0,
            rel = rel,
        )
        assertEquals("Queued, waiting to start", line)
    }

    @Test
    fun aFinishedRunReportsWhatItDid() {
        val line = BackupStatus.line(
            running = false,
            queued = false,
            lastRunMillis = 1_000L,
            lastAttemptMillis = 1_000L,
            uploaded = 4,
            failed = 0,
            skipped = 1,
            rel = rel,
        )
        assertEquals("Last clean run 1 minute ago \u00b7 4 uploaded, 0 failed, 1 already there", line)
    }

    @Test
    fun aFailedAttemptShowsItsOwnTimeAndCounts() {
        val line = BackupStatus.line(
            running = false,
            queued = false,
            lastRunMillis = 1_000L,
            lastAttemptMillis = 5_000L,
            uploaded = 0,
            failed = 2,
            skipped = 0,
            rel = rel,
        )
        assertTrue(line.contains("last attempt 5 minutes ago"))
        assertTrue(line.contains("0 uploaded, 2 failed, 0 already there"))
    }

    @Test
    fun aPhoneThatNeverRanSaysSoRatherThanNothing() {
        val line = BackupStatus.line(
            running = false,
            queued = false,
            lastRunMillis = 0L,
            lastAttemptMillis = 0L,
            uploaded = 0,
            failed = 0,
            skipped = 0,
            rel = rel,
        )
        assertEquals("No clean run yet", line)
    }
}
