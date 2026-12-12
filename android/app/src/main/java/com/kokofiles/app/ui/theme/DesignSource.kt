package com.kokofiles.app.ui.theme

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import com.kokofiles.app.data.DesignTokensDto
import kotlinx.serialization.json.Json

/**
 * The app's half of "a design is data".
 *
 * The web client wears whatever /api/design.json says; this is the same payload
 * turned into [KFilesTokens] so the phone wears it too. The bundled Ink and Trove
 * tables in Theme.kt stay as the offline fallback: a phone that has never reached
 * the server still has a design, and a design the server has removed falls back to
 * the first one it sends rather than leaving the app with nothing.
 *
 * Fonts are the one place the payload cannot be obeyed literally. The json carries
 * CSS stacks ("Alata, Helvetica Neue, Arial, sans-serif"); a phone can only use a
 * family it ships. [fontFor] maps the first name in the stack to a bundled family
 * and otherwise falls back by the stack's generic tail, so a design that names a
 * font we do not ship still gets a sensible face instead of a crash.
 */
private val json = Json { ignoreUnknownKeys = true; explicitNulls = false }

fun designsFromJson(raw: String): Map<String, DesignTokensDto> = runCatching {
    json.decodeFromString<com.kokofiles.app.data.DesignsDto>(raw).designs
}.getOrDefault(emptyMap())

private fun hex(value: String?, fallback: Color): Color {
    val v = value?.trim()?.removePrefix("#") ?: return fallback
    return when (v.length) {
        6 -> runCatching { Color(0xFF000000 or v.toLong(16)) }.getOrDefault(fallback)
        8 -> runCatching { Color(v.toLong(16)) }.getOrDefault(fallback)
        else -> fallback
    }
}

private fun px(value: String?): Int? =
    value?.trim()?.removeSuffix("px")?.trim()?.toFloatOrNull()?.toInt()

private fun fontFor(stack: String?, fallback: FontFamily): FontFamily {
    val s = stack?.lowercase() ?: return fallback
    val first = s.split(',').firstOrNull()?.trim()?.trim('"', '\'') ?: ""
    return when {
        first.contains("space grotesk") -> Fonts.SpaceGrotesk
        first.contains("instrument sans") -> Fonts.InstrumentSans
        first.contains("alata") -> Fonts.Alata
        first.contains("ibm plex mono") || first.contains("source code pro") -> Fonts.PlexMono
        s.contains("monospace") -> Fonts.PlexMono
        s.contains("serif") && !s.contains("sans-serif") -> FontFamily.Serif
        else -> fallback
    }
}

/**
 * A design from the server, or the built-in fallback when the payload has no entry
 * for it. [base] is the bundled table for that id, used for anything the payload
 * leaves out.
 */
fun tokensFromDto(
    dto: DesignTokensDto,
    base: KFilesTokens,
    dark: Boolean,
    density: String,
    accent: String,
): KFilesTokens {
    val c = if (dark) dto.colors.dark else dto.colors.light
    val compact = density == "compact"
    return base.copy(
        id = dto.id,
        sheet = dto.sheet ?: "",
        name = dto.name,
        blurb = dto.blurb ?: "",
        bg = hex(c["bg"], base.bg),
        fg = hex(c["fg"], base.fg),
        muted = hex(c["muted"], base.muted),
        line = hex(c["line"], base.line),
        surface = hex(c["surface"], base.surface),
        surface2 = hex(c["surface2"], base.surface2),
        accent = hex(accent.ifBlank { c["accent"] }, base.accent),
        accentFg = hex(c["accent_fg"], base.accentFg),
        danger = hex(c["danger"], base.danger),
        success = hex(c["success"], base.success),
        radius = px(dto.radius["base"]) ?: base.radius,
        radiusLg = px(dto.radius["lg"]) ?: base.radiusLg,
        radiusSm = px(dto.radius["sm"]) ?: base.radiusSm,
        rowHeight = if (compact) 36 else (px(dto.density["row"]) ?: base.rowHeight),
        rowPad = if (compact) 8 else (px(dto.density["pad"]) ?: base.rowPad),
        display = fontFor(dto.typography.display, base.display),
        ui = fontFor(dto.typography.ui, base.ui),
        mono = fontFor(dto.typography.mono, base.mono),
    )
}
