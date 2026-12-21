package io.github.serpenshbc672.sudoku

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import io.github.serpenshbc672.engine.TechniqueRating

internal data class Ink(val foreground: Color, val background: Color)

// Keep the selected difficulty and automatic candidates legible even while locked.
internal fun ColorScheme.chipInk(selected: Boolean, enabled: Boolean): Ink =
    when {
        selected && !enabled -> Ink(onPrimaryContainer, primaryContainer)
        selected -> Ink(onPrimary, primary)
        else -> Ink(onSurfaceVariant, Color.Transparent)
    }

internal fun ColorScheme.noticeInk(tone: Tone): Ink =
    when (tone) {
        Tone.Info -> Ink(onSurfaceVariant, surface)
        Tone.Hint -> Ink(secondary, secondaryContainer)
        Tone.Error -> Ink(error, errorContainer)
        Tone.Success -> Ink(tertiary, tertiaryContainer)
    }

internal val ColorScheme.boardPeer: Color
    get() = Color(if (surface.luminance() > .5f) 0xFFFFF1CD else 0xFF3C3220)

internal val ColorScheme.proofText: Color
    get() = if (surface.luminance() > .5f) Color.White else Color(0xFF19151C)

internal fun ColorScheme.techniqueInk(
    rating: TechniqueRating?,
    active: Boolean = false,
    fallback: Boolean = false,
): Ink {
    val light = surface.luminance() > .5f
    val se = rating?.seWeight ?: 0
    val base = rating?.yzfBase ?: 0
    val (day, night) =
        when {
            fallback || se >= 900 || base >= 400 -> 0xFFFFD8D5 to 0xFF572627
            se >= 550 || base >= 250 -> 0xFFFFDEBC to 0xFF502E16
            se >= 350 || base >= 120 -> 0xFFFFEDAA to 0xFF40350F
            se >= 250 || base >= 50 -> 0xFFD7EECF to 0xFF233D22
            else -> 0xFFF0F1F4 to 0xFF303237
        }
    val background = Color(if (light) day else night)
    val foreground = if (light) Color(0xFF202124) else Color(0xFFF8F2EB)
    return Ink(foreground, if (active) lerp(background, foreground, .13f) else background)
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun TechniqueRowLabel(
    key: String,
    rating: TechniqueRating?,
    ink: Color,
    modifier: Modifier = Modifier,
    fallbackEnabled: Boolean = true,
) {
    FlowRow(modifier, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(techniqueName(key), color = ink, style = MaterialTheme.typography.bodyMedium)
        if (rating != null) {
            Text(
                stringResource(
                    R.string.rating_step_weights,
                    rating.seWeight / 100.0,
                    rating.yzfBase,
                ),
                color = ink,
                style = MaterialTheme.typography.bodySmall,
            )
            rating.hodokuBase?.let {
                Text(
                    stringResource(R.string.rating_hodoku_step, it),
                    color = ink,
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        } else if (key == "bruteForce") {
            Text(
                stringResource(
                    if (fallbackEnabled) R.string.brute_force_fallback else R.string.brute_force_off
                ),
                color = ink,
                style = MaterialTheme.typography.bodySmall,
            )
        }
    }
}

@Composable
internal fun textActionColors() =
    ButtonDefaults.textButtonColors(disabledContentColor = colors.onSurfaceVariant)
