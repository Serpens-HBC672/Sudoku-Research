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
import androidx.compose.ui.graphics.ClipOp
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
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

// Reserve the same outer gutter in every cell. Text, badges, proof links
// and obstruction checks must use the same three positions on each axis.
private const val SLOT_STEP = .304f
private const val GLYPH_HALF_HEIGHT = .132f

private fun slotCenter(slot: Int) = .5f + (slot - 1) * SLOT_STEP

private fun nearestSlot(position: Float) =
    ((position - .5f) / SLOT_STEP + 1.5f).toInt().coerceIn(0, 2)

internal fun candidateCenter(cell: Int, digit: Int, width: Float): Offset {
    val slot = digit - 1
    return Offset(
        (cell % 9 + slotCenter(slot % 3)) * width,
        (cell / 9 + slotCenter(slot / 3)) * width,
    )
}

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
private fun arrow(
    from: Offset,
    to: Offset,
    width: Float,
    bow: Float,
    startRadius: Float,
    endRadius: Float,
): Arrow {
    val delta = to - from
    val distance = delta.getDistance()
    val bend = Offset(-delta.y, delta.x) * (bow / distance)
    val departure = delta * .27f + bend
    val arrival = delta * .27f - bend
    val startDirection = departure / departure.getDistance()
    val endDirection = arrival / arrival.getDistance()
    // Adjacent slots have almost no space between marks. A bent approach
    // can use the entire radius without covering the digit.
    val available = if (abs(bow) > distance * .25f) distance else distance * .32f
    val start = from + startDirection * minOf(startRadius, available)
    val tip = to - endDirection * minOf(endRadius, available)
    val headLength = minOf(width * .16f, distance * .26f)
    val back = tip - endDirection * headLength
    val shaftEnd = back + (tip - back) * .30f
    val wing = Offset(-endDirection.y, endDirection.x) * (headLength * .46f)
    val handle = (shaftEnd - start).getDistance() * .33f
    val controlA = start + startDirection * handle
    val controlB = shaftEnd - endDirection * handle
    return Arrow(start, controlA, controlB, shaftEnd, tip, back + wing, back - wing)
}

private const val lanesPerCell = 6
private const val lanesPerSide = 9 * lanesPerCell

private fun routes(
    from: Offset,
    to: Offset,
    link: Link,
    groups: Map<ProofNode, NodeOutline>,
    width: Float,
    bounds: Rect,
    grid: String,
    visibleMasks: IntArray,
): List<Route> {
    val startGroup = groups[link.from]
    val endGroup = groups[link.to]
    val startRadius = width * if (startGroup == null) .158f else GROUP_RADIUS
    val endRadius = width * if (endGroup == null) .158f else GROUP_RADIUS
    val distance = (to - from).getDistance()
    if (distance < width * .22f) return emptyList()
    val maxBow = minOf(width * .70f, distance * .95f)
    val samples = maxOf(8, (distance / width * 12).toInt())
    return listOf(0f, .35f, -.35f, .65f, -.65f, 1f, -1f).mapNotNull { factor ->
        val curve = arrow(from, to, width, maxBow * factor, startRadius, endRadius)
        // Prefer ports that face out of their envelope. A collinear middle
        // member, for example, cannot send a line through the rest of its group.
        fun inward(group: NodeOutline?, point: Offset): Boolean =
            group != null && group.connectors == null &&
                nearHull(point, group.hull, width * (GROUP_RADIUS - .003f))
        if (distance > width * .6f &&
            (inward(startGroup, curve.start) || inward(endGroup, curve.tip))
        ) return@mapNotNull null
        // The hull of a cubic Bézier is within its control points. The
        // inset bounds also reserve space for the outline and arrowhead.
        if (!curve.fits(bounds)) return@mapNotNull null
        var glyphCost = 0f
        val lanes = IntArray(samples) { i ->
            val sample = curve.sample((i + .5f) / samples)
            for (group in groups.values) {
                if (group.obstructs(sample, width)) glyphCost += 2f
            }
            val point = sample / width
            val col = point.x.toInt()
            val row = point.y.toInt()
            val cell = row * 9 + col
            val x = point.x - col
            val y = point.y - row
            if (grid[cell] != '0') {
                if (abs(x - .5f) < .25f && abs(y - .5f) < .38f) glyphCost += 3f
            } else {
                val slotX = nearestSlot(x)
                val slotY = nearestSlot(y)
                if (
                    visibleMasks[cell] and (1 shl (slotY * 3 + slotX)) != 0 &&
                        abs(x - slotCenter(slotX)) < .117f &&
                        abs(y - slotCenter(slotY)) < .15f
                ) glyphCost += 1f
            }
            (point.y * lanesPerCell).toInt() * lanesPerSide + (point.x * lanesPerCell).toInt()
        }
        val shortStraight = distance < width * .5f && factor == 0f
        val cost = glyphCost / samples + abs(factor) * .10f + distance / width * .055f +
            if (shortStraight) .4f else 0f
        Route(curve, cost, lanes)
    }
}

internal data class RenderedArrow(
    val shaft: Path,
    val head: Path,
    val strong: Boolean,
    val start: Offset,
    val tip: Offset,
)

internal data class ProofLayout(
    val arrows: List<RenderedArrow>,
    val groups: Map<ProofNode, NodeOutline>,
)

internal fun layoutProof(
    paths: List<ProofPath>,
    width: Float,
    bounds: Rect,
    grid: String,
    visibleMasks: IntArray,
    legalMasks: List<Int>,
): ProofLayout {
    // Manual notes may be visible even when excluded. Only live candidates
    // can be endpoints, and a missing node must never splice two links.
    fun valid(node: ProofNode): ProofNode {
        if (node.digit !in 1..9) return node.copy(cells = emptyList())
        val bit = 1 shl (node.digit - 1)
        val cells = node.cells.filter {
            it in grid.indices && grid[it] == '0' && visibleMasks[it] and legalMasks[it] and bit != 0
        }
        return node.copy(cells = cells.distinct().sorted())
    }
    val links = paths.flatMap { path ->
        path.nodes.map(::valid).zipWithNext().zip(path.links).mapNotNull { (ends, kind) ->
            val (from, to) = ends
            if (from.cells.isEmpty() || to.cells.isEmpty() || from == to) null
            else Link(from, to, kind)
        }
    }.distinct()
    val groups = links.flatMap { listOf(it.from, it.to) }.distinct()
        .filter { it.cells.size > 1 }
        .associateWith { groupOutline(it, width, grid, visibleMasks) }
    val choices = links.mapNotNull { link ->
        val options = link.from.cells.flatMap { source ->
            val from = candidateCenter(source, link.from.digit, width)
            link.to.cells.flatMap { target ->
                val to = candidateCenter(target, link.to.digit, width)
                routes(from, to, link, groups, width, bounds, grid, visibleMasks)
            }
        }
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
    val arrows = choices.mapIndexed { index, (kind, options) ->
        initial[index].lanes.forEach { occupancy[it]-- }
        val route = options.minBy { option ->
            option.glyphCost + .30f * option.lanes.sumOf { occupancy[it] } / option.lanes.size
        }
        route.lanes.forEach { occupancy[it]++ }
        with(route.arrow) {
            RenderedArrow(shaftPath(), headPath(), kind == LinkKind.Strong, start, tip)
        }
    }
    return ProofLayout(arrows, groups)
}

// Reserve the ink of existing digits even if no unobstructed curve fits.
internal fun glyphs(grid: String, visibleMasks: IntArray, width: Float) = Path().apply {
    for (cell in grid.indices) {
        if (grid[cell] != '0') {
            val center = candidateCenter(cell, 5, width)
            val dx = width * .23f
            val dy = width * .36f
            addRect(Rect(center.x - dx, center.y - dy, center.x + dx, center.y + dy))
        } else {
            for (digit in 1..9) {
                if (visibleMasks[cell] and (1 shl (digit - 1)) != 0) {
                    val center = candidateCenter(cell, digit, width)
                    val dx = width * .098f
                    val dy = width * GLYPH_HALF_HEIGHT
                    addRect(Rect(center.x - dx, center.y - dy, center.x + dx, center.y + dy))
                }
            }
        }
    }
}

@Composable
internal fun ProofOverlay(
    paths: List<ProofPath>,
    grid: String,
    visibleMasks: IntArray,
    legalMasks: List<Int>,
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
            val (arrows, groups) = layoutProof(paths, width, bounds, grid, visibleMasks, legalMasks)
            val exclusions = glyphs(grid, visibleMasks, width)
            val groupInk = palette.proofAccent(ProofTone.Teal)
            val halo = Stroke(width * .05f)
            val ring = Stroke(width = width * .026f)
            val connector = Stroke(width = width * .025f)
            val outline = Stroke(width = width * .094f)
            val solid = Stroke(width = width * .048f)
            val dashed =
                Stroke(
                    width = width * .048f,
                    pathEffect = PathEffect.dashPathEffect(floatArrayOf(width * .14f, width * .09f)),
                )
            onDrawBehind {
                clipPath(exclusions, ClipOp.Difference) {
                    for (group in groups.values) {
                        group.connectors?.let {
                            drawPath(it, palette.surfaceContainerLowest, style = halo)
                            drawPath(it, groupInk, style = connector)
                        }
                        drawPath(group.perimeter, groupInk.copy(alpha = .05f))
                        drawPath(group.perimeter, palette.surfaceContainerLowest, style = halo)
                        drawPath(group.perimeter, groupInk, style = ring)
                    }
                    for ((shaft, tip, isStrong) in arrows) {
                        val color = if (isStrong) strong else weak
                        drawPath(shaft, palette.surface.copy(alpha = .84f), style = outline)
                        drawPath(shaft, color, style = if (isStrong) solid else dashed)
                        drawPath(tip, color)
                    }
                }
            }
        }
    )
}
