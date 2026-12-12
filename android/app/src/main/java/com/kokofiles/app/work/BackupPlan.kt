package com.kokofiles.app.work

/**
 * What the camera backup should do with one photo, decided from facts the worker
 * gathers, with no Android in it so the rules can be tested without an emulator.
 *
 * The rules exist because of two real defects in earlier builds:
 *
 * 1. The worker decided what was already backed up by matching the file's name and
 *    size against the server's index. Two different photos with the same name and
 *    the same size are not rare (burst shots, re-saved images, files copied between
 *    folders), and the second one was silently skipped for good.
 * 2. The worker only looked at photos newer than a saved mark. An older build moved
 *    that mark after a partial pass and after swallowing upload failures, so photos
 *    past it were never looked at again.
 *
 * So the decision is made on content: a photo is already backed up only when the
 * server holds a file with that sha256. The local index is a cache that avoids
 * re-hashing photos that have not changed; it never decides on its own that
 * something is backed up, because a stale index is exactly how a photo gets lost.
 */
object BackupPlan {

    /** Local index key: the media store id, its modified time and its size. */
    fun localKey(id: Long, modified: Long, size: Long): String = "$id:$modified:$size"

    data class Decision(
        /** Upload this photo. */
        val upload: Boolean,
        /** sha256 to remember for this key, or null when there is nothing to record. */
        val remember: String?,
        /** Why, in words the log and the screen can both use. */
        val reason: String,
    )

    /**
     * @param sha the photo's sha256, computed from its bytes
     * @param serverHas every sha256 the server already holds in the backup folder
     * @param indexedSha what the local index remembered for this key, if anything
     */
    fun decide(sha: String, serverHas: Set<String>, indexedSha: String?): Decision = when {
        sha in serverHas -> Decision(
            upload = false,
            remember = sha,
            reason = if (indexedSha == sha) "already on the server" else "the server has this content, the index did not",
        )
        else -> Decision(upload = true, remember = sha, reason = "the server does not have this content")
    }

    /**
     * True when the local index can be trusted to skip hashing: the key matches and
     * the sha it remembered is one the server still holds. A file deleted from the
     * server makes the index entry useless, and that is the point of checking.
     */
    fun indexSaysBackedUp(indexedSha: String?, serverHas: Set<String>): Boolean =
        indexedSha != null && indexedSha in serverHas

    /**
     * Whether a pass earned the right to move the "last backed up" mark. A pass with
     * any failure, or one that stopped at the per-run limit, did not: moving the mark
     * then is what made an older build skip photos for good.
     */
    fun shouldAdvanceMark(failed: Int, stoppedEarly: Boolean): Boolean = failed == 0 && !stoppedEarly

    /** Keeps the index from growing without limit: drop entries the server no longer holds. */
    fun prune(index: Map<String, String>, serverHas: Set<String>, limit: Int = 20_000): Map<String, String> {
        if (index.size <= limit) return index
        return index.filterValues { it in serverHas }
    }
}
