package app.mangiamundo.ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.material3.Typography
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import app.mangiamundo.R

/**
 * The palette of web/src/app.css, so every client looks the same: blue for the app and
 * for countries still to discover, gold once a country is tasted, platinum after a few
 * places, and a sparkling diamond once it is completed.
 */
data class AppColors(
    val bg: Color,
    val panel: Color,
    val panelRaised: Color,
    val line: Color,
    val text: Color,
    val muted: Color,
    val accent: Color,
    val onAccent: Color,
    /** Accent-coloured text on tinted backgrounds. */
    val accentText: Color,
    val danger: Color,
    val ocean: Color,
    val land: Color,
    val mapBorder: Color,
    val available: Color,
    val availableEdge: Color,
    val discovered: Color,
    val discoveredEdge: Color,
    val discoveredText: Color,
    val onDiscovered: Color,
    val platinum: Color,
    val platinumEdge: Color,
    /** The diamond's base fill on the map. */
    val completed: Color,
    val completedEdge: Color,
    val completedFacet: Color,
    val onCompleted: Color,
    /** Limited-time events and celebrations: something to act on, so the action colour. */
    val event: Color,
    /** The empty part of a progress bar, and its outline. */
    val track: Color,
    val trackEdge: Color,
) {
    /** The diamond as a surface: icy, with a hint of prism. */
    val diamond: Brush
        get() = Brush.linearGradient(
            0f to Color(0xFFF7FDFF),
            0.35f to Color(0xFFC9ECFD),
            0.5f to Color(0xFFF1EAFF),
            0.65f to Color(0xFFBDE5FB),
            1f to Color(0xFFF0FBFF),
        )

    /** Platinum as a surface: a cool metallic sheen. */
    val platinumMetal: Brush
        get() = Brush.linearGradient(
            0f to Color(0xFFF4F6F8),
            0.45f to Color(0xFFC3C8D0),
            0.6f to Color(0xFFEEF0F3),
            1f to Color(0xFFAAB1BB),
        )

    /** A full progress bar in icy blue with a bright band. */
    val diamondBar: Brush
        get() = Brush.horizontalGradient(listOf(completedEdge, Color(0xFFBFEAFF), completedEdge))
}

val LightColors = AppColors(
    bg = Color(0xFFF2F5F8),
    panel = Color(0xFFFFFFFF),
    panelRaised = Color(0xFFEEF3F8),
    line = Color(0xFFD5DEE8),
    text = Color(0xFF14263A),
    muted = Color(0xFF5A6A7D),
    accent = Color(0xFF2873C2),
    onAccent = Color(0xFFFFFFFF),
    accentText = Color(0xFF1D5A9E),
    danger = Color(0xFFB3261E),
    ocean = Color(0xFFDBE5EF),
    land = Color(0xFFFBFAF7),
    mapBorder = Color(0xFFCFD8E2),
    available = Color(0xFF2873C2),
    availableEdge = Color(0xFF1D5A9E),
    discovered = Color(0xFFE0A100),
    discoveredEdge = Color(0xFF8A6200),
    discoveredText = Color(0xFF7A5600),
    onDiscovered = Color(0xFF3D2A00),
    platinum = Color(0xFFC3C8D0),
    platinumEdge = Color(0xFF5F6773),
    completed = Color(0xFFE3F5FE),
    completedEdge = Color(0xFF2F8FC4),
    completedFacet = Color(0xFF8FCDEF),
    onCompleted = Color(0xFF0B4A6B),
    event = Color(0xFF2873C2),
    track = Color(0xFFDBE2EA),
    trackEdge = Color(0xFF8796A8),
)

val DarkColors = AppColors(
    bg = Color(0xFF0D1A28),
    panel = Color(0xFF132536),
    panelRaised = Color(0xFF1A3047),
    line = Color(0xFF28425D),
    text = Color(0xFFEAF1F8),
    muted = Color(0xFF93A6BB),
    accent = Color(0xFF5BA6EE),
    onAccent = Color(0xFF07182A),
    accentText = Color(0xFF8CC3F5),
    danger = Color(0xFFFF9D8A),
    ocean = Color(0xFF0A1726),
    land = Color(0xFF22364B),
    mapBorder = Color(0xFF0A1726),
    available = Color(0xFF3B8FD9),
    availableEdge = Color(0xFF8CC3F5),
    discovered = Color(0xFFF2C14E),
    discoveredEdge = Color(0xFFF2C14E),
    discoveredText = Color(0xFFF2C14E),
    onDiscovered = Color(0xFF2A1A00),
    platinum = Color(0xFFC9CED6),
    platinumEdge = Color(0xFFEEF1F5),
    completed = Color(0xFFE3F5FE),
    completedEdge = Color(0xFF8FD6FF),
    completedFacet = Color(0xFF8FCDEF),
    onCompleted = Color(0xFF0B4A6B),
    event = Color(0xFF5BA6EE),
    track = Color(0xFF24405C),
    trackEdge = Color(0xFF57708C),
)

val LocalAppColors = staticCompositionLocalOf { LightColors }

/** Nunito: a rounded sans, used in heavy weights. Shipped in res/font (SIL Open Font License). */
val Nunito = FontFamily(
    Font(R.font.nunito_regular, FontWeight.Normal),
    Font(R.font.nunito_medium, FontWeight.Medium),
    Font(R.font.nunito_semibold, FontWeight.SemiBold),
    Font(R.font.nunito_bold, FontWeight.Bold),
    Font(R.font.nunito_extrabold, FontWeight.ExtraBold),
    Font(R.font.nunito_black, FontWeight.Black),
)

/** The Material type scale in Nunito, one weight step heavier than Material's defaults. */
private val AppTypography = Typography().run {
    fun TextStyle.nunito(weight: FontWeight) = copy(fontFamily = Nunito, fontWeight = weight)
    copy(
        displayLarge = displayLarge.nunito(FontWeight.ExtraBold),
        displayMedium = displayMedium.nunito(FontWeight.ExtraBold),
        displaySmall = displaySmall.nunito(FontWeight.ExtraBold),
        headlineLarge = headlineLarge.nunito(FontWeight.Black),
        headlineMedium = headlineMedium.nunito(FontWeight.Black),
        headlineSmall = headlineSmall.nunito(FontWeight.Black),
        titleLarge = titleLarge.nunito(FontWeight.Black),
        titleMedium = titleMedium.nunito(FontWeight.Bold),
        titleSmall = titleSmall.nunito(FontWeight.Bold),
        bodyLarge = bodyLarge.nunito(FontWeight.Medium),
        bodyMedium = bodyMedium.nunito(FontWeight.Medium),
        bodySmall = bodySmall.nunito(FontWeight.Medium),
        labelLarge = labelLarge.nunito(FontWeight.ExtraBold),
        labelMedium = labelMedium.nunito(FontWeight.Bold),
        labelSmall = labelSmall.nunito(FontWeight.Bold),
    )
}

private fun c(hex: Long) = Color(0xFF000000 or hex)

/**
 * A map theme unlocked by levelling up, in its light or dark version: the colours of
 * web/src/lib/palettes.css over the classic ones. Medal colours never change, so gold,
 * platinum and diamond mean the same on every theme. Unknown ids read as classic.
 */
fun AppColors.withPalette(palette: String, dark: Boolean): AppColors = when (palette) {
    "night-market" -> if (dark) copy(
        bg = c(0x120a1f), panel = c(0x1b1030), panelRaised = c(0x251742), line = c(0x3a2660),
        ocean = c(0x0d0619), land = c(0x2a1d45), mapBorder = c(0x0d0619),
        accent = c(0xff5cb6), accentText = c(0xff9ad3), onAccent = c(0x22041a), event = c(0xff5cb6),
        available = c(0xe0409a), availableEdge = c(0xff8cc8), track = c(0x33215a),
    ) else copy(
        bg = c(0xf7f1fa), panel = c(0xffffff), panelRaised = c(0xf3e9f8), line = c(0xe3d3ec),
        ocean = c(0xece0f4), land = c(0xfffafd), mapBorder = c(0xdccbe6),
        accent = c(0xb8227a), accentText = c(0x9a1a66), onAccent = c(0xffffff), event = c(0xb8227a),
        available = c(0xd0368f), availableEdge = c(0x9a1a66), track = c(0xeadcf1),
    )
    "spice-route" -> if (dark) copy(
        bg = c(0x1c120c), panel = c(0x26180f), panelRaised = c(0x322016), line = c(0x4a3122),
        ocean = c(0x150d08), land = c(0x3a271b), mapBorder = c(0x150d08),
        accent = c(0xf08a5d), accentText = c(0xf5ad8b), onAccent = c(0x2a0f04), event = c(0xf08a5d),
        available = c(0xe06a3c), availableEdge = c(0xf5ad8b), track = c(0x432c1e),
    ) else copy(
        bg = c(0xfaf3ea), panel = c(0xfffdf9), panelRaised = c(0xf5e9d9), line = c(0xe6d3bb),
        ocean = c(0xecdcc2), land = c(0xfffaf2), mapBorder = c(0xd9c3a3),
        accent = c(0xb4442a), accentText = c(0x94361f), onAccent = c(0xffffff), event = c(0xb4442a),
        available = c(0xc4512f), availableEdge = c(0x8e3820), track = c(0xecdcc8),
    )
    "atlas" -> if (dark) copy(
        bg = c(0x17150f), panel = c(0x211e16), panelRaised = c(0x2b271d), line = c(0x433c2c),
        text = c(0xefe6d2), muted = c(0xb3a688),
        ocean = c(0x10130f), land = c(0x36311f), mapBorder = c(0x10130f),
        accent = c(0x6fbfa9), accentText = c(0x9ad6c4), onAccent = c(0x0b211b), event = c(0x6fbfa9),
        available = c(0x4fa38d), availableEdge = c(0x9ad6c4), track = c(0x3a3427),
    ) else copy(
        bg = c(0xf1e8d6), panel = c(0xfbf6ea), panelRaised = c(0xefe4cd), line = c(0xd8c8a6),
        text = c(0x2f2618), muted = c(0x6e5f45),
        ocean = c(0xcddbd2), land = c(0xf8f0dc), mapBorder = c(0xb9a682),
        accent = c(0x2f6f62), accentText = c(0x24584d), onAccent = c(0xffffff), event = c(0x2f6f62),
        available = c(0x3a7d6e), availableEdge = c(0x24584d), track = c(0xe2d5b8),
    )
    "aurora" -> if (dark) copy(
        bg = c(0x07121c), panel = c(0x0d1b29), panelRaised = c(0x142638), line = c(0x233d55),
        ocean = c(0x050c16), land = c(0x1b2d40), mapBorder = c(0x050c16),
        accent = c(0x9d86ff), accentText = c(0xc0b2ff), onAccent = c(0x150a3a), event = c(0x9d86ff),
        available = c(0x7c5cff), availableEdge = c(0xb9a8ff), track = c(0x1e3448),
    ) else copy(
        bg = c(0xeef1f8), panel = c(0xffffff), panelRaised = c(0xe9edf8), line = c(0xd3dcec),
        ocean = c(0xdfe3f7), land = c(0xfbfcff), mapBorder = c(0xcfd5ea),
        accent = c(0x5b3fd9), accentText = c(0x4a30b8), onAccent = c(0xffffff), event = c(0x5b3fd9),
        available = c(0x6a4ee8), availableEdge = c(0x4a30b8), track = c(0xdde2f2),
    )
    else -> this
}

/** Three colours to preview a map theme or card style by: sea, land, and a lit country. */
val SWATCHES: Map<String, Map<String, List<Color>>> = mapOf(
    "theme" to mapOf(
        "classic" to listOf(c(0xdbe5ef), c(0xfbfaf7), c(0x2873c2)),
        "night-market" to listOf(c(0x1a0f2e), c(0x2e2148), c(0xe0409a)),
        "spice-route" to listOf(c(0xecdcc2), c(0xfffaf2), c(0xc4512f)),
        "atlas" to listOf(c(0xcddbd2), c(0xf8f0dc), c(0x3a7d6e)),
        "aurora" to listOf(c(0x0d1b29), c(0x1b2d40), c(0x7c5cff)),
    ),
    "card" to mapOf(
        "classic" to listOf(c(0xdbe5ef), c(0xffffff), c(0x2873c2)),
        "postcard" to listOf(c(0xd6e4de), c(0xfbf4e4), c(0xb5462f)),
        "night-market" to listOf(c(0x1a0f2e), c(0x140a24), c(0xe0409a)),
        "gilded" to listOf(c(0x1f2a38), c(0x16202c), c(0xe0a100)),
        "aurora" to listOf(c(0x1d0f3a), c(0x2ee6a8), c(0x7c5cff)),
    ),
)

/** Follows the system light/dark setting, in the map theme [palette] (an unlocked theme's id). */
@Composable
fun MangiamundoTheme(palette: String = "classic", content: @Composable () -> Unit) {
    val dark = isSystemInDarkTheme()
    val colors = (if (dark) DarkColors else LightColors).withPalette(palette, dark)
    val scheme = (if (dark) darkColorScheme() else lightColorScheme()).copy(
        primary = colors.accent,
        onPrimary = colors.onAccent,
        secondaryContainer = colors.accent,
        onSecondaryContainer = colors.onAccent,
        background = colors.bg,
        onBackground = colors.text,
        surface = colors.panel,
        onSurface = colors.text,
        surfaceVariant = colors.panelRaised,
        onSurfaceVariant = colors.muted,
        surfaceContainerLow = colors.panel,
        surfaceContainer = colors.panelRaised,
        surfaceContainerHigh = colors.panelRaised,
        outline = colors.line,
        outlineVariant = colors.line,
        error = colors.danger,
    )
    CompositionLocalProvider(LocalAppColors provides colors) {
        MaterialTheme(colorScheme = scheme, typography = AppTypography, content = content)
    }
}
