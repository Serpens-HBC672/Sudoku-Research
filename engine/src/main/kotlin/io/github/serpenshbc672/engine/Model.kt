package io.github.serpenshbc672.engine

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
data class Board(
    val givens: String,
    val grid: String,
    val excluded: List<Int>,
    val masks: List<Int>,
    val conflicts: List<Int>,
    val complete: Boolean,
    // Display-only annotations. Never pass these as solver constraints.
    val manual: List<Int> = emptyList(),
    @kotlinx.serialization.Transient val hintCells: Set<Int> = emptySet(),
) {
    fun position() = Position(givens, grid, excluded, manual)

    fun visibleMask(cell: Int, automatic: Boolean): Int =
        manual.getOrElse(cell) { 0 } or (if (automatic) masks[cell] else 0)
}

@Serializable
data class Position(
    val givens: String,
    val grid: String,
    val excluded: List<Int>,
    val manual: List<Int> = emptyList(),
)

@Serializable data class Fact(val cell: Int, val digit: Int)

@Serializable
enum class ProofRole {
    @SerialName("base") Base,
    @SerialName("cover") Cover,
    @SerialName("bridge") Bridge,
    @SerialName("endpoint") Endpoint,
    @SerialName("pivot") Pivot,
    @SerialName("wing") Wing,
    @SerialName("fin") Fin,
    @SerialName("set") Set,
    @SerialName("target") Target,
    @SerialName("guardian") Guardian,
    @SerialName("assumption") Assumption,
}

@Serializable
data class ProofGroup(
    val role: ProofRole,
    val cells: List<Int> = emptyList(),
    val candidates: List<Fact> = emptyList(),
    val houses: List<Int> = emptyList(),
)

@Serializable data class ProofNode(val cells: List<Int>, val digit: Int)

@Serializable
enum class LinkKind {
    @SerialName("strong") Strong,
    @SerialName("weak") Weak,
}

@Serializable data class ProofPath(val nodes: List<ProofNode>, val links: List<LinkKind>)

@Serializable
sealed interface ProofContradiction {
    @Serializable @SerialName("cell") data class Cell(val cell: Int) : ProofContradiction

    @Serializable
    @SerialName("house")
    data class House(val house: Int, val digit: Int) : ProofContradiction
}

@Serializable
data class ProofBranch(
    val assumption: Fact,
    val positive: Boolean,
    val cells: List<Int>,
    val depth: Int,
    val contradiction: ProofContradiction? = null,
)

@Serializable
data class Proof(
    val groups: List<ProofGroup> = emptyList(),
    val paths: List<ProofPath> = emptyList(),
    val branches: List<ProofBranch> = emptyList(),
)

@Serializable
data class Finding(
    val technique: String,
    val fill: Fact?,
    val eliminations: List<Fact>,
    val pattern: List<Int>,
    val digits: List<Int>,
    val unit: Int?,
    val target: Int?,
    val symmetry: String? = null,
    val kind: String? = null,
    val proof: Proof? = null,
)

/** A preview and the corresponding validated state, applied together or discarded. */
@Serializable data class Suggestion(val finding: Finding, val after: Board)

enum class Level {
    Easy,
    Medium,
    Hard,
}

@Serializable
data class Assessment(
    val steps: Int,
    val peak: Int,
    val sum: Int,
    val hardest: String?,
    val solved: Boolean,
    val hardestCount: Int,
    val ep: Int,
    val ed: Int,
    val yzfSum: Int,
    val hodokuSum: Int = 0,
    val hodokuSteps: Int = 0,
    val familyPeaks: Map<String, String> = emptyMap(),
    val bruteForceSteps: Int = 0,
    val hardestLogical: String? = null,
)

@Serializable
data class TechniqueRating(
    val seWeight: Int? = null,
    val yzfBase: Int? = null,
    val hodokuBase: Int? = null,
)

data class TechniqueCatalog(
    val keys: List<String>,
    val advanced: List<String>,
    val ratings: Map<String, TechniqueRating>,
)

class EngineError(val code: String, val differences: List<Int> = emptyList()) : Exception(code)

enum class BruteForceSolver(val key: String) {
    Backtracking("backtracking"),
    Dlx("dlx"),
    Tdoku("tdoku"),
}

interface SudokuEngine {
    fun techniqueCatalog(): TechniqueCatalog

    fun catalog(advanced: Boolean = false): List<String> =
        techniqueCatalog().let { if (advanced) it.advanced else it.keys }

    fun custom(clues: Int, seed: Long): Board

    fun assess(
        grid: String,
        solver: BruteForceSolver = BruteForceSolver.Dlx,
        allowBruteForce: Boolean = false,
    ): Assessment

    fun generate(level: Level, seed: Long): Board

    fun load(grid: String, draft: Boolean = false): Board

    fun restore(position: Position): Board

    fun enter(board: Board, cell: Int, digit: Int): Board

    fun candidate(board: Board, cell: Int, digit: Int, remove: Boolean): Board

    fun solveUnique(grid: String, solver: BruteForceSolver = BruteForceSolver.Dlx): String

    fun hints(
        board: Board,
        order: List<String>,
        all: Boolean = true,
        solver: BruteForceSolver = BruteForceSolver.Dlx,
    ): List<Suggestion>
}
