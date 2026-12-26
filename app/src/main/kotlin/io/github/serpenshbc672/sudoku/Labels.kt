package io.github.serpenshbc672.sudoku

import androidx.compose.ui.res.stringResource
import io.github.serpenshbc672.engine.Level

val Level.title
    @androidx.compose.runtime.Composable
    get() =
        when (this) {
            Level.Easy -> stringResource(R.string.easy)
            Level.Medium -> stringResource(R.string.medium)
            Level.Hard -> stringResource(R.string.hard)
        }

@androidx.compose.runtime.Composable
fun techniqueName(key: String, kind: String? = null): String {
    val family = techniqueFamily(key)
    return when (key) {
        "fatRing" -> when (kind) {
            "fitRing" -> stringResource(R.string.technique_fit_ring)
            "fatRing" -> stringResource(R.string.technique_fat_ring_variant)
            else -> family
        }
        "xyzRing" -> if (kind == "grouped") stringResource(R.string.technique_grouped_xyz_ring) else family
        "fireworks" -> when (kind) {
            "quadruple" -> stringResource(R.string.technique_fireworks_quadruple)
            "triple" -> stringResource(R.string.technique_fireworks_triple)
            "dual" -> stringResource(R.string.technique_fireworks_dual)
            else -> family
        }
        "tripletOddagon" -> if (kind == "xz") stringResource(R.string.technique_oddagon_xz) else family
        "uniqueMatrix", "brokenLoop", "reverseBug", "qiuDeadlyPattern" -> when (kind) {
            "type1", "type2", "type3", "type4" ->
                stringResource(R.string.technique_numbered, family, kind.last().digitToInt())
            "externalType1", "externalType2" ->
                stringResource(R.string.technique_external, family, kind.last().digitToInt())
            "locked" -> stringResource(R.string.technique_qiu_locked)
            else -> family
        }
        else -> family
    }
}

@androidx.compose.runtime.Composable
private fun techniqueFamily(key: String) =
    when (key) {
        "nakedSingle" -> stringResource(R.string.naked_single)
        "hiddenSingle" -> stringResource(R.string.hidden_single)
        "lockedCandidate" -> stringResource(R.string.locked_candidate)
        "nakedPair" -> stringResource(R.string.naked_pair)
        "hiddenPair" -> stringResource(R.string.hidden_pair)
        "gsp" -> stringResource(R.string.gsp)
        "nakedTriple" -> stringResource(R.string.naked_triple)
        "hiddenTriple" -> stringResource(R.string.hidden_triple)
        "nakedQuad" -> stringResource(R.string.naked_quad)
        "hiddenQuad" -> stringResource(R.string.hidden_quad)
        "xWing" -> stringResource(R.string.x_wing)
        "swordfish" -> stringResource(R.string.swordfish)
        "skyscraper" -> stringResource(R.string.skyscraper)
        "twoStringKite" -> stringResource(R.string.kite)
        "fullHouse" -> stringResource(R.string.technique_full_house)
        "jellyfish" -> stringResource(R.string.technique_jellyfish)
        "almostPair" -> stringResource(R.string.technique_almost_pair)
        "almostTriple" -> stringResource(R.string.technique_almost_triple)
        "bugOne" -> stringResource(R.string.technique_bug_one)
        "avoidableRectangle" -> stringResource(R.string.technique_avoidable_rectangle)
        "emptyRectangle" -> stringResource(R.string.technique_empty_rectangle)
        "eriPair" -> stringResource(R.string.technique_eri_pair)
        "wWing" -> stringResource(R.string.technique_w_wing)
        "xyWing" -> stringResource(R.string.technique_xy_wing)
        "xyzWing" -> stringResource(R.string.technique_xyz_wing)
        "xyzRing" -> stringResource(R.string.technique_xyz_ring)
        "bugPlusN" -> stringResource(R.string.technique_bug_plus_n)
        "bivalueOddagon" -> stringResource(R.string.technique_bivalue_oddagon)
        "wxyzWing" -> stringResource(R.string.technique_wxyz_wing)
        "uniqueRectangle" -> stringResource(R.string.technique_unique_rectangle)
        "uniqueLoop" -> stringResource(R.string.technique_unique_loop)
        "extendedRectangle" -> stringResource(R.string.technique_extended_rectangle)
        "finnedXWing" -> stringResource(R.string.technique_finned_x_wing)
        "finnedSwordfish" -> stringResource(R.string.technique_finned_swordfish)
        "finnedJellyfish" -> stringResource(R.string.technique_finned_jellyfish)
        "sueDeCoq" -> stringResource(R.string.technique_sue_de_coq)
        "fireworks" -> stringResource(R.string.technique_fireworks)
        "brokenWing" -> stringResource(R.string.technique_broken_wing)
        "xChain" -> stringResource(R.string.technique_x_chain)
        "xyChain" -> stringResource(R.string.technique_xy_chain)
        "aic" -> stringResource(R.string.technique_aic)
        "groupedAic" -> stringResource(R.string.technique_grouped_aic)
        "alsXZ" -> stringResource(R.string.technique_als_xz)
        "alsXYWing" -> stringResource(R.string.technique_als_xy_wing)
        "alsWWing" -> stringResource(R.string.technique_als_w_wing)
        "ahsXZ" -> stringResource(R.string.technique_ahs_xz)
        "ahsXYWing" -> stringResource(R.string.technique_ahs_xy_wing)
        "ahsWWing" -> stringResource(R.string.technique_ahs_w_wing)
        "alsChain" -> stringResource(R.string.technique_als_chain)
        "ahsChain" -> stringResource(R.string.technique_ahs_chain)
        "deathBlossom" -> stringResource(R.string.technique_death_blossom)
        "complexSwordfish" -> stringResource(R.string.technique_complex_swordfish)
        "complexJellyfish" -> stringResource(R.string.technique_complex_jellyfish)
        "complexSquirmbagFish" -> stringResource(R.string.technique_complex_squirmbag_fish)
        "blossomLoop" -> stringResource(R.string.technique_blossom_loop)
        "complexAic" -> stringResource(R.string.technique_complex_aic)
        "cellRegionFC" -> stringResource(R.string.technique_cell_region_fc)
        "whip" -> stringResource(R.string.technique_whip)
        "gWhip" -> stringResource(R.string.technique_g_whip)
        "dynamicChain" -> stringResource(R.string.technique_dynamic_chain)
        "braid" -> stringResource(R.string.technique_braid)
        "gBraid" -> stringResource(R.string.technique_g_braid)
        "skLoop" -> stringResource(R.string.technique_sk_loop)
        "msls" -> stringResource(R.string.technique_msls)
        "multifish" -> stringResource(R.string.technique_multifish)
        "juniorExocet" -> stringResource(R.string.technique_junior_exocet)
        "seniorExocet" -> stringResource(R.string.technique_senior_exocet)
        "weakExocet" -> stringResource(R.string.technique_weak_exocet)
        "tripletOddagon" -> stringResource(R.string.technique_triplet_oddagon)
        "extendedSubsetPrinciple" -> stringResource(R.string.technique_esp)
        "uniqueMatrix" -> stringResource(R.string.technique_unique_matrix)
        "braidAnalysisLite" -> stringResource(R.string.technique_braid_lite)
        "fatRing" -> stringResource(R.string.technique_fat_ring)
        "qiuDeadlyPattern" -> stringResource(R.string.technique_qiu)
        "brokenLoop" -> stringResource(R.string.technique_broken_loop)
        "reverseBug" -> stringResource(R.string.technique_reverse_bug)
        "bruteForce" -> stringResource(R.string.technique_brute_force)
        "fix" -> stringResource(R.string.fix)
        "advanced" -> stringResource(R.string.advanced_reveal)
        else -> key
    }

fun engineMessage(code: String) =
    when (code) {
        "invalidGrid" -> R.string.err_invalid_grid
        "givenChanged" -> R.string.err_given
        "conflict" -> R.string.err_conflict
        "noSolution" -> R.string.err_no_solution
        "multiple" -> R.string.err_multiple
        "wrongEntry" -> R.string.err_wrong_entry
        "wrongExclusion" -> R.string.err_exclusion
        "zeroCandidates" -> R.string.err_zero
        "invalidMove" -> R.string.err_invalid_move
        "searchLimit" -> R.string.err_limit
        "badFill",
        "badElimination" -> R.string.err_unsound
        else -> R.string.err_generic
    }
