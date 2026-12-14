package com.kokofiles.app

import com.kokofiles.app.data.Api
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import java.io.File

/**
 * Uploads in flight, as state the Files screen can draw.
 *
 * An upload used to be invisible: the picker closed, nothing happened on screen
 * for as long as the file took, and then a snackbar said "Uploaded". On a 20 MB
 * file over a slow link that is a minute of a screen that looks broken, which is
 * the opposite of what a long action should say.
 *
 * The number here is honest rather than decorative. `Api.uploadFile` reports one
 * step per 4 MiB chunk as it lands, and this multiplies that by the file size, so
 * the bytes shown are bytes the server has acknowledged. The speed is those bytes
 * over the wall clock since the first chunk, and the percentage is the same
 * division, which is why it moves in chunk-sized steps instead of pretending to
 * interpolate.
 */
enum class UploadPhase { Running, Paused, Done, Cancelled, Failed }

data class UploadTask(
    val id: String,
    val name: String,
    val total: Long,
    val moved: Long = 0L,
    val elapsedMs: Long = 0L,
    val phase: UploadPhase = UploadPhase.Running,
    val error: String? = null,
    /** Bytes the server already had when this attempt started, on a resumed upload. */
    val alreadyThere: Long = 0L,
) {
    val fraction: Float
        get() = if (total <= 0L) 0f else (moved.toDouble() / total).coerceIn(0.0, 1.0).toFloat()

    /** Bytes acknowledged per second so far, or 0 before the first chunk lands. */
    val bytesPerSecond: Double
        get() = if (elapsedMs <= 0L || moved <= 0L) 0.0 else moved * 1000.0 / elapsedMs
}

object Uploads {
    private val _tasks = MutableStateFlow<List<UploadTask>>(emptyList())
    val tasks: StateFlow<List<UploadTask>> = _tasks

    /** Counts files that have landed, so a screen can reload its listing. */
    private val _landed = MutableStateFlow(0)
    val landed: StateFlow<Int> = _landed

    private val jobs = mutableMapOf<String, Job>()

    /** How to start a paused task again, kept per task id. */
    private val restarts = mutableMapOf<String, () -> Unit>()

    /**
     * Start a paused upload again. The server already holds some of the chunks, so this
     * sends only what is missing: the row keeps its name and its place in the list.
     */
    fun resume(id: String) {
        restarts[id]?.invoke()
    }

    /**
     * Start an upload and return its id. [onLanded] runs once the server has the
     * whole file; the row keeps itself for a moment afterwards so the end state is
     * readable rather than a row that vanishes the instant it finishes.
     */
    fun start(
        scope: CoroutineScope,
        api: Api,
        file: File,
        remotePath: String,
        onLanded: (String) -> Unit = {},
    ): String {
        val id = file.name + "@" + System.nanoTime()
        val total = file.length()
        // Time is counted in the runs that were actually moving: a paused upload does
        // not add its downtime to the "uploaded in" figure a person reads at the end.
        var started = System.currentTimeMillis()
        var carried = 0L
        upsert(UploadTask(id = id, name = file.name, total = total))
        val run: () -> Unit = run@{
        started = System.currentTimeMillis()
        jobs[id] = scope.launch {
            var alreadyThere = 0L
            var first = true
            try {
                api.uploadFile(file, remotePath) { fraction ->
                    val moved = (fraction * total).toLong().coerceIn(0L, total)
                    // The first step of a resumed upload is the server's own count of
                    // what it already holds, which is why it can be more than one chunk.
                    if (first) { alreadyThere = moved; first = false }
                    upsert(
                        UploadTask(
                            id, file.name, total, moved, carried + (System.currentTimeMillis() - started),
                            UploadPhase.Running, null, alreadyThere,
                        ),
                    )
                }
                upsert(
                    UploadTask(
                        id, file.name, total, total, carried + (System.currentTimeMillis() - started),
                        UploadPhase.Done, null, alreadyThere,
                    ),
                )
                _landed.value += 1
                onLanded(file.name)
                delay(4000)
                dismiss(id)
            } catch (e: CancellationException) {
                // Only a running upload can become cancelled: the coroutine can also
                // be cancelled during the four seconds a finished row stays up, and
                // that must not rewrite "Uploaded" as "Cancelled".
                val now = _tasks.value.firstOrNull { it.id == id }
                if (now != null && now.phase == UploadPhase.Running) {
                    upsert(now.copy(elapsedMs = carried + (System.currentTimeMillis() - started), phase = UploadPhase.Cancelled))
                }
                throw e
            } catch (e: Exception) {
                android.util.Log.e("KFiles", "upload failed for ${file.name}", e)
                val now = _tasks.value.firstOrNull { it.id == id }
                // A dropped network is not a failure a person has to act on: the chunks
                // the server holds stay there, so the row says it paused and offers to
                // continue, and it continues by itself when a network comes back.
                val paused = e is java.io.IOException && e !is java.io.FileNotFoundException
                if (paused) carried += System.currentTimeMillis() - started
                if (now != null) {
                    upsert(
                        now.copy(
                            elapsedMs = carried,
                            phase = if (paused) UploadPhase.Paused else UploadPhase.Failed,
                            // What a person reads is a reason, not an exception: the raw
                            // message here was a filesystem path, clipped to the width of
                            // the row. The detail still goes to the log for a bug report.
                            error = com.kokofiles.app.data.reason(e),
                        ),
                    )
                }
            } finally {
                jobs.remove(id)
            }
        }
        }
        restarts[id] = run
        run()
        return id
    }

    /**
     * Stop an upload. The chunks the server already has stay there, so choosing the
     * same file again resumes from the first missing chunk rather than from zero.
     */
    fun cancel(id: String) {
        jobs[id]?.cancel()
    }

    fun dismiss(id: String) {
        _tasks.value = _tasks.value.filterNot { it.id == id }
        restarts.remove(id)
    }

    private fun upsert(task: UploadTask) {
        val current = _tasks.value
        _tasks.value = if (current.any { it.id == task.id }) {
            current.map { if (it.id == task.id) task else it }
        } else {
            current + task
        }
    }
}
