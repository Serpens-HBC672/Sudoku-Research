package io.github.serpenshbc672.sudoku

import io.github.serpenshbc672.engine.Board
import io.github.serpenshbc672.engine.Finding
import io.github.serpenshbc672.engine.ProofRole

/** Project the current proof once. A candidate can belong to two visible groups. */
internal class Highlights(finding: Finding?, board: Board, proofLayer: Int? = null) {
    val source = BooleanArray(81)
    val pattern = BooleanArray(81)
    val keep = IntArray(81)
    val remove = IntArray(81)
    val candidateColors = IntArray(81 * 9)
    val cellColors = IntArray(81)
    val houseColors = IntArray(27)
    val covers = BooleanArray(27)
    val sourceHouse = finding?.unit
    val branchTouch = BooleanArray(81)

    init {
        if (finding != null) {
            finding.unit?.let { unit ->
                for (cell in source.indices) source[cell] = inHouse(cell, unit)
            }
            finding.fill?.let { pattern[it.cell] = true }
            val proof = finding.proof
            if (proof == null) {
                val mask = finding.digits.fold(0) { acc, d -> acc or (1 shl (d - 1)) }
                for (cell in finding.pattern) {
                    pattern[cell] = true
                    if (finding.fill?.cell != cell) keep[cell] = board.masks[cell] and mask
                }
            } else {
                for ((index, group) in proof.groups.withIndex()) {
                    if (
                        group.role == ProofRole.Assumption &&
                            proofLayer != null &&
                            index != proofLayer
                    )
                        continue
                    val color = proofTone(proof.groups, index).flag
                    for (cell in group.cells) cellColors[cell] = cellColors[cell] or color
                    for (fact in group.candidates) mark(fact.cell, fact.digit, color)
                    // A dense MSLS cover is shown on its candidates; tint the
                    // entire house only for the much sparser region roles.
                    if (group.role != ProofRole.Cover || group.candidates.isEmpty()) {
                        for (house in group.houses) {
                            houseColors[house] = houseColors[house] or color
                            if (group.role == ProofRole.Cover) covers[house] = true
                        }
                    }
                }
                for (path in proof.paths.focusing(proofLayer)) {
                    for ((index, node) in path.nodes.withIndex()) {
                        val color =
                            when {
                                index == 0 || index == path.nodes.lastIndex -> ProofTone.Teal
                                index % 2 == 0 -> ProofTone.Blue
                                else -> ProofTone.Violet
                            }
                        for (cell in node.cells) {
                            if (
                                cell in 0..80 &&
                                    node.digit in 1..9 &&
                                    candidateColors[cell * 9 + node.digit - 1] == 0
                            ) {
                                mark(cell, node.digit, color.flag)
                            }
                        }
                    }
                }
                for (branch in proof.branches.focusing(proofLayer)) {
                    for (cell in branch.cells) branchTouch[cell] = true
                }
            }
            for (fact in finding.eliminations) {
                remove[fact.cell] = remove[fact.cell] or (1 shl (fact.digit - 1))
            }
        }
    }

    private fun mark(cell: Int, digit: Int, color: Int) {
        if (digit !in 1..9 || cell !in 0..80) return
        keep[cell] = keep[cell] or (1 shl (digit - 1))
        val index = cell * 9 + digit - 1
        candidateColors[index] = candidateColors[index] or color
    }

    private fun inHouse(cell: Int, house: Int) =
        when (house) {
            in 0..8 -> cell / 9 == house
            in 9..17 -> cell % 9 == house - 9
            else -> cell / 27 * 3 + cell % 9 / 3 == house - 18
        }
}

internal fun <T> List<T>.focusing(index: Int?): List<T> =
    if (index == null) this else listOfNotNull(getOrNull(index))
