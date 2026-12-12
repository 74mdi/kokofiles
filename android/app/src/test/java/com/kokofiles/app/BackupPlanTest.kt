package com.kokofiles.app

import com.kokofiles.app.work.BackupPlan
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The rules the camera backup decides with. These run on the JVM, so a regression
 * here is caught by `gradle test` rather than by an emulator run.
 */
class BackupPlanTest {

    @Test
    fun aPhotoTheServerAlreadyHasIsNotUploadedAgain() {
        val d = BackupPlan.decide(sha = "aaa", serverHas = setOf("aaa", "bbb"), indexedSha = "aaa")
        assertFalse(d.upload)
        assertEquals("aaa", d.remember)
    }

    @Test
    fun aPhotoTheServerDoesNotHaveIsUploaded() {
        val d = BackupPlan.decide(sha = "ccc", serverHas = setOf("aaa", "bbb"), indexedSha = null)
        assertTrue(d.upload)
        assertEquals("ccc", d.remember)
    }

    /**
     * The defect that name and size matching caused: same name, same size, different
     * bytes. Content decides, so this one goes up even though a name-and-size check
     * would have called it a duplicate.
     */
    @Test
    fun twoPhotosWithTheSameNameAndSizeAreDifferentPhotos() {
        val serverHas = setOf("sha-of-first-photo")
        val second = BackupPlan.decide(sha = "sha-of-second-photo", serverHas = serverHas, indexedSha = null)
        assertTrue("the second photo must upload: same name and size is not the same content", second.upload)
    }

    @Test
    fun aStaleIndexEntryDoesNotStopAnUpload() {
        // The index remembers a sha the server no longer holds (the file was deleted
        // on the server). The photo has to go back up.
        val indexed = "sha-that-was-deleted"
        val serverHas = emptySet<String>()
        assertFalse(BackupPlan.indexSaysBackedUp(indexed, serverHas))
        val d = BackupPlan.decide(sha = indexed, serverHas = serverHas, indexedSha = indexed)
        assertTrue(d.upload)
    }

    @Test
    fun theIndexSkipsHashingOnlyWhenTheServerStillHasThatContent() {
        assertTrue(BackupPlan.indexSaysBackedUp("aaa", setOf("aaa")))
        assertFalse(BackupPlan.indexSaysBackedUp("aaa", setOf("bbb")))
        assertFalse(BackupPlan.indexSaysBackedUp(null, setOf("aaa")))
    }

    @Test
    fun theIndexIsPrunedToWhatTheServerStillHolds() {
        val index = (1..10).associate { "k$it" to "sha$it" }
        val pruned = BackupPlan.prune(index, serverHas = setOf("sha1", "sha2"), limit = 5)
        assertEquals(setOf("k1", "k2"), pruned.keys)
    }
}
