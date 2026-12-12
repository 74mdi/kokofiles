package com.kokofiles.app

import androidx.work.NetworkType
import com.kokofiles.app.work.CameraBackupWorker
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The two Backups switches have to become WorkManager constraints, or they are labels.
 * This is the part of that promise that can be checked without an emulator.
 */
class BackupRulesTest {

    @Test
    fun wifiOnlyMeansUnmeteredAndAnythingElseMeansConnected() {
        assertEquals(NetworkType.UNMETERED, CameraBackupWorker.constraintsFor(wifiOnly = true, chargingOnly = false).requiredNetworkType)
        assertEquals(NetworkType.CONNECTED, CameraBackupWorker.constraintsFor(wifiOnly = false, chargingOnly = false).requiredNetworkType)
    }

    @Test
    fun chargingOnlyBecomesAChargingConstraintAndNothingElseDoes() {
        assertTrue(CameraBackupWorker.constraintsFor(wifiOnly = false, chargingOnly = true).requiresCharging())
        assertFalse(CameraBackupWorker.constraintsFor(wifiOnly = false, chargingOnly = false).requiresCharging())
    }

    @Test
    fun theTwoRulesCombine() {
        val both = CameraBackupWorker.constraintsFor(wifiOnly = true, chargingOnly = true)
        assertEquals(NetworkType.UNMETERED, both.requiredNetworkType)
        assertTrue(both.requiresCharging())
    }
}
