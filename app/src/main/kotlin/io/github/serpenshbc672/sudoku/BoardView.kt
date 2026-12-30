package io.github.serpenshbc672.sudoku

import android.graphics.Paint
import android.graphics.Typeface
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.ClipOp
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.*
import androidx.compose.ui.unit.dp
import io.github.serpenshbc672.engine.Board
import io.github.serpenshbc672.engine.Finding

internal const val CELL_TINT = .16f
internal const val HOUSE_TINT = .09f
internal const val SOURCE_TINT = .12f
internal const val BRANCH_TINT = .10f

// Keep the inner edge of cell cues outside the protected candidate text,
// including when the board is too narrow for fixed-dp outlines.
private const val FRAME_INSET = .041f
private const val FRAME_STROKE = .028f
private const val MARK_RADIUS = .142f

// Inset the contour from the grid. A house has one continuous perimeter, even
// where another house or a higher priority cell takes over the background.
private fun DrawScope.houseOutline(house: Int, w: Float, ink: Color, dashed: Boolean) {
    val box = house >= 18
    val column = house in 9..17
    val x = if (box) house % 3 * 3 else if (column) house - 9 else 0
    val y = if (box) (house - 18) / 3 * 3 else if (column) 0 else house
    val columns = if (box) 3 else if (column) 1 else 9
    val rows = if (box) 3 else if (column) 9 else 1
    val inset = if (box) w * .051f else w * .035f
    val dash = if (dashed) PathEffect.dashPathEffect(floatArrayOf(w * .19f, w * .09f)) else null
    drawRoundRect(
        ink,
        Offset(x * w + inset, y * w + inset),
        Size(columns * w - 2 * inset, rows * w - 2 * inset),
        CornerRadius(w * .065f),
        style = Stroke(w * .024f, pathEffect = dash),
    )
}

private fun DrawScope.cellCorners(x: Float, y: Float, w: Float, color: Color) {
    val radius = w * (.5f - FRAME_INSET)
    for (dx in -1..1 step 2) for (dy in -1..1 step 2) {
        val corner = Offset(x + w / 2 + dx * radius, y + w / 2 + dy * radius)
        drawLine(color, corner, corner - Offset(dx * w * .14f, 0f), w * FRAME_STROKE)
        drawLine(color, corner, corner - Offset(0f, dy * w * .14f), w * FRAME_STROKE)
    }
}

@Composable
fun BoardView(
    board: Board,
    selectedCell: Int?,
    hint: Finding?,
    solution: String?,
    showCandidates: Boolean,
    enabled: Boolean,
    proofLayer: Int? = null,
    onSelect: (Int) -> Unit,
) {
    val conflictLabel = stringResource(R.string.cell_conflict)
    val palette = MaterialTheme.colorScheme
    val grid = solution ?: board.grid
    val selected = selectedCell?.takeIf { solution == null }
    val showMasks = solution == null && (showCandidates || hint?.eliminations?.isNotEmpty() == true)
    val marks =
        remember(hint, board, solution, proofLayer) {
            Highlights(hint?.takeIf { solution == null }, board, proofLayer)
        }
    val accents = remember(palette) { ProofTone.entries.map(palette::proofAccent) }
    val peerBackground = palette.boardPeer
    val proofInk = palette.proofText
    val activeDigit = selected?.let { grid[it].digitToInt() }
    val visibleMasks =
        remember(board, showMasks, marks) {
            IntArray(81) {
                board.visibleMask(it, showMasks) or
                    (board.masks[it] and (marks.keep[it] or marks.remove[it]))
            }
        }
    val coordinatePattern = stringResource(R.string.cell_coordinates)
    val coordinates =
        remember(coordinatePattern) {
            Array(81) { coordinatePattern.format(it / 9 + 1, it % 9 + 1) }
        }
    val digits = remember { Array(10) { it.toString() } }
    val focusMask = activeDigit?.takeIf { it != 0 }?.let { 1 shl (it - 1) } ?: 0
    val paint = remember { Paint(Paint.ANTI_ALIAS_FLAG).apply { textAlign = Paint.Align.CENTER } }
    val type = remember { Typeface.create(Typeface.MONOSPACE, Typeface.BOLD) }
    Box(Modifier.fillMaxWidth().aspectRatio(1f).background(palette.surfaceContainerLowest)) {
        Canvas(Modifier.fillMaxSize()) {
            val w = size.width / 9
            fun accent(mask: Int) = proofTone(mask)?.let { accents[it.ordinal] }
            fun label(digit: Char, color: Color, x: Float, y: Float, small: Boolean) {
                paint.typeface = if (small) Typeface.MONOSPACE else type
                paint.textSize = w * if (small) 0.29f else 0.70f
                paint.color = color.toArgb()
                val baseline = y - (paint.ascent() + paint.descent()) / 2
                drawContext.canvas.nativeCanvas.drawText(
                    digits[digit.digitToInt()],
                    x,
                    baseline,
                    paint,
                )
            }
            for (i in grid.indices) {
                val x = i % 9 * w
                val y = i / 9 * w
                val d = grid[i]
                val same = selected != null && d != '0' && d == grid[selected]
                val peer =
                    selected != null &&
                        (i / 9 == selected / 9 ||
                            i % 9 == selected % 9 ||
                            (i / 27 == selected / 27 && i % 9 / 3 == selected % 9 / 3))
                val invalid = solution == null && i in board.conflicts
                val hintCell = marks.pattern[i]
                val roleColor = accent(marks.cellColors[i])
                val houseColor =
                    accent(
                        marks.houseColors[i / 9] or
                            marks.houseColors[9 + i % 9] or
                            marks.houseColors[18 + i / 27 * 3 + i % 9 / 3]
                    )
                val bg =
                    when {
                        invalid -> palette.errorContainer
                        hintCell -> palette.secondaryContainer
                        roleColor != null -> roleColor.copy(alpha = CELL_TINT)
                        marks.source[i] -> palette.secondary.copy(alpha = SOURCE_TINT)
                        houseColor != null -> houseColor.copy(alpha = HOUSE_TINT)
                        marks.branchTouch[i] -> accents[ProofTone.Violet.ordinal].copy(alpha = BRANCH_TINT)
                        selected == i -> palette.primaryContainer
                        same -> palette.primary.copy(alpha = 0.15f)
                        peer -> peerBackground
                        else -> Color.Transparent
                    }
                drawRect(bg, Offset(x, y), Size(w, w))
                if (roleColor != null) {
                    val inset = w * FRAME_INSET
                    drawRoundRect(
                        roleColor,
                        Offset(x + inset, y + inset),
                        Size(w - 2 * inset, w - 2 * inset),
                        CornerRadius(w * .09f),
                        style = Stroke(w * FRAME_STROKE),
                    )
                }
                if (marks.branchTouch[i]) {
                    cellCorners(x, y, w, accents[ProofTone.Violet.ordinal])
                }
                if (same && selected != i && hint == null) cellCorners(x, y, w, palette.primary)
                if (peer && !same && selected != i && hint == null) {
                    // Keep the ordinary peer cue small and clear of candidate labels.
                    drawLine(
                        palette.outline,
                        Offset(x + FRAME_INSET * w, y + .41f * w),
                        Offset(x + FRAME_INSET * w, y + .59f * w),
                        w * FRAME_STROKE,
                    )
                }
                if (hintCell) {
                    val inset = w * FRAME_INSET
                    drawRect(
                        palette.secondary,
                        Offset(x + inset, y + inset),
                        Size(w - inset * 2, w - inset * 2),
                        style = Stroke(w * FRAME_STROKE),
                    )
                }
                if (invalid) {
                    drawLine(
                        palette.error,
                        Offset(x + .24f * w, y + .87f * w),
                        Offset(x + .76f * w, y + .87f * w),
                        2.dp.toPx(),
                    )
                }
                if (d != '0') {
                    val ink =
                        when {
                            invalid -> palette.error
                            board.givens[i] != '0' -> palette.onSurface
                            solution != null -> palette.secondary
                            else -> palette.primary
                        }
                    label(d, ink, x + w / 2, y + w / 2, false)
                } else if (visibleMasks[i] != 0) {
                    val manual = board.manual.getOrElse(i) { 0 }
                    val visible = visibleMasks[i]
                    for (k in 0..8) {
                        if (visible and (1 shl k) == 0) continue
                        val center = candidateCenter(i, k + 1, w)
                        val cx = center.x
                        val cy = center.y
                        val radius = w * MARK_RADIUS
                        val flag = 1 shl k
                        val conflict = board.masks[i] and flag == 0
                        val removed = marks.remove[i] and flag != 0
                        val proof = marks.keep[i] and flag != 0
                        val tones = marks.candidateColors[i * 9 + k]
                        val proofTone = proofTone(tones)
                        val proofColor = proofTone?.let { accents[it.ordinal] }
                        val accentStripe =
                            if (removed) proofColor else accent(tones and (tones - 1))
                        val sameCandidate = focusMask and flag != 0
                        val ink =
                            when {
                                conflict -> palette.error
                                removed -> palette.onError
                                proofColor != null -> proofInk
                                proof -> palette.onSecondary
                                sameCandidate -> palette.onPrimary
                                manual and flag != 0 -> palette.primary
                                else -> palette.onSurfaceVariant
                            }
                        when {
                            conflict ->
                                drawLine(
                                    ink,
                                    Offset(cx - w * .1f, cy + w * .13f),
                                    Offset(cx + w * .1f, cy + w * .13f),
                                    1.dp.toPx(),
                                )
                            removed ->
                                drawRect(
                                    palette.error,
                                    Offset(cx - radius, cy - radius),
                                    Size(radius * 2, radius * 2),
                                )
                            proofTone != null ->
                                drawRoundRect(
                                    accents[proofTone.ordinal],
                                    Offset(cx - radius, cy - radius),
                                    Size(radius * 2, radius * 2),
                                    cornerRadius = CornerRadius(w * .07f),
                                )
                            proof -> drawCircle(palette.secondary, radius, center)
                            sameCandidate -> drawCircle(palette.primary, radius, center)
                        }
                        label('1' + k, ink, cx, cy, true)
                        if (accentStripe != null && !conflict) {
                            val start = Offset(cx - w * .115f, cy + w * .12f)
                            val end = Offset(cx + w * .115f, cy + w * .12f)
                            drawLine(ink, start, end, 2.dp.toPx())
                            drawLine(
                                accentStripe,
                                start,
                                end,
                                1.dp.toPx(),
                            )
                        }
                        if (removed)
                            drawLine(
                                ink,
                                Offset(cx - w * .13f, cy + w * .1f),
                                Offset(cx + w * .13f, cy - w * .1f),
                                1.2.dp.toPx(),
                            )
                    }
                }
            }
            for (i in 0..9) {
                val major = i % 3 == 0
                val stroke = if (major) 1.8.dp.toPx() else 0.7.dp.toPx()
                val ink = if (major) palette.onSurface else palette.outline
                drawLine(ink, Offset(i * w, 0f), Offset(i * w, size.height), stroke)
                drawLine(ink, Offset(0f, i * w), Offset(size.width, i * w), stroke)
            }
            if (marks.sourceHouse != null || marks.houseColors.any { it != 0 }) {
                clipPath(glyphs(grid, visibleMasks, w), ClipOp.Difference) {
                    for (house in marks.houseColors.indices) {
                        val color = accent(marks.houseColors[house])
                        if (color != null) houseOutline(house, w, color, marks.covers[house])
                        else if (house == marks.sourceHouse) houseOutline(house, w, palette.secondary, false)
                    }
                }
            }
            if (selected != null) {
                val inset = w * FRAME_INSET
                drawRect(
                    palette.primary,
                    Offset(selected % 9 * w + inset, selected / 9 * w + inset),
                    Size(w - inset * 2, w - inset * 2),
                    style = Stroke(w * .034f),
                )
            }
        }
        if (solution == null)
            ProofOverlay(
                hint?.proof?.paths.orEmpty().focusing(proofLayer),
                grid,
                visibleMasks,
                board.masks,
                palette,
            )
        // Each cell is independently focusable by keyboard and TalkBack.
        Column(Modifier.fillMaxSize().semantics { collectionInfo = CollectionInfo(9, 9) }) {
            repeat(9) { row ->
                Row(Modifier.weight(1f)) {
                    repeat(9) { col ->
                        val i = 9 * row + col
                        val value =
                            when {
                                grid[i] == '0' -> stringResource(R.string.cell_empty)
                                board.givens[i] != '0' ->
                                    stringResource(R.string.cell_given, grid[i])
                                else -> stringResource(R.string.cell_digit, grid[i])
                            }
                        val description = stringResource(R.string.cell_description, coordinates[i], value)
                        val visible = visibleMasks[i]
                        val cue =
                            if (grid[i] != '0' || solution != null) null
                            else
                                candidateCue(
                                    visible,
                                    board.masks[i],
                                    marks.keep[i],
                                    marks.remove[i],
                                    focusMask,
                                    activeDigit,
                                )
                        Box(
                            Modifier.weight(1f)
                                .fillMaxHeight()
                                .semantics {
                                    contentDescription = description
                                    if (solution == null && i in board.conflicts)
                                        error(conflictLabel)
                                    if (cue != null) stateDescription = cue
                                    this.selected = i == selected
                                    collectionItemInfo = CollectionItemInfo(row, 1, col, 1)
                                }
                                .onFocusChanged { if (it.isFocused) onSelect(i) }
                                .clickable(enabled = enabled && solution == null) { onSelect(i) }
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun candidateCue(
    visible: Int,
    legal: Int,
    keep: Int,
    remove: Int,
    focusMask: Int,
    digit: Int?,
): String? {
    val conflict = visible and legal.inv()
    val proof = visible and keep
    val parts =
        listOfNotNull(
            if (conflict != 0) stringResource(R.string.manual_conflict, maskDigits(conflict))
            else null,
            if (remove != 0) stringResource(R.string.to_delete, maskDigits(remove)) else null,
            if (proof != 0) stringResource(R.string.to_keep, maskDigits(proof)) else null,
        )
    return when {
        parts.isNotEmpty() -> parts.joinToString(stringResource(R.string.item_separator))
        digit != null && visible and focusMask != 0 ->
            stringResource(R.string.same_candidate, digit)
        else -> null
    }
}

@Composable
private fun maskDigits(mask: Int) =
    (1..9)
        .filter { mask and (1 shl (it - 1)) != 0 }
        .joinToString(stringResource(R.string.separator))
