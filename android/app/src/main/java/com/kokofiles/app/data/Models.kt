package com.kokofiles.app.data

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
data class LoginRequest(val username: String, val password: String)

@Serializable
data class LoginResponse(val ok: Boolean = false, val user: UserDto? = null)

@Serializable
data class UserDto(val id: String, val username: String)

@Serializable
data class FileDto(
    val id: String,
    val name: String,
    val size: Long,
    val mime: String = "application/octet-stream",
    val sha256: String = "",
    val path: String = "",
    @SerialName("created_at") val createdAt: Long = 0,
    @SerialName("updated_at") val updatedAt: Long = 0,
    val thumb: Boolean = false,
)

@Serializable
data class FolderDto(
    val id: String,
    val name: String,
    val path: String,
    @SerialName("updated_at") val updatedAt: Long = 0,
)

@Serializable
data class ListingDto(
    val path: String = "/",
    val folder: FolderDto? = null,
    val breadcrumbs: List<CrumbDto> = emptyList(),
    val folders: List<FolderDto> = emptyList(),
    val files: List<FileDto> = emptyList(),
    // What the folder holds, as opposed to what this page carries. The two differ
    // when a folder has more than one page, and the screen says so.
    @SerialName("total_files") val totalFiles: Int = 0,
    @SerialName("total_folders") val totalFolders: Int = 0,
)

@Serializable
data class CrumbDto(val name: String, val path: String)

@Serializable
data class InitUploadRequest(
    val path: String,
    val name: String,
    val size: Long,
    val sha256: String,
    @SerialName("chunk_size") val chunkSize: Int,
)

@Serializable
data class InitUploadResponse(
    val id: String,
    @SerialName("chunk_size") val chunkSize: Int,
    @SerialName("chunk_count") val chunkCount: Int,
    val received: List<Int> = emptyList(),
)

@Serializable
data class UploadStateDto(
    val id: String,
    val received: List<Int> = emptyList(),
    val missing: List<Int> = emptyList(),
    @SerialName("chunk_size") val chunkSize: Int,
    @SerialName("chunk_count") val chunkCount: Int,
    val status: String = "open",
)

@Serializable
data class FinishUploadResponse(val file: FileDto, val deduped: Boolean = false, @SerialName("saved_bytes") val savedBytes: Long = 0)

@Serializable
data class ShareDto(
    val id: String,
    val slug: String,
    val name: String = "",
    @SerialName("expires_at") val expiresAt: Long? = null,
    val password: Boolean = false,
    val downloads: Int = 0,
    val revoked: Boolean = false,
)

@Serializable
data class SharesResponse(val shares: List<ShareDto> = emptyList())

@Serializable
data class CreateShareRequest(
    @SerialName("file_id") val fileId: String,
    @SerialName("expires_hours") val expiresHours: Int? = null,
    val password: String? = null,
)

@Serializable
data class CreateShareResponse(val share: ShareDto)

@Serializable
data class WebhookTokenDto(
    val id: String,
    val name: String,
    val prefix: String = "",
    val path: String? = null,
    @SerialName("max_bytes") val maxBytes: Long = 0,
    @SerialName("expires_at") val expiresAt: Long? = null,
    val enabled: Boolean = true,
    // the server hands back the exact curl for this token, so the app shows its
    // own rather than building one that can drift from the server's
    val curl: String = "",
)

@Serializable
data class WebhookTokensResponse(val tokens: List<WebhookTokenDto> = emptyList())

@Serializable
data class WebhookHitDto(
    val ts: Long = 0,
    val filename: String? = null,
    val bytes: Long = 0,
    val status: Int = 0,
    val result: String = "",
)

@Serializable
data class WebhookHitsResponse(val hits: List<WebhookHitDto> = emptyList())

@Serializable
data class EndpointDto(
    val id: String,
    val name: String,
    val url: String = "",
    val events: List<String> = emptyList(),
    val enabled: Boolean = true,
)

@Serializable
data class EndpointsResponse(val endpoints: List<EndpointDto> = emptyList())

@Serializable
data class EndpointCreated(val endpoint: EndpointDto? = null, val secret: String = "")

@Serializable
data class EndpointTestResult(val ok: Boolean = false, val status: Int = 0, val error: String? = null)

@Serializable
data class DeliveryDto(
    @SerialName("created_at") val createdAt: Long = 0,
    val type: String = "",
    val attempts: Int = 0,
    val state: String = "",
    @SerialName("last_status") val lastStatus: Int? = null,
)

@Serializable
data class DeliveriesResponse(val deliveries: List<DeliveryDto> = emptyList())

@Serializable
data class DeviceDto(
    val id: String,
    val name: String,
    // No default: a row the server recorded without a platform must not be relabelled
    // Android by the client, which is the same invention one layer further out.
    val platform: String = "unknown",
    @SerialName("last_seen_at") val lastSeenAt: Long? = null,
    @SerialName("revoked_at") val revokedAt: Long? = null,
)

@Serializable
data class DevicesResponse(val devices: List<DeviceDto> = emptyList(), val fingerprint: String = "")

@Serializable
data class PairQrResponse(
    val code: String,
    val payload: String = "",
    val svg: String = "",
    @SerialName("expires_at") val expiresAt: Long = 0,
    val fingerprint: String = "",
    val url: String = "",
)

// The platform is sent, not defaulted. kotlinx.serialization omits a value equal to its
// default unless the property says otherwise, which is how the app came to send no platform
// at all and every device row came to be labelled by the server's guess.
@OptIn(kotlinx.serialization.ExperimentalSerializationApi::class)
@Serializable
data class ClaimRequest(
    val code: String,
    val name: String,
    @kotlinx.serialization.EncodeDefault val platform: String = "android",
)

@Serializable
data class ClaimResponse(val ok: Boolean = false, @SerialName("device_id") val deviceId: String = "", val token: String = "")

@Serializable
data class SettingsDto(
    val design: String = "ink",
    val theme: String = "system",
    val scale: String = "stone",
    val accent: String = "",
    val density: String = "comfortable",
    @SerialName("reduced_motion") val reducedMotion: String = "auto",
)

@Serializable
data class StorageDto(
    val files: Int = 0,
    @SerialName("logical_bytes") val logicalBytes: Long = 0,
    @SerialName("stored_bytes") val storedBytes: Long = 0,
    @SerialName("saved_bytes") val savedBytes: Long = 0,
    // Bytes the disk holds only because something sits in the trash. The site's
    // "On disk" counts them, so this one has to as well or the two clients print
    // different answers to the same question.
    @SerialName("trash_files") val trashFiles: Int = 0,
    @SerialName("trash_bytes") val trashBytes: Long = 0,
)

@Serializable
data class TypeStatDto(val mime: String = "", val bytes: Long = 0, val files: Int = 0)

@Serializable
data class StatsDto(
    val storage: StorageDto = StorageDto(),
    @SerialName("by_type") val byType: List<TypeStatDto> = emptyList(),
)

@Serializable
data class SettingsResponse(val settings: SettingsDto = SettingsDto())

@Serializable
data class TrashResponse(
    val files: List<FileDto> = emptyList(),
    val folders: List<FolderDto> = emptyList(),
    @SerialName("retention_days") val retentionDays: Int = 0,
)

@Serializable
data class WebhookTokenCreated(val secret: String = "", val token: WebhookTokenDto? = null)

@Serializable
data class ErrorDto(val error: String = "", val message: String = "")

@Serializable
data class CreateTokenRequest(val name: String)

@Serializable
data class CreateTokenResponse(val id: String, val token: String, val note: String = "")

@Serializable
data class BackupEstimateDto(val bytes: Long = 0, val files: Int = 0)

/**
 * One design from /api/design.json. The shape is the server's, not the app's:
 * colours for both themes, three font stacks, radii, motion and density. Nothing
 * here names a design, so a design the app has never heard of parses fine.
 */
@Serializable
data class DesignTokensDto(
    val id: String,
    val name: String = "",
    val blurb: String? = null,
    val sheet: String? = null,
    val colors: DesignColorsDto = DesignColorsDto(),
    val typography: DesignTypographyDto = DesignTypographyDto(),
    val radius: Map<String, String> = emptyMap(),
    val motion: Map<String, String> = emptyMap(),
    val density: Map<String, String> = emptyMap(),
)

@Serializable
data class DesignColorsDto(
    val light: Map<String, String> = emptyMap(),
    val dark: Map<String, String> = emptyMap(),
)

@Serializable
data class DesignTypographyDto(
    val display: String = "",
    val ui: String = "",
    val mono: String = "",
)

@Serializable
data class DesignsDto(
    val version: Int = 1,
    val designs: Map<String, DesignTokensDto> = emptyMap(),
)
