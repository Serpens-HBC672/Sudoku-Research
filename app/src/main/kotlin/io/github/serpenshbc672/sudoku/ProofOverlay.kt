package io.github.serpenshbc672.sudoku

import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.ColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.luminance
import io.github.serpenshbc672.engine.LinkKind
import io.github.serpenshbc672.engine.ProofGroup
import io.github.serpenshbc672.engine.ProofNode
import io.github.serpenshbc672.engine.ProofPath
import io.github.serpenshbc672.engine.ProofRole
import kotlin.math.abs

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

private data class Link(val from: ProofNode, val to: ProofNode, val kind: LinkKind)

private data class Arrow(
    val start: Offset,
    val controlA: Offset,
    val controlB: Offset,
    val shaftEnd: Offset,
    val tip: Offset,
    val leftWing: Offset,
    val rightWing: Offset,
) {
    fun fits(bounds: Rect): Boolean =
        listOf(start, controlA, controlB, shaftEnd, tip, leftWing, rightWing).all { it in bounds }

    fun sample(t: Float): Offset {
        val u = 1f - t
        return start * (u * u * u) +
            controlA * (3f * u * u * t) +
            controlB * (3f * u * t * t) +
            shaftEnd * (t * t * t)
    }

    fun shaftPath() = Path().apply {
        moveTo(start.x, start.y)
        cubicTo(controlA.x, controlA.y, controlB.x, controlB.y, shaftEnd.x, shaftEnd.y)
    }

    fun headPath() = Path().apply {
        moveTo(tip.x, tip.y)
        lineTo(leftWing.x, leftWing.y)
        lineTo(rightWing.x, rightWing.y)
        close()
    }
}

private data class Route(val arrow: Arrow, val glyphCost: Float, val lanes: IntArray)

/** Insets follow the candidate-end tangents so the arrow stops before the glyph. */
private fun arrow(from: Offset, to: Offset, width: Float, bow: Float): Arrow {
    val delta = to - from
    val distance = delta.getDistance()
    val bend = Offset(-delta.y, delta.x) * (bow / distance)
    val departure = delta * .27f + bend
    val arrival = delta * .27f - bend
    val startDirection = departure / departure.getDistance()
    val endDirection = arrival / arrival.getDistance()
    val inset = minOf(width * .17f, distance * .32f)
    val start = from + startDirection * inset
    val tip = to - endDirection * inset
    val back = tip - endDirection * minOf(width * .16f, distance * .26f)
    val shaftEnd = back + (tip - back) * .30f
    val wing = Offset(-endDirection.y, endDirection.x) * (width * .073f)
    val handle = (shaftEnd - start).getDistance() * .33f
    val controlA = start + startDirection * handle
    val controlB = shaftEnd - endDirection * handle
    return Arrow(start, controlA, controlB, shaftEnd, tip, back + wing, back - wing)
}

private const val lanesPerCell = 6
private const val lanesPerSide = 9 * lanesPerCell

private fun routes(
    link: Link,
    width: Float,
    bounds: Rect,
    grid: String,
    visibleMasks: IntArray,
): List<Route> {
    val from = anchor(link.from, width)
    val to = anchor(link.to, width)
    val distance = (to - from).getDistance()
    if (distance < width * .22f) return emptyList()
    val maxBow = minOf(width * .70f, distance * .95f)
    val samples = maxOf(8, (distance / width * 12).toInt())
    return listOf(0f, .35f, -.35f, .65f, -.65f, 1f, -1f).mapNotNull { factor ->
        val curve = arrow(from, to, width, maxBow * factor)
        // The hull of a cubic Bézier is within its control points. The
        // inset bounds also reserve space for the outline and arrowhead.
        if (!curve.fits(bounds)) return@mapNotNull null
        var glyphCost = 0f
        val lanes = IntArray(samples) { i ->
            val point = curve.sample((i + .5f) / samples) / width
            val col = point.x.toInt()
            val row = point.y.toInt()
            val cell = row * 9 + col
            val x = point.x - col
            val y = point.y - row
            if (grid[cell] != '0') {
                if (abs(x - .5f) < .25f && abs(y - .5f) < .38f) glyphCost += 3f
            } else {
                val slotX = (x * 3).toInt()
                val slotY = (y * 3).toInt()
                if (
                    visibleMasks[cell] and (1 shl (slotY * 3 + slotX)) != 0 &&
                        abs(x * 3 - slotX - .5f) < .35f &&
                        abs(y * 3 - slotY - .5f) < .46f
                ) glyphCost += 1f
            }
            (point.y * lanesPerCell).toInt() * lanesPerSide + (point.x * lanesPerCell).toInt()
        }
        Route(curve, glyphCost / samples + abs(factor) * .10f, lanes)
    }
}

internal data class RenderedArrow(val shaft: Path, val head: Path, val strong: Boolean)

internal fun layoutArrows(
    paths: List<ProofPath>,
    width: Float,
    bounds: Rect,
    grid: String,
    visibleMasks: IntArray,
): List<RenderedArrow> {
    val choices =
        paths.flatMap { path ->
            path.nodes.zipWithNext().zip(path.links).map { (ends, kind) ->
                Link(ends.first, ends.second, kind)
            }
        }.distinct().mapNotNull { link ->
            if (link.from.cells.isEmpty() || link.to.cells.isEmpty()) return@mapNotNull null
            val options = routes(link, width, bounds, grid, visibleMasks)
            if (options.isEmpty()) null else link.kind to options
        }

    // Seed every visible link before refining routes so the early links can
    // also avoid later ones. Focusing a path rebuilds occupancy from that path.
    val occupancy = IntArray(lanesPerSide * lanesPerSide)
    val initial = choices.map { (_, options) ->
        options.minBy { it.glyphCost }.also { route ->
            route.lanes.forEach { occupancy[it]++ }
        }
    }
    return choices.mapIndexed { index, (kind, options) ->
        initial[index].lanes.forEach { occupancy[it]-- }
        val route = options.minBy { option ->
            option.glyphCost + .30f * option.lanes.sumOf { occupancy[it] } / option.lanes.size
        }
        route.lanes.forEach { occupancy[it]++ }
        RenderedArrow(route.arrow.shaftPath(), route.arrow.headPath(), kind == LinkKind.Strong)
    }
}

@Composable
internal fun ProofOverlay(
    paths: List<ProofPath>,
    grid: String,
    visibleMasks: IntArray,
    palette: ColorScheme,
) {
    if (paths.isEmpty()) return
    val strong = palette.proofAccent(ProofTone.Blue)
    val weak = palette.proofAccent(ProofTone.Violet)
    Spacer(
        Modifier.fillMaxSize().clipToBounds().drawWithCache {
            val width = size.width / 9
            if (width <= 0f) return@drawWithCache onDrawBehind {}
            val inset = width * .06f
            val bounds = Rect(inset, inset, size.width - inset, size.height - inset)
            val arrows = layoutArrows(paths, width, bounds, grid, visibleMasks)
            val outline = Stroke(width = width * .094f)
            val solid = Stroke(width = width * .048f)
            val dashed =
                Stroke(
                    width = width * .048f,
                    pathEffect = PathEffect.dashPathEffect(floatArrayOf(width * .14f, width * .09f)),
                )
            onDrawBehind {
                for ((shaft, tip, isStrong) in arrows) {
                    val color = if (isStrong) strong else weak
                    drawPath(shaft, palette.surface.copy(alpha = .84f), style = outline)
                    drawPath(shaft, color, style = if (isStrong) solid else dashed)
                    drawPath(tip, color)
                }
            }
        }
    )
}
