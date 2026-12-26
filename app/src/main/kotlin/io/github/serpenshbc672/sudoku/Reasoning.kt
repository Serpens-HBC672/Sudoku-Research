package io.github.serpenshbc672.sudoku

import android.content.res.Resources
import io.github.serpenshbc672.engine.Fact
import io.github.serpenshbc672.engine.Finding
import io.github.serpenshbc672.engine.LinkKind
import io.github.serpenshbc672.engine.ProofBranch
import io.github.serpenshbc672.engine.ProofContradiction
import io.github.serpenshbc672.engine.ProofGroup
import io.github.serpenshbc672.engine.ProofNode
import io.github.serpenshbc672.engine.ProofRole

internal fun Resources.coordinate(i: Int) =
    getString(R.string.cell_coordinates, i / 9 + 1, i % 9 + 1)

internal fun Resources.unitName(u: Int?) =
    when (u) {
        null -> ""
        in 0..8 -> getString(R.string.unit_row, u + 1)
        in 9..17 -> getString(R.string.unit_col, u - 8)
        else -> getString(R.string.unit_box, u - 17)
    }

private fun Resources.join(parts: Iterable<Any>) = parts.joinToString(getString(R.string.separator))

private fun Resources.locations(cells: Iterable<Int>) = join(cells.map { coordinate(it) })

private fun Resources.houses(units: Iterable<Int>) = join(units.map { unitName(it) })

private fun Finding.groups(role: ProofRole) = proof?.groups.orEmpty().filter { it.role == role }

internal fun Resources.explain(f: Finding): String {
    val source = unitName(f.unit)
    val digits = join(f.digits.distinct())
    val cell = f.fill?.cell?.let { coordinate(it) }.orEmpty()
    return when (f.technique) {
        "fix" -> getString(R.string.guide_fix, cell)
        "advanced",
        "bruteForce" -> getString(R.string.guide_advanced, cell)
        "fullHouse" -> getString(R.string.guide_full_house, source, cell)
        "nakedSingle" -> getString(R.string.guide_naked_single, cell)
        "hiddenSingle" -> getString(R.string.guide_hidden_single, source, cell)
        "lockedCandidate" ->
            getString(
                R.string.guide_locked,
                source,
                digits,
                locations(f.pattern),
                unitName(f.target),
            )
        "nakedPair",
        "nakedTriple",
        "nakedQuad" ->
            getString(R.string.guide_naked, source, locations(f.pattern), f.pattern.size, digits)
        "hiddenPair",
        "hiddenTriple",
        "hiddenQuad" ->
            getString(R.string.guide_hidden, source, digits, locations(f.pattern), f.pattern.size)
        "gsp" -> explainSymmetry(f, cell)
        "xWing",
        "swordfish",
        "jellyfish",
        "finnedXWing",
        "finnedSwordfish",
        "finnedJellyfish",
        "complexSwordfish",
        "complexJellyfish",
        "complexSquirmbagFish" -> explainFish(f)
        "skyscraper",
        "twoStringKite" -> explainTwoLinks(f)
        "almostPair",
        "almostTriple" ->
            getQuantityString(
                R.plurals.guide_almost_subset,
                f.digits.size - 1,
                source,
                unitName(f.target),
                digits,
                f.digits.size,
                f.digits.size - 1,
            )
        "emptyRectangle" -> explainEmptyRectangle(f)
        "eriPair" ->
            getString(R.string.guide_eri_pair, locations(f.pattern.take(2)), digits, source)
        "wWing" ->
            getString(
                R.string.guide_w_wing,
                locations(f.pattern.take(2)),
                digits,
                source,
                f.groups(ProofRole.Bridge).first().candidates.first().digit,
                f.eliminations.first().digit,
            )
        "xyWing",
        "xyzWing" ->
            getString(
                if (f.technique == "xyWing") R.string.guide_xy_wing else R.string.guide_xyz_wing,
                coordinate(f.pattern.first()),
                locations(f.pattern.drop(1)),
                f.eliminations.first().digit,
            )
        "extendedSubsetPrinciple" ->
            getString(R.string.guide_esp, f.pattern.size, f.eliminations.first().digit)
        "braidAnalysisLite" -> getString(R.string.guide_braid_lite, digits)
        "uniqueMatrix", "reverseBug", "qiuDeadlyPattern", "brokenLoop" -> explainGuardians(f)
        "fatRing" ->
            getString(
                R.string.guide_fat_ring,
                coordinate(f.groups(ProofRole.Pivot).single().cells.single()),
                f.pattern.size,
                digits,
            )
        "xyzRing" -> {
            // The fast path and the general ring finder order their cells differently.
            val bridge = f.groups(ProofRole.Bridge).single()
            getString(
                R.string.guide_xyz_ring,
                coordinate(f.groups(ProofRole.Pivot).single().cells.single()),
                locations(f.groups(ProofRole.Wing).flatMap(ProofGroup::cells)),
                houses(bridge.houses),
                digits,
                bridge.candidates.first().digit,
            )
        }
        "wxyzWing" ->
            getString(
                R.string.guide_wxyz_wing,
                locations(f.pattern),
                digits,
                f.eliminations.first().digit,
            )
        "sueDeCoq" -> getString(R.string.guide_sue_de_coq, source, unitName(f.target), digits)
        "fireworks" ->
            getString(
                when (f.kind) {
                    "quadruple" -> R.string.guide_fireworks_quadruple
                    "triple" -> R.string.guide_fireworks_triple
                    else -> R.string.guide_fireworks_dual
                },
                locations(f.groups(ProofRole.Pivot).flatMap(ProofGroup::cells)),
                digits,
            )
        "brokenWing" -> getString(R.string.guide_broken_wing, digits)
        "uniqueRectangle",
        "uniqueLoop",
        "extendedRectangle",
        "bivalueOddagon" -> explainUniqueness(f, digits)
        "avoidableRectangle" ->
            getString(
                if (f.kind == "type2") R.string.guide_avoidable_double
                else R.string.guide_avoidable_single,
                digits,
            )
        "bugOne" -> getString(R.string.guide_bug_one, cell)
        "bugPlusN" -> getString(R.string.guide_bug_plus_n)
        "xChain",
        "xyChain",
        "aic",
        "groupedAic" -> explainChain(f)
        "complexAic" -> explainComplexChain(f)
        "cellRegionFC",
        "whip",
        "gWhip",
        "dynamicChain",
        "braid",
        "gBraid" -> explainForcing(f)
        "alsXZ" ->
            getString(
                if (f.kind == "alsDoubleRcc") R.string.guide_als_double else R.string.guide_als_xz,
                join(
                    f.groups(ProofRole.Bridge)
                        .flatMap { group -> group.candidates.map(Fact::digit) }
                        .distinct()
                ),
            )
        "alsChain",
        "alsXYWing" ->
            getString(
                if (f.kind == "alsStrongLoop") R.string.guide_als_loop
                else R.string.guide_als_chain,
                f.groups(ProofRole.Set).size,
                join(f.digits.dropLast(1)),
                f.digits.last(),
            )
        "alsWWing" -> getString(R.string.guide_als_w_wing, f.eliminations.first().digit)
        "ahsXZ" ->
            getString(
                R.string.guide_ahs_xz,
                locations(f.groups(ProofRole.Bridge).flatMap(ProofGroup::cells)),
                if (f.groups(ProofRole.Bridge).single().cells.size == 2)
                    getString(R.string.guide_ahs_two_slots)
                else getString(R.string.guide_ahs_one_slot),
            )
        "ahsXYWing",
        "ahsChain",
        "ahsWWing" ->
            getString(
                if (f.technique == "ahsWWing") R.string.guide_ahs_w_wing
                else R.string.guide_ahs_chain
            )
        "deathBlossom" ->
            getString(
                R.string.guide_death_blossom,
                coordinate(f.groups(ProofRole.Pivot).first().cells.first()),
                f.eliminations.first().digit,
            )
        "blossomLoop" ->
            getString(
                R.string.guide_blossom_loop,
                coordinate(f.groups(ProofRole.Pivot).first().cells.first()),
                f.eliminations.first().digit,
            )
        "skLoop",
        "msls" ->
            getString(
                R.string.guide_msls,
                f.groups(ProofRole.Base).first().cells.size,
                f.groups(ProofRole.Cover).sumOf { it.houses.size },
            )
        "juniorExocet",
        "seniorExocet",
        "weakExocet" -> explainExocet(f, digits)
        "tripletOddagon" ->
            if (f.kind == "xz") {
                val (near, far) = f.groups(ProofRole.Guardian)
                getString(
                    R.string.guide_oddagon_xz,
                    coordinate(f.groups(ProofRole.Bridge).single().cells.single()),
                    near.candidates.single().digit,
                    coordinate(near.cells.single()),
                    far.candidates.single().digit,
                    coordinate(far.cells.single()),
                )
            } else getString(R.string.guide_triplet_oddagon, digits)
        "multifish" ->
            getString(
                R.string.guide_multifish,
                digits,
                houses(f.groups(ProofRole.Base).flatMap(ProofGroup::houses)),
                locations(f.groups(ProofRole.Bridge).flatMap(ProofGroup::cells)),
            )
        else -> action(f)
    }
}

private fun Resources.explainSymmetry(f: Finding, cell: String): String {
    val symmetry =
        getString(
            when (f.symmetry) {
                "diagonal" -> R.string.sym_diagonal
                "antidiagonal" -> R.string.sym_anti
                else -> R.string.sym_central
            }
        )
    return when (f.kind) {
        "pair" -> getString(R.string.guide_pair, symmetry, locations(f.pattern), cell)
        "axis" -> getString(R.string.guide_axis, symmetry)
        else -> getString(R.string.guide_mirror, symmetry)
    }
}

private fun Resources.explainFish(f: Finding): String {
    val bases = f.groups(ProofRole.Base).flatMap(ProofGroup::houses)
    val covers = f.groups(ProofRole.Cover).flatMap(ProofGroup::houses)
    val fins = f.groups(ProofRole.Fin).flatMap(ProofGroup::cells)
    return if (fins.isEmpty()) {
        getString(R.string.guide_fish, f.digits.single(), houses(bases), houses(covers), bases.size)
    } else {
        getString(
            R.string.guide_finned_fish,
            f.digits.single(),
            houses(bases),
            houses(covers),
            locations(fins),
            bases.size,
        )
    }
}

private fun Resources.explainTwoLinks(f: Finding): String {
    val (a, b, c, d) = f.pattern
    val kite = f.technique == "twoStringKite"
    val row = f.kind == "row"
    val u = if (kite || row) a / 9 else 9 + a % 9
    val v = if (!kite && row) b / 9 else 9 + b % 9
    return getString(
        if (kite) R.string.guide_kite else R.string.guide_roofs,
        f.digits.single(),
        unitName(u),
        unitName(v),
        coordinate(a),
        coordinate(b),
        coordinate(c),
        coordinate(d),
    )
}

private fun Resources.explainEmptyRectangle(f: Finding): String {
    val base = f.groups(ProofRole.Base).first()
    val near = f.groups(ProofRole.Bridge).first()
    val far = f.groups(ProofRole.Endpoint).first()
    return getString(
        R.string.guide_empty_rectangle,
        f.digits.single(),
        unitName(f.unit),
        unitName(base.houses.last()),
        unitName(near.houses.last()),
        coordinate(near.cells.single()),
        coordinate(far.cells.single()),
        unitName(f.target),
    )
}

private fun Resources.explainChain(f: Finding): String {
    val nodes = f.proof?.paths?.firstOrNull()?.nodes.orEmpty()
    val shape =
        when (f.technique) {
            "xChain" -> R.string.guide_x_chain
            "xyChain" -> R.string.guide_xy_chain
            "groupedAic" -> R.string.guide_grouped_aic
            else -> R.string.guide_aic
        }
    val conclusion =
        when (f.kind) {
            "strongLoop",
            "aicStrongLoop" -> R.string.guide_chain_strong_loop
            "weakLoop",
            "aicWeakLoop" -> R.string.guide_chain_weak_loop
            "continuous" -> R.string.guide_chain_continuous
            else -> R.string.guide_chain_open
        }
    return getString(shape) +
        "\n\n" +
        getString(conclusion, nodeDescription(nodes.first()), nodeDescription(nodes.last()))
}

private fun Resources.explainGuardians(f: Finding): String {
    val premise =
        when (f.technique) {
            "uniqueMatrix" -> {
                val base = f.groups(ProofRole.Base).single().candidates.map { it.digit }.distinct().sorted()
                getString(R.string.guide_unique_matrix, join(base))
            }
            "reverseBug" ->
                getString(R.string.guide_reverse_bug, locations(f.groups(ProofRole.Guardian).single().cells))
            "qiuDeadlyPattern" ->
                getString(R.string.guide_qiu, locations(f.groups(ProofRole.Base).single().cells))
            else -> getString(R.string.guide_broken_loop)
        }
    val consequence =
        when (f.kind) {
            "type1" -> if (f.fill != null) R.string.guide_guardian_fill else R.string.guide_unique_single_escape
            "type2" -> R.string.guide_unique_shared_escape
            "type3" -> R.string.guide_unique_subset_escape
            "type4" -> when (f.technique) {
                "uniqueMatrix" -> R.string.guide_matrix_confined
                "reverseBug" -> R.string.guide_reverse_link
                else -> R.string.guide_guardian_link
            }
            "locked" -> R.string.guide_qiu_locked
            "externalType1" -> R.string.guide_qiu_external_single
            "externalType2" -> R.string.guide_qiu_external_shared
            else -> return premise
        }
    return premise + "\n\n" + getString(consequence)
}

private fun Resources.explainUniqueness(f: Finding, digits: String): String {
    val pattern =
        when (f.technique) {
            "bivalueOddagon" -> R.string.guide_bivalue_oddagon
            "uniqueLoop" -> R.string.guide_unique_loop
            "extendedRectangle" -> R.string.guide_extended_rectangle
            else -> R.string.guide_unique_rectangle
        }
    val consequence =
        when (f.kind) {
            "type1" -> R.string.guide_unique_single_escape
            "type2" -> R.string.guide_unique_shared_escape
            "type3" -> R.string.guide_unique_subset_escape
            "type4" -> R.string.guide_unique_strong_link
            else -> R.string.guide_unique_hidden_links
        }
    return getString(pattern, digits) + "\n\n" + getString(consequence)
}

private fun Resources.explainComplexChain(f: Finding): String =
    when (f.kind) {
        "urForceChain" -> getString(R.string.guide_rectangle_force_chain)
        "tripletOddagonForceChain" -> getString(R.string.guide_oddagon_force_chain)
        else -> {
            val node = f.proof!!.paths.first().nodes.first()
            getString(R.string.guide_complex_aic) +
                "\n\n" +
                getString(
                    if (f.fill != null) R.string.guide_chain_strong_loop
                    else R.string.guide_chain_weak_loop,
                    nodeDescription(node),
                )
        }
    }

private fun Resources.explainForcing(f: Finding): String {
    val branches = f.proof?.branches.orEmpty()
    val introduction =
        when (f.kind) {
            "cellForcing" -> R.string.guide_cell_forcing
            "regionForcing" -> R.string.guide_region_forcing
            "whip" -> R.string.guide_whip
            "gWhip" -> R.string.guide_grouped_whip
            "braid" -> R.string.guide_braid
            "gBraid" -> R.string.guide_grouped_braid
            else -> R.string.guide_dynamic_chain
        }
    val conclusion =
        if (branches.size == 1) {
            getString(
                R.string.guide_forcing_contradiction,
                branchAssumption(branches.single()),
                contradictionDescription(branches.single().contradiction).orEmpty(),
            )
        } else getString(R.string.guide_forcing_common, branches.size)
    return getString(introduction) + "\n\n" + conclusion
}

private fun Resources.explainExocet(f: Finding, digits: String): String {
    val bases = f.groups(ProofRole.Base).flatMap(ProofGroup::cells)
    val targets = f.groups(ProofRole.Target).flatMap(ProofGroup::cells)
    return getString(
        when (f.kind) {
            "juniorExocetFixedTarget",
            "seniorExocetFixedEndo" -> R.string.guide_exocet_fixed
            "doubleJuniorExocet",
            "juniorExocetLinked" -> R.string.guide_exocet_linked
            "weakExocet" -> R.string.guide_exocet_weak
            else -> R.string.guide_exocet
        },
        locations(bases),
        locations(targets),
        digits,
    )
}

internal fun Resources.action(f: Finding): String =
    f.fill?.let { getString(R.string.guide_fill, coordinate(it.cell), it.digit) }
        ?: getString(R.string.guide_remove, join(factLines(f.eliminations)))

internal fun Resources.factLines(facts: List<Fact>): List<String> =
    facts.groupBy(Fact::cell).toSortedMap().map { (cell, entries) ->
        getString(
            R.string.guide_cell,
            coordinate(cell),
            join(entries.map(Fact::digit).distinct().sorted()),
        )
    }

internal fun Resources.nodeDescription(node: ProofNode) =
    getString(
        if (node.cells.size == 1) R.string.guide_candidate_node else R.string.guide_candidate_group,
        locations(node.cells),
        node.digit,
    )

internal fun Resources.linkDescription(from: ProofNode, kind: LinkKind, to: ProofNode) =
    getString(
        if (kind == LinkKind.Strong) R.string.guide_strong_link else R.string.guide_weak_link,
        nodeDescription(from),
        nodeDescription(to),
    )

internal fun Resources.branchAssumption(branch: ProofBranch): String =
    getString(
        if (branch.positive) R.string.proof_assume_true else R.string.proof_assume_false,
        coordinate(branch.assumption.cell),
        branch.assumption.digit,
    )

internal fun Resources.branchDescription(branch: ProofBranch): String =
    listOfNotNull(
            contradictionDescription(branch.contradiction),
            getString(R.string.proof_branch_support, branch.depth, locations(branch.cells)),
        )
        .joinToString("\n")

private fun Resources.contradictionDescription(contradiction: ProofContradiction?): String? =
    when (contradiction) {
        is ProofContradiction.Cell ->
            getString(R.string.proof_empty_cell, coordinate(contradiction.cell))
        is ProofContradiction.House ->
            getString(
                R.string.proof_empty_house,
                unitName(contradiction.house),
                contradiction.digit,
            )
        null -> null
    }

internal fun proofRoleLabel(role: ProofRole) =
    when (role) {
        ProofRole.Base -> R.string.proof_base
        ProofRole.Cover -> R.string.proof_cover
        ProofRole.Bridge -> R.string.proof_bridge
        ProofRole.Endpoint -> R.string.proof_endpoint
        ProofRole.Pivot -> R.string.proof_pivot
        ProofRole.Wing -> R.string.proof_wing
        ProofRole.Fin -> R.string.proof_fin
        ProofRole.Set -> R.string.proof_set
        ProofRole.Target -> R.string.proof_target
        ProofRole.Guardian -> R.string.proof_guardian
        ProofRole.Assumption -> R.string.proof_assumption
    }
