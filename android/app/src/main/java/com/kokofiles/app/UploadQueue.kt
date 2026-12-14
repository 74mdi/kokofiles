package com.kokofiles.app

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import java.io.File

/**
 * The uploads that have not finished, kept on disk.
 *
 * The queue used to live in memory alone: `Uploads` holds its tasks in a StateFlow and
 * its jobs in a map, so a killed app forgot them, while the drop zone went on promising
 * "resumes after a reload". This is that promise kept. A task is written before its
 * first chunk leaves and removed when the server has the whole file, so a restart can
 * re-enqueue exactly what was unfinished, and the chunk-level resume in
 * [com.kokofiles.app.data.Api.uploadFile] then asks the server what it already holds.
 *
 * The file it points at has to outlive the process too, which is why intake copies go to
 * filesDir rather than cacheDir: the system may clear the cache whenever it likes, and a
 * queued task whose bytes are gone is worse than no task at all.
 */
class UploadQueue(context: Context) {
    private val app = context.applicationContext
    private val store = File(app.filesDir, "uploads.json")

    /** Where intake copies live, so a task's file survives a restart. */
    fun inbox(): File = File(app.filesDir, "uploads").apply { mkdirs() }

    data class Entry(val name: String, val path: String, val remotePath: String, val size: Long)

    fun all(): List<Entry> = runCatching {
        val raw = if (store.exists()) store.readText() else "[]"
        val array = JSONArray(raw)
        (0 until array.length()).mapNotNull { i ->
            val o = array.optJSONObject(i) ?: return@mapNotNull null
            val name = o.optString("name")
            val path = o.optString("path")
            if (name.isBlank() || path.isBlank()) return@mapNotNull null
            Entry(name, path, o.optString("remotePath", "/"), o.optLong("size", 0))
        }
    }.getOrDefault(emptyList())

    fun add(entry: Entry) {
        write(all().filterNot { it.name == entry.name } + entry)
    }

    fun remove(name: String) {
        val left = all().filterNot { it.name == name }
        if (left.isEmpty()) store.delete() else write(left)
    }

    private fun write(entries: List<Entry>) {
        val array = JSONArray()
        for (e in entries) {
            array.put(
                JSONObject()
                    .put("name", e.name)
                    .put("path", e.path)
                    .put("remotePath", e.remotePath)
                    .put("size", e.size),
            )
        }
        runCatching { store.writeText(array.toString()) }
    }
}
