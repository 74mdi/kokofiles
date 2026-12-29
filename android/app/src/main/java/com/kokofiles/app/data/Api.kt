package com.kokofiles.app.data

import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.MultipartBody
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody
import okhttp3.RequestBody.Companion.asRequestBody
import okhttp3.RequestBody.Companion.toRequestBody
import java.io.File
import java.util.concurrent.TimeUnit

/**
 * The KFiles API over OkHttp. One client for the app; a bearer token from pairing.
 * Everything suspends off the main thread.
 */
/**
 * io is where the network work runs, and it is a parameter for one reason: a screen's
 * LaunchedEffect that resumes from a worker hands the composition back to that worker. On a
 * device the effect resumes on the main dispatcher and nothing notices; in a Compose test the
 * rule applies pending changes on whatever thread resumed the continuation, and a view is then
 * touched from a coroutines worker (run 52541345191's smoke test threw exactly that on
 * sharesScreenRenders, with no app frame in the stack). A test that wants to say what a screen
 * renders should not be the thing that moves the composition, so it passes its own dispatcher.
 */
class Api(
    var baseUrl: String,
    var token: String?,
    private val io: CoroutineDispatcher = Dispatchers.IO,
) {

    private val json = Json { ignoreUnknownKeys = true; explicitNulls = false }
    private val client = OkHttpClient.Builder()
        .connectTimeout(15, TimeUnit.SECONDS)
        .readTimeout(120, TimeUnit.SECONDS)
        .writeTimeout(120, TimeUnit.SECONDS)
        .build()

    class ApiException(val status: Int, val code: String, message: String) : Exception(message)

    companion object {
        /** The server's own maximum for one listing. */
        const val LIST_LIMIT = 2000
    }

    private fun url(path: String): String = baseUrl.trimEnd('/') + path

    private fun builder(path: String): Request.Builder {
        val b = Request.Builder().url(url(path))
        token?.let { b.header("Authorization", "Bearer $it") }
        // A session cookie is only used until the app has a device token; without
        // it login() would hand back a cookie that nothing sends.
        sessionCookie?.let { b.header("Cookie", it) }
        return b
    }

    private suspend fun <T> send(request: Request, parse: (String) -> T): T = withContext(io) {
        client.newCall(request).execute().use { response ->
            val body = response.body?.string().orEmpty()
            if (!response.isSuccessful) {
                val err = runCatching { json.decodeFromString<ErrorDto>(body) }.getOrDefault(ErrorDto())
                throw ApiException(response.code, err.error, err.message.ifBlank { "HTTP ${response.code}" })
            }
            parse(body)
        }
    }

    suspend fun login(username: String, password: String): String {
        val body = json.encodeToString(LoginRequest.serializer(), LoginRequest(username, password))
            .toRequestBody("application/json".toMediaType())
        val request = builder("/api/auth/login").post(body).build()
        val cookie = withContext(io) {
            client.newCall(request).execute().use { response ->
                if (!response.isSuccessful) throw ApiException(response.code, "login", "That password did not work.")
                response.header("set-cookie")?.substringBefore(";") ?: ""
            }
        }
        sessionCookie = cookie
        return cookie
    }

    /** Session cookie for the web-style endpoints; the app normally uses a bearer token. */
    var sessionCookie: String? = null

    suspend fun claim(code: String, deviceName: String): ClaimResponse {
        val body = json.encodeToString(ClaimRequest.serializer(), ClaimRequest(code.trim().uppercase(), deviceName))
            .toRequestBody("application/json".toMediaType())
        val request = builder("/api/pair/claim").post(body).build()
        return send(request) { json.decodeFromString(ClaimResponse.serializer(), it) }
    }

    suspend fun list(
        path: String,
        query: String = "",
        sort: String = "name",
        dir: String = "asc",
        // The server pages at 500 by default. A folder of a thousand files showed
        // the first five hundred and said nothing, which is the kind of quiet
        // truncation that looks like missing files. This asks for the server's
        // maximum and the screen says so when it hits it.
        limit: Int = LIST_LIMIT,
        // Where the page starts. A caller that needs every row walks the pages;
        // asking for a bigger limit only moves the cliff.
        offset: Int = 0,
    ): ListingDto {
        val enc: (String) -> String = { java.net.URLEncoder.encode(it, "UTF-8") }
        val url = "/api/files?path=${enc(path)}&sort=$sort&dir=$dir&limit=$limit&offset=$offset" +
            if (query.isNotBlank()) "&q=${enc(query)}" else ""
        return send(builder(url).get().build()) { json.decodeFromString(ListingDto.serializer(), it) }
    }

    /**
     * Every file in a folder, walked page by page.
     *
     * One request is not the folder: the server caps a page at 2,000 rows, so a
     * folder bigger than that used to hide its older rows from anything that only
     * asked once. Only the rows the caller keeps stay in memory, so a folder of any
     * size costs a page at a time rather than a listing at a time.
     */
    suspend fun eachFile(path: String, limit: Int = LIST_LIMIT, onPage: (List<FileDto>) -> Unit) {
        var offset = 0
        while (true) {
            val page = try {
                list(path = path, limit = limit, offset = offset)
            } catch (e: ApiException) {
                // A folder the server does not have yet holds nothing. The camera folder is
                // whatever the user picked, and the first backup pass creates it by uploading
                // into it, so a walk that starts before that pass must read as empty rather
                // than fail the pass. Every other failure is still a failure.
                if (e.status == 404 && e.code == "not_found") return
                throw e
            }
            onPage(page.files)
            if (page.files.size < limit) return
            offset += page.files.size
        }
    }

    /** The server's thumbnail for a file, for a row or a card. Needs the same auth as any other call. */
    fun thumbUrl(id: String): String = url("/api/files/$id/thumb")

    /** The whole file, for the viewer: the thumb is scaled down and cannot be zoomed. */
    fun fileUrl(id: String): String = url("/api/files/$id")

    /** The bytes of a file, for saving it on the device. */
    suspend fun fileBytes(id: String): ByteArray = withContext(io) {
        val request = builder("/api/files/$id").get().build()
        client.newCall(request).execute().use { response ->
            if (!response.isSuccessful) throw ApiException(response.code, "http_${response.code}", response.message)
            response.body?.bytes() ?: ByteArray(0)
        }
    }

    /** Storage and per-type totals, the numbers the site's Settings screen shows. */
    suspend fun stats(): StatsDto =
        send(builder("/api/settings/stats").get().build()) { json.decodeFromString(StatsDto.serializer(), it) }

    /** The metadata archive: every record as JSON and CSV, the site's Export all. */
    suspend fun exportAllBytes(): ByteArray = withContext(io) {
        val request = builder("/api/settings/export-all").get().build()
        client.newCall(request).execute().use { response ->
            if (!response.isSuccessful) throw ApiException(response.code, "http_${response.code}", response.message)
            response.body?.bytes() ?: ByteArray(0)
        }
    }

    /**
     * Every stored file in one zip, the site's Backup all files. The server streams
     * it; the app holds it in memory to hand it to Downloads, which is why the
     * screen asks for a size estimate before starting.
     */
    suspend fun backupAllBytes(): ByteArray = withContext(io) {
        val request = builder("/api/backup/all").get().build()
        client.newCall(request).execute().use { response ->
            if (!response.isSuccessful) throw ApiException(response.code, "http_${response.code}", response.message)
            response.body?.bytes() ?: ByteArray(0)
        }
    }

    suspend fun backupEstimate(): Long =
        send(builder("/api/backup/all/estimate").get().build()) {
            json.decodeFromString(BackupEstimateDto.serializer(), it).bytes
        }

    /** The bytes of a folder as a zip, the same archive the site's Zip button gives. */
    suspend fun folderZipBytes(id: String): ByteArray = withContext(io) {
        val request = builder("/api/folders/$id/zip").get().build()
        client.newCall(request).execute().use { response ->
            if (!response.isSuccessful) throw ApiException(response.code, "http_${response.code}", response.message)
            response.body?.bytes() ?: ByteArray(0)
        }
    }

    /** Mint a bearer API token using the session cookie from login(). */
    suspend fun createApiToken(name: String): String {
        val body = json.encodeToString(CreateTokenRequest.serializer(), CreateTokenRequest(name))
            .toRequestBody("application/json".toMediaType())
        return send(builder("/api/tokens").post(body).build()) { json.decodeFromString(CreateTokenResponse.serializer(), it).token }
    }

    /** Every design the server knows: tokens, and the optional sheet a design names. */
    suspend fun designJson(): DesignsDto =
        send(builder("/api/design.json").get().build()) { json.decodeFromString(DesignsDto.serializer(), it) }

    suspend fun me(): SettingsResponse =
        send(builder("/api/settings").get().build()) { json.decodeFromString(SettingsResponse.serializer(), it) }

    suspend fun saveSettings(patch: Map<String, String>): SettingsResponse {
        val body = json.encodeToString(kotlinx.serialization.json.JsonObject.serializer(),
            kotlinx.serialization.json.JsonObject(patch.mapValues { kotlinx.serialization.json.JsonPrimitive(it.value) }))
            .toRequestBody("application/json".toMediaType())
        return send(builder("/api/settings").patch(body).build()) { json.decodeFromString(SettingsResponse.serializer(), it) }
    }

    suspend fun shares(): List<ShareDto> =
        send(builder("/api/shares").get().build()) { json.decodeFromString(SharesResponse.serializer(), it).shares }

    suspend fun createShare(fileId: String, hours: Int?, password: String? = null): ShareDto {
        // The password is optional and the site sends it in the same field; an
        // empty string means no password, so it is left out entirely.
        val payload = buildString {
            append("{\"file_id\":")
            append(json.encodeToString<String>(fileId))
            if (hours != null) { append(",\"expires_hours\":").append(hours) }
            if (!password.isNullOrEmpty()) { append(",\"password\":").append(json.encodeToString<String>(password)) }
            append("}")
        }
        val body = payload.toRequestBody("application/json".toMediaType())
        return send(builder("/api/shares").post(body).build()) { json.decodeFromString(CreateShareResponse.serializer(), it).share }
    }

    suspend fun revokeShare(id: String) {
        send(builder("/api/shares/$id").delete().build()) { it }
    }

    suspend fun webhookTokens(): List<WebhookTokenDto> =
        send(builder("/api/webhooks/tokens").get().build()) { json.decodeFromString(WebhookTokensResponse.serializer(), it).tokens }

    // The secret comes back once and is never shown again, so the caller has to
    // show it to the user in that same breath. The token that comes with it holds
    // the server's own curl, so the app never builds one that drifts.
    suspend fun createWebhookToken(
        name: String,
        path: String,
        maxBytes: Long = 0,
        expiresHours: Int = 0,
    ): WebhookTokenCreated {
        val payload = buildString {
            append("{\"name\":").append(json.encodeToString<String>(name))
            append(",\"path\":").append(json.encodeToString<String>(path))
            if (maxBytes > 0) { append(",\"max_bytes\":").append(maxBytes) }
            if (expiresHours > 0) { append(",\"expires_hours\":").append(expiresHours) }
            append("}")
        }
        return send(builder("/api/webhooks/tokens").post(payload.toRequestBody("application/json".toMediaType())).build()) {
            json.decodeFromString(WebhookTokenCreated.serializer(), it)
        }
    }

    suspend fun updateWebhookToken(id: String, enabled: Boolean) {
        val payload = """{"enabled":$enabled}"""
        send(builder("/api/webhooks/tokens/$id").patch(payload.toRequestBody("application/json".toMediaType())).build()) { it }
    }

    suspend fun deleteWebhookToken(id: String) {
        send(builder("/api/webhooks/tokens/$id").delete().build()) { it }
    }

    suspend fun webhookTokenLog(id: String): List<WebhookHitDto> =
        send(builder("/api/webhooks/tokens/$id/log").get().build()) {
            json.decodeFromString(WebhookHitsResponse.serializer(), it).hits
        }

    suspend fun endpoints(): List<EndpointDto> =
        send(builder("/api/webhooks/endpoints").get().build()) {
            json.decodeFromString(EndpointsResponse.serializer(), it).endpoints
        }

    // Returns the signing secret, which the server shows once.
    suspend fun createEndpoint(name: String, url: String, events: String): String {
        val list = events.split(",").map { it.trim() }.filter { it.isNotEmpty() }
        val payload = buildString {
            append("{\"name\":").append(json.encodeToString<String>(name))
            append(",\"url\":").append(json.encodeToString<String>(url))
            append(",\"events\":[")
            append(list.joinToString(",") { json.encodeToString<String>(it) })
            append("]}")
        }
        return send(builder("/api/webhooks/endpoints").post(payload.toRequestBody("application/json".toMediaType())).build()) {
            json.decodeFromString(EndpointCreated.serializer(), it).secret
        }
    }

    suspend fun deleteEndpoint(id: String) {
        send(builder("/api/webhooks/endpoints/$id").delete().build()) { it }
    }

    suspend fun testEndpoint(id: String): EndpointTestResult =
        send(builder("/api/webhooks/endpoints/$id/test").post("".toRequestBody()).build()) {
            json.decodeFromString(EndpointTestResult.serializer(), it)
        }

    suspend fun endpointLog(id: String): List<DeliveryDto> =
        send(builder("/api/webhooks/endpoints/$id/log").get().build()) {
            json.decodeFromString(DeliveriesResponse.serializer(), it).deliveries
        }

    suspend fun devices(): DevicesResponse =
        send(builder("/api/devices").get().build()) { json.decodeFromString(DevicesResponse.serializer(), it) }

    suspend fun revokeDevice(id: String) {
        send(builder("/api/devices/$id").delete().build()) { it }
    }

    suspend fun trash(): TrashResponse =
        send(builder("/api/trash").get().build()) { json.decodeFromString(TrashResponse.serializer(), it) }

    suspend fun restore(id: String) {
        send(builder("/api/trash/$id/restore").post("".toRequestBody()).build()) { it }
    }

    suspend fun purge(id: String) {
        send(builder("/api/trash/$id").delete().build()) { it }
    }

    suspend fun deleteFile(id: String) {
        send(builder("/api/files/$id").delete().build()) { it }
    }

    // One request for a whole selection: move every chosen file to a folder, or
    // trash them together. The site does the same, so a large selection is one
    // round trip rather than one per file.
    suspend fun batch(ids: List<String>, op: String, path: String? = null) {
        val payload = buildString {
            append("{\"ids\":[")
            append(ids.joinToString(",") { json.encodeToString<String>(it) })
            append("],\"op\":")
            append(json.encodeToString<String>(op))
            if (path != null) { append(",\"path\":").append(json.encodeToString<String>(path)) }
            append("}")
        }
        send(builder("/api/files/batch").post(payload.toRequestBody("application/json".toMediaType())).build()) { it }
    }

    suspend fun rename(id: String, name: String) {
        val payload = """{"name":${json.encodeToString<String>(name)}}"""
        send(builder("/api/files/$id").patch(payload.toRequestBody("application/json".toMediaType())).build()) { it }
    }

    suspend fun emptyTrash() {
        send(builder("/api/trash/empty").post("".toRequestBody()).build()) { it }
    }

    suspend fun newFolder(path: String, name: String) {
        val payload = """{"path":${json.encodeToString<String>(path)},"name":${json.encodeToString<String>(name)}}"""
        send(builder("/api/folders").post(payload.toRequestBody("application/json".toMediaType())).build()) { it }
    }

    // ---- chunked upload ----

    suspend fun initUpload(path: String, name: String, size: Long, sha256: String, chunkSize: Int): InitUploadResponse {
        val body = json.encodeToString(InitUploadRequest.serializer(), InitUploadRequest(path, name, size, sha256, chunkSize))
            .toRequestBody("application/json".toMediaType())
        return send(builder("/api/upload/init").post(body).build()) { json.decodeFromString(InitUploadResponse.serializer(), it) }
    }

    suspend fun uploadState(id: String): UploadStateDto =
        send(builder("/api/upload/$id/state").get().build()) { json.decodeFromString(UploadStateDto.serializer(), it) }

    suspend fun putChunk(id: String, index: Int, bytes: ByteArray, sha256: String) {
        val body = bytes.toRequestBody("application/octet-stream".toMediaType())
        val request = builder("/api/upload/$id/$index").put(body).header("X-Chunk-Sha256", sha256).build()
        send(request) { it }
    }

    suspend fun finishUpload(id: String): FinishUploadResponse =
        send(builder("/api/upload/$id/finish").post("".toRequestBody()).build()) {
            json.decodeFromString(FinishUploadResponse.serializer(), it)
        }

    /** Upload a local file in chunks, resuming whatever the server already has. */
    suspend fun uploadFile(file: File, remotePath: String, onProgress: (Float) -> Unit = {}): FileDto {
        val chunkSize = 4 * 1024 * 1024
        val fullSha = sha256Of(file)
        val init = initUpload(remotePath, file.name, file.length(), fullSha, chunkSize)
        val state = runCatching { uploadState(init.id) }.getOrNull()
        val have = state?.received?.toSet() ?: emptySet()
        val count = state?.chunkCount ?: init.chunkCount
        file.inputStream().use { input ->
            val buffer = ByteArray(chunkSize)
            for (index in 0 until count) {
                val read = readFully(input, buffer)
                if (index in have) continue
                val chunk = buffer.copyOf(read)
                putChunk(init.id, index, chunk, sha256Of(chunk))
                onProgress((index + 1).toFloat() / count)
            }
        }
        return finishUpload(init.id).file
    }

    private fun readFully(input: java.io.InputStream, buffer: ByteArray): Int {
        var total = 0
        while (total < buffer.size) {
            val n = input.read(buffer, total, buffer.size - total)
            if (n <= 0) break
            total += n
        }
        return total
    }

    fun sha256Of(file: File): String = java.security.MessageDigest.getInstance("SHA-256").run {
        file.inputStream().use { input ->
            val buf = ByteArray(1 shl 16)
            while (true) {
                val n = input.read(buf)
                if (n <= 0) break
                update(buf, 0, n)
            }
        }
        digest().joinToString("") { "%02x".format(it) }
    }

    fun sha256Of(bytes: ByteArray): String =
        java.security.MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }

    @Suppress("unused")
    private fun filePart(file: File): MultipartBody.Part =
        MultipartBody.Part.createFormData("file", file.name, file.asRequestBody("application/octet-stream".toMediaType()))

    @Suppress("unused")
    private fun rawBody(file: File): RequestBody = file.asRequestBody("application/octet-stream".toMediaType())
}
