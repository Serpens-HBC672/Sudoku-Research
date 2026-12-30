package io.github.serpenshbc672.sudoku

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Path
import io.github.serpenshbc672.engine.ProofNode
import kotlin.math.atan2

internal const val GROUP_RADIUS = .18f

internal data class NodeOutline(
    val perimeter: Path,
    val connectors: Path?,
    val hull: List<Offset>,
    val segments: List<List<Offset>> = emptyList(),
) {
    fun obstructs(point: Offset, width: Float): Boolean {
        if (connectors == null) return nearHull(point, hull, width * (GROUP_RADIUS + .02f))
        return segments.any { edge ->
            nearHull(point, edge, width * .075f) ||
                edge.any { (it - point).getDistance() < width * (GROUP_RADIUS + .02f) }
        }
    }
}

private fun cross(a: Offset, b: Offset) = a.x * b.y - a.y * b.x

// Monotone chain. A collinear set reduces to its two extreme members.
private fun hull(points: List<Offset>): List<Offset> {
    val ordered = points.sortedWith(compareBy({ it.x }, { it.y }))
    fun half(points: List<Offset>): List<Offset> {
        val result = mutableListOf<Offset>()
        for (p in points) {
            while (result.size >= 2) {
                val last = result.last()
                val previous = result[result.lastIndex - 1]
                if (cross(last - previous, p - last) > 0f) break
                result.removeAt(result.lastIndex)
            }
            result.add(p)
        }
        return result.dropLast(1)
    }
    return half(ordered) + half(ordered.asReversed())
}

internal fun nearHull(point: Offset, hull: List<Offset>, radius: Float): Boolean {
    var inside = hull.size >= 3
    for (i in hull.indices) {
        val a = hull[i]
        val edge = hull[(i + 1) % hull.size] - a
        val v = point - a
        if (cross(edge, v) < 0f) inside = false
        val t = ((v.x * edge.x + v.y * edge.y) / edge.getDistanceSquared()).coerceIn(0f, 1f)
        if ((v - edge * t).getDistanceSquared() < radius * radius) return true
    }
    return inside
}

// Offset each hull edge outwards, joining the tangents by a circular arc.
private fun envelope(hull: List<Offset>, radius: Float) = Path().apply {
    val angles = hull.indices.map { i ->
        val edge = hull[(i + 1) % hull.size] - hull[i]
        Math.toDegrees(atan2(-edge.x, edge.y).toDouble()).toFloat()
    }
    for (i in hull.indices) {
        val start = angles[if (i == 0) angles.lastIndex else i - 1]
        val sweep = (angles[i] - start + 360f) % 360f
        arcTo(Rect(hull[i], radius), start, sweep, i == 0)
    }
    close()
}

internal fun groupOutline(
    node: ProofNode,
    width: Float,
    grid: String,
    visibleMasks: IntArray,
): NodeOutline {
    val points = node.cells.map { candidateCenter(it, node.digit, width) }
    val hull = hull(points)
    val radius = width * GROUP_RADIUS
    // A single hull must never imply that a bystander belongs to this group.
    val crowded = grid.indices.any { cell ->
        if (grid[cell] != '0') {
            nearHull(candidateCenter(cell, 5, width), hull, radius + .38f * width)
        } else {
            (1..9).any { digit ->
                visibleMasks[cell] and (1 shl (digit - 1)) != 0 &&
                    !(digit == node.digit && cell in node.cells) &&
                    nearHull(candidateCenter(cell, digit, width), hull, radius + .12f * width)
            }
        }
    }
    if (!crowded) return NodeOutline(envelope(hull, radius), null, hull)

    // Keep the individual rings connected by a short tree without arrowheads.
    val rings = Path().apply { points.forEach { addOval(Rect(it, radius)) } }
    val connectors = Path()
    val segments = mutableListOf<List<Offset>>()
    val remaining = points.toMutableList()
    val joined = mutableListOf(remaining.removeAt(0))
    while (remaining.isNotEmpty()) {
        val (from, to) = joined.flatMap { a -> remaining.map { b -> a to b } }
            .minBy { (a, b) -> (a - b).getDistanceSquared() }
        val shift = (to - from) * (radius / (to - from).getDistance())
        segments.add(listOf(from, to))
        connectors.moveTo(from.x + shift.x, from.y + shift.y)
        connectors.lineTo(to.x - shift.x, to.y - shift.y)
        joined.add(to)
        remaining.remove(to)
    }
    return NodeOutline(rings, connectors, hull, segments)
}
