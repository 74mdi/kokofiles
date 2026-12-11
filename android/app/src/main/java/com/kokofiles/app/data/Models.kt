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
    val enabled: Boolean = true,
)

@Serializable
data class WebhookTokensResponse(val tokens: List<WebhookTokenDto> = emptyList())

@Serializable
data class DeviceDto(
    val id: String,
    val name: String,
    val platform: String = "android",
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

@Serializable
data class ClaimRequest(val code: String, val name: String, val platform: String = "android")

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
data class SettingsResponse(val settings: SettingsDto = SettingsDto())

@Serializable
data class TrashResponse(
    val files: List<FileDto> = emptyList(),
    val folders: List<FolderDto> = emptyList(),
    @SerialName("retention_days") val retentionDays: Int = 0,
)

@Serializable
data class WebhookTokenCreated(val secret: String = "")

@Serializable
data class ErrorDto(val error: String = "", val message: String = "")

@Serializable
data class CreateTokenRequest(val name: String)

@Serializable
data class CreateTokenResponse(val id: String, val token: String, val note: String = "")
