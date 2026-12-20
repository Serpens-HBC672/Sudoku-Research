package io.github.serpenshbc672.sudoku

import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.ColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.luminance
import io.github.serpenshbc672.engine.LinkKind
import io.github.serpenshbc672.engine.ProofGroup
import io.github.serpenshbc672.engine.ProofNode
import io.github.serpenshbc672.engine.ProofPath
import io.github.serpenshbc672.engine.ProofRole

internal enum class ProofTone(val light: Long, val dark: Long) {
    Blue(0xFF154B83, 0xFFA6CCFF),
    Teal(0xFF006358, 0xFF8CDED0),
    Violet(0xFF632792, 0xFFDAB8FF),
    Amber(0xFF854500, 0xFFFFC589),
    Olive(0xFF49620B, 0xFFC6DD8C),
    Rose(0xFF922757, 0xFFFFABD0),
    Indigo(0xFF454694, 0xFFC3C2FF),
    Brown(0xFF744327, 0xFFF6BE9D);

    val flag: Int
        get() = 1 shl ordinal
}

private val setTones =
    listOf(
        ProofTone.Blue,
        ProofTone.Teal,
        ProofTone.Violet,
        ProofTone.Olive,
        ProofTone.Rose,
        ProofTone.Amber,
        ProofTone.Indigo,
        ProofTone.Brown,
    )

internal fun proofTone(groups: List<ProofGroup>, index: Int): ProofTone {
    val role = groups[index].role
    val position = (0 until index).count { groups[it].role == role }
    return when (role) {
        ProofRole.Base -> setTones[position % setTones.size]
        ProofRole.Cover -> setTones[(position + 6) % setTones.size]
        ProofRole.Bridge -> ProofTone.Amber
        ProofRole.Endpoint -> ProofTone.Teal
        ProofRole.Pivot -> ProofTone.Violet
        ProofRole.Fin -> ProofTone.Rose
        ProofRole.Guardian -> ProofTone.Amber
        ProofRole.Target -> setTones[(position + 3) % setTones.size]
        ProofRole.Wing,
        ProofRole.Set,
        ProofRole.Assumption -> setTones[position % setTones.size]
    }
}

internal fun ColorScheme.proofAccent(tone: ProofTone): Color =
    Color(if (surface.luminance() > .5f) tone.light else tone.dark)

internal fun ColorScheme.proofChip(tone: ProofTone): Color =
    proofAccent(tone).copy(alpha = .19f).compositeOver(surfaceContainerLowest)

internal fun proofTone(mask: Int): ProofTone? =
    if (mask == 0) null else ProofTone.entries[mask.countTrailingZeroBits()]

internal fun candidateCenter(cell: Int, digit: Int, width: Float): Offset {
    val slot = digit - 1
    return Offset(
        (cell % 9 + (slot % 3 + .5f) / 3f) * width,
        (cell / 9 + (slot / 3 + .5f) / 3f) * width,
    )
}

private fun anchor(node: ProofNode, width: Float): Offset =
    node.cells.fold(Offset.Zero) { sum, cell -> sum + candidateCenter(cell, node.digit, width) } /
        node.cells.size.toFloat()

private data class Arrow(val path: Path, val tip: Path, val strong: Boolean)

/** Fit the path to the current grid and end the arrow before the candidate glyph. */
private fun arrow(from: Offset, to: Offset, width: Float, index: Int, strong: Boolean): Arrow? {
    val delta = to - from
    val distance = delta.getDistance()
    if (distance < width * .22f) return null
    val direction = delta / distance
    val sameCell =
        (from.x / width).toInt() == (to.x / width).toInt() &&
            (from.y / width).toInt() == (to.y / width).toInt()
    val collinear =
        (from.x / width).toInt() == (to.x / width).toInt() ||
            (from.y / width).toInt() == (to.y / width).toInt()
    val normal = Offset(-direction.y, direction.x)
    val middle = (from + to) / 2f
    val cellCenter =
        Offset(((from.x / width).toInt() + .5f) * width, ((from.y / width).toInt() + .5f) * width)
    val away = (middle.x - cellCenter.x) * normal.x + (middle.y - cellCenter.y) * normal.y
    val sign =
        if (sameCell && kotlin.math.abs(away) > width * .01f) {
            if (away >= 0f) 1f else -1f
        } else if (index % 2 == 0) 1f else -1f
    val bow =
        when {
            sameCell -> width * .33f
            collinear -> minOf(distance * .22f, width * .40f)
            else -> 0f
        }
    // Tangents at both candidate ends determine the trimming and the arrowhead.
    val bend = normal * (bow * sign)
    val controlA = from + delta * .27f + bend
    val controlB = from + delta * .73f + bend
    val departure = controlA - from
    val arrival = to - controlB
    val startDirection = departure / departure.getDistance()
    val endDirection = arrival / arrival.getDistance()
    val inset = minOf(width * .17f, distance * .32f)
    val start = from + startDirection * inset
    val end = to - endDirection * inset
    val back = end - endDirection * minOf(width * .16f, distance * .26f)
    val wing = Offset(-endDirection.y, endDirection.x) * (width * .073f)
    val path =
        Path().apply {
            moveTo(start.x, start.y)
            if (bow == 0f) lineTo(end.x, end.y)
            else cubicTo(controlA.x, controlA.y, controlB.x, controlB.y, end.x, end.y)
        }
    val tip =
        Path().apply {
            moveTo(end.x, end.y)
            lineTo(back.x + wing.x, back.y + wing.y)
            lineTo(back.x - wing.x, back.y - wing.y)
            close()
        }
    return Arrow(path, tip, strong)
}

@Composable
internal fun ProofOverlay(paths: List<ProofPath>, palette: ColorScheme) {
    if (paths.isEmpty()) return
    val strong = palette.proofAccent(ProofTone.Blue)
    val weak = palette.proofAccent(ProofTone.Violet)
    Spacer(
        Modifier.fillMaxSize().clipToBounds().drawWithCache {
            val width = size.width / 9
            if (width <= 0f) return@drawWithCache onDrawBehind {}
            val rendered = HashSet<Triple<ProofNode, ProofNode, LinkKind>>()
            val arrows =
                paths.flatMap { path ->
                    path.nodes.zipWithNext().zip(path.links).mapIndexedNotNull { index, (pair, link)
                        ->
                        val (from, to) = pair
                        if (
                            from.cells.isEmpty() ||
                                to.cells.isEmpty() ||
                                !rendered.add(Triple(from, to, link))
                        )
                            null
                        else
                            arrow(
                                anchor(from, width),
                                anchor(to, width),
                                width,
                                index,
                                link == LinkKind.Strong,
                            )
                    }
                }
            val outline = Stroke(width = width * .094f)
            val solid = Stroke(width = width * .048f)
            val dashed =
                Stroke(
                    width = width * .048f,
                    pathEffect = PathEffect.dashPathEffect(floatArrayOf(width * .14f, width * .09f)),
                )
            onDrawBehind {
                for (result in arrows) {
                    val color = if (result.strong) strong else weak
                    drawPath(result.path, palette.surface.copy(alpha = .84f), style = outline)
                    drawPath(result.path, color, style = if (result.strong) solid else dashed)
                    drawPath(result.tip, color)
                }
            }
        }
    )
}
