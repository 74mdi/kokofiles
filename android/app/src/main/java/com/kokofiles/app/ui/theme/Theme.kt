package com.kokofiles.app.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.material3.Text
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import com.kokofiles.app.R
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.kokofiles.app.data.DesignTokensDto

/**
 * The same token names the web client uses. Two complete designs, one theme function:
 * switching design is a data change, never a component change.
 */
data class KFilesTokens(
    val id: String,
    // The structural sheet this design names for itself, if any. Empty means the
    // design is tokens only and gets the base structure: no component matches on a
    // design id any more, only on whether a sheet was named.
    val sheet: String = "",
    val name: String = "",
    val blurb: String = "",
    val radiusSm: Int = 2,
    val bg: Color,
    val fg: Color,
    val muted: Color,
    val line: Color,
    // Boundaries that carry meaning: the outline of a checkbox you are meant to hit,
    // the edge between two rows. `line` measures 1.2:1 in both appearances, which is
    // fine for decoration and invisible for a control.
    val lineStrong: Color,
    // What the design decides, named. These used to be `tokens.sheet.isEmpty()`
    // branches inside the screens, so switching design changed what a screen said
    // rather than only how it looked.
    val eyebrow: Boolean = false,
    val pinned: Boolean = false,
    val statusMono: Boolean = true,
    val rowRules: Boolean = true,
    // The spacing scale. Screens were picking their own 4, 8, 12, 16, 20 and 24 out of
    // the air, so a design could tune its radii and its type but not its density.
    val space1: Int = 4,
    val space2: Int = 8,
    val space3: Int = 12,
    val space4: Int = 16,
    val space5: Int = 20,
    val space6: Int = 24,
    val surface: Color,
    val surface2: Color,
    val accent: Color,
    val accentFg: Color,
    val danger: Color,
    val success: Color,
    val radius: Int,
    // the site's --kf-radius-lg: cards and drop zones, one step softer than a button
    val radiusLg: Int,
    val rowHeight: Int,
    // the site's --kf-row-pad: density switches the row height and this together
    val rowPad: Int,
    val display: FontFamily,
    val ui: FontFamily,
    val mono: FontFamily,
)

// The same families the web client ships, subset to latin and bundled here so the
// two clients are one type stack rather than the app falling back to the
// platform's serif and sans.
internal object Fonts {
val SpaceGrotesk = FontFamily(
    Font(R.font.space_grotesk_400, FontWeight.Normal),
    Font(R.font.space_grotesk_600, FontWeight.SemiBold),
)
val InstrumentSans = FontFamily(
    Font(R.font.instrument_sans_400, FontWeight.Normal),
    Font(R.font.instrument_sans_600, FontWeight.SemiBold),
)
val Alata = FontFamily(Font(R.font.alata_400, FontWeight.Normal))
val PlexMono = FontFamily(
    Font(R.font.ibm_plex_mono_400, FontWeight.Normal),
    Font(R.font.ibm_plex_mono_500, FontWeight.Medium),
)
}

private val InkLight = KFilesTokens(
    id = "ink",
    sheet = "",
    name = "Ink",
    blurb = "Strict monochrome, Space Grotesk, hairlines, compact rows.", bg = Color(0xFFFAFAF9), fg = Color(0xFF1C1917), muted = Color(0xFF78716C), line = Color(0xFFE7E5E4), lineStrong = Color(0xFF8A817C),
    surface = Color(0xFFFFFFFF), surface2 = Color(0xFFF5F5F4), accent = Color(0xFF1C1917), accentFg = Color(0xFFFAFAF9),
    danger = Color(0xFFB42318), success = Color(0xFF1B6B33), radius = 4, radiusLg = 6, rowHeight = 44, rowPad = 12,
    display = Fonts.SpaceGrotesk, ui = Fonts.SpaceGrotesk, mono = Fonts.PlexMono,
)

private val InkDark = InkLight.copy(
    bg = Color(0xFF0C0A09), fg = Color(0xFFFAFAF9), muted = Color(0xFFA8A29E), line = Color(0xFF292524), lineStrong = Color(0xFF6B615C),
    surface = Color(0xFF141211), surface2 = Color(0xFF1C1917), accent = Color(0xFFFAFAF9), accentFg = Color(0xFF0C0A09),
    danger = Color(0xFFFF8A80), success = Color(0xFF7DD99A),
)

private val TroveLight = KFilesTokens(
    id = "trove",
    sheet = "trove",
    name = "Trove",
    blurb = "Ink and paper, Alata and Instrument Sans, tonal surfaces, softer radii.", eyebrow = true, pinned = true, statusMono = false, rowRules = false, bg = Color(0xFFFAFAFA), fg = Color(0xFF111113), muted = Color(0xFF52525B), line = Color(0xFFE4E4E7), lineStrong = Color(0xFF8A817C),
    surface = Color(0xFFFFFFFF), surface2 = Color(0xFFF4F4F5), accent = Color(0xFF18181B), accentFg = Color(0xFFFFFFFF),
    danger = Color(0xFFBA1A1A), success = Color(0xFF146C2E), radius = 6, radiusLg = 10, rowHeight = 48, rowPad = 12,
    display = Fonts.Alata, ui = Fonts.InstrumentSans, mono = Fonts.PlexMono,
)

private val TroveDark = TroveLight.copy(
    bg = Color(0xFF0F0F10), fg = Color(0xFFF4F4F5), muted = Color(0xFFA1A1AA), line = Color(0xFF27272A), lineStrong = Color(0xFF78716C),
    surface = Color(0xFF18181B), surface2 = Color(0xFF222225), accent = Color(0xFFF4F4F5), accentFg = Color(0xFF111113),
    danger = Color(0xFFFFB4AB), success = Color(0xFF7DD99A),
)

fun tokensFor(
    design: String,
    dark: Boolean,
    density: String = "comfortable",
    scale: String = "stone",
    accent: String = "",
    designs: Map<String, DesignTokensDto> = emptyMap(),
): KFilesTokens {
    // The server's payload wins; the bundled tables are the fallback for a phone
    // that has never reached a server, and for anything the payload leaves out.
    val bundled = when (design) {
        "trove" -> if (dark) TroveDark else TroveLight
        else -> if (dark) InkDark else InkLight
    }
    val dto = designs[design]
    val base = if (dto != null) tokensFromDto(dto, bundled, dark, density, accent) else bundled
    // Compact is the same palette with tighter rows, which is what the site's
    // density setting was always meant to do and, until now, did not.
    val densed = if (density == "compact") base.copy(rowHeight = 36, rowPad = 8) else base
    // The neutral scale replaces the greys and nothing else, the same way the site's
    // data-scale blocks do: the design still owns type, radii and density.
    val palette = NEUTRALS[scale]?.let { if (dark) it.second else it.first }
    val scaled = if (palette != null) {
        densed.copy(
            bg = palette.bg,
            fg = palette.fg,
            muted = palette.muted,
            line = palette.line,
            surface = palette.surface,
            surface2 = palette.surface2,
        )
    } else {
        densed
    }
    val custom = parseHexColour(accent)
    return if (custom != null) scaled.copy(accent = custom) else scaled
}

/** A colour from the accent field, or null when it is blank or unreadable. */
private fun parseHexColour(value: String): Color? {
    val clean = value.trim().removePrefix("#")
    if (clean.length != 6) return null
    val rgb = clean.toLongOrNull(16) ?: return null
    return Color(0xFF000000L or rgb)
}

val LocalTokens = androidx.compose.runtime.staticCompositionLocalOf { InkLight }

private fun typographyFor(tokens: KFilesTokens) = Typography(
    displaySmall = TextStyle(fontFamily = tokens.display, fontSize = 28.sp, fontWeight = FontWeight.Normal),
    headlineMedium = TextStyle(fontFamily = tokens.display, fontSize = 22.sp, fontWeight = FontWeight.Normal),
    titleMedium = TextStyle(fontFamily = tokens.ui, fontSize = 16.sp, fontWeight = FontWeight.SemiBold),
    bodyMedium = TextStyle(fontFamily = tokens.ui, fontSize = 14.sp),
    bodySmall = TextStyle(fontFamily = tokens.ui, fontSize = 12.sp),
    labelSmall = TextStyle(fontFamily = tokens.mono, fontSize = 11.sp, letterSpacing = 0.6.sp),
)

@Composable
fun KFilesTheme(
    design: String,
    theme: String,
    density: String = "comfortable",
    scale: String = "stone",
    accent: String = "",
    designs: Map<String, DesignTokensDto> = emptyMap(),
    content: @Composable () -> Unit,
) {
    val dark = when (theme) {
        "dark" -> true
        "light" -> false
        else -> isSystemInDarkTheme()
    }
    val tokens = tokensFor(design, dark, density, scale, accent, designs)
    // Every Material role that would otherwise fall back to a purple default is
    // pinned to a token, including the ones NavigationBar and friends read.
    val scheme = if (dark) {
        darkColorScheme(
            primary = tokens.accent, onPrimary = tokens.accentFg,
            primaryContainer = tokens.surface2, onPrimaryContainer = tokens.fg,
            secondary = tokens.muted, onSecondary = tokens.bg,
            secondaryContainer = tokens.surface2, onSecondaryContainer = tokens.fg,
            tertiary = tokens.muted, onTertiary = tokens.bg,
            tertiaryContainer = tokens.surface2, onTertiaryContainer = tokens.fg,
            background = tokens.bg, onBackground = tokens.fg,
            surface = tokens.surface, onSurface = tokens.fg,
            surfaceVariant = tokens.surface2, onSurfaceVariant = tokens.muted,
            // The surface container roles are the ones Material fills a dialog,
            // a menu and a sheet with, and they are not derived from `surface`:
            // left unset they stay Material's own lavender-grey, which is how every
            // dialog in a strictly monochrome app came out purple. Pinned here, once,
            // so no dialog can reintroduce it.
            surfaceDim = tokens.bg, surfaceBright = tokens.surface,
            surfaceContainerLowest = tokens.surface, surfaceContainerLow = tokens.surface,
            surfaceContainer = tokens.surface, surfaceContainerHigh = tokens.surface,
            surfaceContainerHighest = tokens.surface2,
            inverseSurface = tokens.fg, inverseOnSurface = tokens.bg,
            outline = tokens.line, outlineVariant = tokens.line, error = tokens.danger,
        )
    } else {
        lightColorScheme(
            primary = tokens.accent, onPrimary = tokens.accentFg,
            primaryContainer = tokens.surface2, onPrimaryContainer = tokens.fg,
            secondary = tokens.muted, onSecondary = tokens.surface,
            secondaryContainer = tokens.surface2, onSecondaryContainer = tokens.fg,
            tertiary = tokens.muted, onTertiary = tokens.surface,
            tertiaryContainer = tokens.surface2, onTertiaryContainer = tokens.fg,
            background = tokens.bg, onBackground = tokens.fg,
            surface = tokens.surface, onSurface = tokens.fg,
            surfaceVariant = tokens.surface2, onSurfaceVariant = tokens.muted,
            surfaceDim = tokens.bg, surfaceBright = tokens.surface,
            surfaceContainerLowest = tokens.surface, surfaceContainerLow = tokens.surface,
            surfaceContainer = tokens.surface, surfaceContainerHigh = tokens.surface,
            surfaceContainerHighest = tokens.surface2,
            inverseSurface = tokens.fg, inverseOnSurface = tokens.bg,
            outline = tokens.line, outlineVariant = tokens.line, error = tokens.danger,
        )
    }
    // Sharp corners: the radius is a token, and nothing is a pill.
    val corner = RoundedCornerShape(tokens.radius.dp)
    val shapes = Shapes(extraSmall = corner, small = corner, medium = corner, large = corner, extraLarge = corner)
    androidx.compose.runtime.CompositionLocalProvider(LocalTokens provides tokens) {
        MaterialTheme(colorScheme = scheme, typography = typographyFor(tokens), shapes = shapes, content = content)
    }
}

object KFilesDimens {
    val gutter = 16.dp
    val page = 20.dp
}

/**
 * The mono eyebrow the site puts above a title: ten sp at 0.14 em tracking, upper
 * case, muted. Same numbers as .kf-eyebrow in the web client.
 */
@Composable
fun Eyebrow(text: String, modifier: Modifier = Modifier) {
    val tokens = LocalTokens.current
    Text(
        text.uppercase(),
        style = TextStyle(
            fontFamily = tokens.mono, fontSize = 10.sp, letterSpacing = 1.4.sp,
            fontWeight = FontWeight.Normal, color = tokens.muted,
        ),
        modifier = modifier,
    )
}
