package io.github.serpenshbc672.sudoku

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.luminance
import io.github.serpenshbc672.engine.TechniqueRating
import kotlin.test.*

class ContrastTest {
    private fun contrast(fg: Color, bg: Color, minimum: Double = 4.5) {
        val a = fg.luminance()
        val b = bg.luminance()
        val ratio = (maxOf(a, b) + 0.05) / (minOf(a, b) + 0.05)
        assertTrue(ratio >= minimum, "$fg on $bg only $ratio, need $minimum")
    }

    @Test
    fun bothThemesMeetTextAndGridThresholds() {
        for (theme in listOf(day, night)) with(theme) {
            contrast(onPrimary, primary)
            for (tone in Tone.entries) {
                val ink = noticeInk(tone)
                contrast(ink.foreground, ink.background)
            }
            for (active in listOf(false, true)) for (enabled in listOf(false, true)) {
                val ink = chipInk(active, enabled)
                for (bg in listOf(surface, background)) contrast(
                    ink.foreground,
                    ink.background.compositeOver(bg),
                )
            }
            contrast(primary, primaryContainer, 3.0)
            contrast(onSecondary, secondary)
            contrast(onError, error)
            for (tone in ProofTone.entries) contrast(proofText, proofAccent(tone))
            val ratings = listOf(100 to 4, 260 to 50, 360 to 80, 700 to 280, 1030 to 500)
            for ((se, base) in ratings) for (active in listOf(false, true)) {
                val ink = techniqueInk(TechniqueRating(se, base), active)
                contrast(ink.foreground, ink.background)
            }
            for (bg in listOf(background, surface, surfaceContainerLowest)) {
                for (ink in listOf(onSurface, onSurfaceVariant, primary, error)) contrast(ink, bg)
                contrast(outline, bg, 3.0)
            }
            val accents = ProofTone.entries.map(theme::proofAccent)
            val backgrounds =
                listOf(
                    surfaceContainerLowest,
                    primaryContainer,
                    secondaryContainer,
                    errorContainer,
                    primary.copy(alpha = .15f).compositeOver(surfaceContainerLowest),
                    boardPeer,
                    secondary.copy(alpha = SOURCE_TINT).compositeOver(surfaceContainerLowest),
                    proofAccent(ProofTone.Violet).copy(alpha = BRANCH_TINT)
                        .compositeOver(surfaceContainerLowest),
                ) + accents.flatMap { color ->
                    listOf(CELL_TINT, HOUSE_TINT).map { alpha ->
                        color.copy(alpha = alpha).compositeOver(surfaceContainerLowest)
                    }
                }
            for (bg in backgrounds) {
                for (ink in
                    listOf(onSurface, onSurfaceVariant, primary, secondary, error)) contrast(
                    ink,
                    bg,
                )
                contrast(outline, bg, 3.0)
                // The solid perimeter conveys the region even when the fill is subtle.
                for (accent in accents) contrast(accent, bg, 3.0)
                val group = proofAccent(ProofTone.Teal)
                contrast(group, group.copy(alpha = .05f).compositeOver(bg), 3.0)
            }
            for (underlay in backgrounds + accents) {
                val halo = surface.copy(alpha = .84f).compositeOver(underlay)
                contrast(proofAccent(ProofTone.Blue), halo, 3.0)
                contrast(proofAccent(ProofTone.Violet), halo, 3.0)
            }
        }
    }
}
