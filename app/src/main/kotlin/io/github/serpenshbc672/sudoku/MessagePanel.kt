package io.github.serpenshbc672.sudoku

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.gestures.FlingBehavior
import androidx.compose.foundation.gestures.ScrollScope
import androidx.compose.foundation.gestures.ScrollableDefaults
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.platform.LocalResources
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.*
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.unit.Velocity
import io.github.serpenshbc672.engine.*

private data class Notice(val text: String, val tone: Tone = Tone.Info)

/**
 * A pending operation temporarily owns the panel. Persistent page feedback survives navigation but
 * expires on the next change of position.
 */
@Composable
private fun notice(game: GameViewModel, board: Board): Notice {
    val r = LocalResources.current
    val note = game.feedback
    val hint = game.pending?.finding
    val applied = game.lastStep
    val id = note.notice
    return when {
        game.working -> Notice(stringResource(R.string.calculating))
        id != null && note.tone == Tone.Error -> Notice(stringResource(id), Tone.Error)
        game.lobby && !game.creating -> Notice(stringResource(R.string.guide_lobby))
        game.solution != null -> Notice(stringResource(R.string.answer_mode))
        game.choices.isNotEmpty() -> Notice(stringResource(R.string.choices), Tone.Hint)
        hint?.technique == "fix" -> Notice(r.explain(hint), Tone.Error)
        hint != null -> Notice(r.explain(hint), Tone.Hint)
        board.conflicts.isNotEmpty() -> Notice(stringResource(R.string.err_conflict), Tone.Error)
        id == R.string.stalled ->
            Notice(
                stringResource(
                    if (game.bruteForce) R.string.stalled else R.string.stalled_logic_only,
                    game.selected?.let { r.coordinate(it) }.orEmpty(),
                )
            )
        id != null -> Notice(stringResource(id), note.tone)
        game.creating && game.validated ->
            Notice(stringResource(R.string.guide_valid, game.givenCount), Tone.Success)
        game.creating ->
            Notice(
                stringResource(if (game.draftEdited) R.string.guide_edit else R.string.guide_draft)
            )
        board.complete ->
            Notice(
                if (game.seconds > 0)
                    stringResource(R.string.guide_win, game.timeLabel(), board.hintCells.size)
                else stringResource(R.string.win),
                Tone.Success,
            )
        applied != null -> {
            val fill = applied.fill
            val result =
                if (applied.technique == "fix") stringResource(R.string.guide_fixed)
                else if (fill != null) stringResource(R.string.guide_applied, r.action(applied))
                else
                    stringResource(
                        R.string.guide_erased,
                        applied.eliminations
                            .map { it.digit }
                            .distinct()
                            .sorted()
                            .joinToString(stringResource(R.string.separator)),
                    )
            Notice(result, Tone.Hint)
        }
        game.auto -> Notice(stringResource(R.string.auto_running))
        game.tool == Tool.Pencil -> Notice(stringResource(R.string.note_add))
        game.tool == Tool.Eraser -> Notice(stringResource(R.string.note_remove))
        board.grid != board.givens || board.excluded.any { it != 0 } || board.manual.isNotEmpty() ->
            Notice(stringResource(R.string.guide_continue))
        game.custom == null && game.level == null ->
            Notice(stringResource(R.string.guide_challenge))
        else -> Notice(stringResource(R.string.guide_play))
    }
}

@Composable
internal fun Modifier.messageScroll(scroll: ScrollState): Modifier {
    val fling = ScrollableDefaults.flingBehavior()
    val boundary = remember(scroll, fling) { MessageScrollBoundary(scroll, fling) }
    return nestedScroll(boundary).verticalScroll(scroll, flingBehavior = boundary)
}

private class MessageScrollBoundary(
    private val scroll: ScrollState,
    private val fling: FlingBehavior,
) : NestedScrollConnection, FlingBehavior {
    override suspend fun ScrollScope.performFling(initialVelocity: Float): Float {
        if (!keepFlingInMessage) return with(fling) { performFling(initialVelocity) }

        // onPostScroll consumes overflow to keep the page still. The decay must
        // see the actual edge or it keeps intercepting taps on a stationary list.
        val outer = this
        val bounded = object : ScrollScope {
            override fun scrollBy(pixels: Float): Float {
                val consumed = outer.scrollBy(pixels)
                return when {
                    pixels > 0 && !scroll.canScrollForward -> 0f
                    pixels < 0 && !scroll.canScrollBackward -> 0f
                    else -> consumed
                }
            }
        }
        with(fling) { bounded.performFling(initialVelocity) }
        return 0f
    }

    private var pageDrag = 0f
    private var keepFlingInMessage = false

    override fun onPostScroll(
        consumed: Offset,
        available: Offset,
        source: NestedScrollSource,
    ): Offset {
        if (source == NestedScrollSource.UserInput && (consumed.y != 0f || available.y != 0f)) {
            // A drag delta already at the edge belongs to the outer page.
            pageDrag = if (consumed.y == 0f) available.y else 0f
        }
        return if (source == NestedScrollSource.SideEffect && keepFlingInMessage)
            Offset(0f, available.y)
        else Offset.Zero
    }

    override suspend fun onPreFling(available: Velocity): Velocity {
        keepFlingInMessage = scroll.maxValue > 0 && pageDrag * available.y <= 0f
        pageDrag = 0f
        return Velocity.Zero
    }

    override suspend fun onPostFling(consumed: Velocity, available: Velocity): Velocity {
        val remaining = if (keepFlingInMessage) Velocity(0f, available.y) else Velocity.Zero
        keepFlingInMessage = false
        return remaining
    }
}

@Composable
fun MessagePanel(game: GameViewModel, maxHeight: Dp) {
    val board = game.board ?: return
    val hint = game.pending?.finding
    val current = notice(game, board)
    val ink = colors.noticeInk(current.tone)
    val scroll = rememberScrollState()
    LaunchedEffect(hint, game.lastStep, game.feedback, game.solution) {
        scroll.scrollTo(0)
    }
    Surface(
        color = ink.background,
        contentColor = ink.foreground,
        shape = MaterialTheme.shapes.medium,
        modifier =
            Modifier.fillMaxWidth()
                .heightIn(min = minOf(52.dp, maxHeight), max = maxHeight)
                .semantics { liveRegion = LiveRegionMode.Polite },
    ) {
        Row(
            Modifier.drawBehind { drawRect(ink.foreground, size = Size(3.dp.toPx(), size.height)) }
                .padding(start = 10.dp, end = 10.dp, top = 8.dp, bottom = 8.dp)
                .messageScroll(scroll)
        ) {
            Text(
                "»",
                Modifier.clearAndSetSemantics {},
                fontWeight = FontWeight.Bold,
                fontSize = 17.sp,
                lineHeight = 20.sp,
            )
            Spacer(Modifier.width(6.dp))
            Column(
                Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(4.dp),
            ) {
                if (game.paused)
                    Text(
                        stringResource(R.string.auto_paused),
                        style = MaterialTheme.typography.titleSmall,
                    )
                if (hint != null)
                    Text(techniqueName(hint.technique, hint.kind), style = MaterialTheme.typography.titleSmall)
                Text(current.text, fontSize = 14.sp, lineHeight = 20.sp)
                if (game.choices.isNotEmpty()) HintChoices(game)
                if (hint != null)
                    HintDetail(hint, game.auto, game.proofLayer, game::cycleProofLayer)
                if (!game.working) Report(game.feedback, game.techniqueRatings)
            }
        }
    }
}

/** Render the list from the current snapshot. Changing the board invalidates all its choices. */
@Composable
private fun HintChoices(game: GameViewModel) {
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        for (item in game.choices) {
            val key = item.finding.technique
            val rating = game.techniqueRatings[key]
            val ink = colors.techniqueInk(rating, fallback = key == "bruteForce")
            Surface(
                onClick = { game.pickHint(item) },
                modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                shape = MaterialTheme.shapes.medium,
                color = ink.background,
            ) {
                Box(
                    Modifier.padding(horizontal = 9.dp, vertical = 6.dp),
                    contentAlignment = Alignment.CenterStart,
                ) {
                    TechniqueRowLabel(key, rating, ink.foreground, kind = item.finding.kind)
                }
            }
        }
    }
    TextButton(game::cancelChoices) { Text(stringResource(R.string.collapse_choices)) }
}

@Composable
private fun HintDetail(hint: Finding, automatic: Boolean, layer: Int?, cycleLayer: () -> Unit) {
    val r = LocalResources.current
    if (hint.technique == "advanced" || hint.technique == "bruteForce") return
    if (automatic) {
        Text(
            stringResource(
                when {
                    hint.technique == "fix" -> R.string.auto_fix
                    hint.fill != null -> R.string.auto_fill
                    else -> R.string.auto_erase
                }
            ),
            style = MaterialTheme.typography.bodyMedium,
        )
    } else {
        Text(
            stringResource(
                when {
                    hint.technique == "fix" -> R.string.guide_confirm_fix
                    hint.fill != null -> R.string.guide_confirm_fill
                    else -> R.string.guide_confirm_erase
                }
            ),
            style = MaterialTheme.typography.bodyMedium,
        )
    }
    if (hint.fill != null && automatic) {
        Text(r.action(hint), fontWeight = FontWeight.Medium, fontSize = 14.sp, lineHeight = 20.sp)
    } else if (hint.eliminations.isNotEmpty()) {
        EliminationDetail(hint)
    }
    hint.proof?.let { ProofDetails(hint, it, layer, cycleLayer) }
}

@Composable
private fun EliminationDetail(hint: Finding) {
    val r = LocalResources.current
    val lines = remember(hint, r) { r.factLines(hint.eliminations) }
    if (lines.size <= 3) {
        Text(stringResource(R.string.proof_eliminations), fontWeight = FontWeight.Medium)
        Text(lines.joinToString("\n"), fontSize = 14.sp, lineHeight = 20.sp)
        return
    }
    var expanded by remember(hint) { mutableStateOf(false) }
    TextButton({ expanded = true }) {
        Text(stringResource(R.string.guide_more, hint.eliminations.size))
    }
    if (expanded)
        AlertDialog(
            onDismissRequest = { expanded = false },
            title = { Text(techniqueName(hint.technique, hint.kind)) },
            text = {
                Text(lines.joinToString("\n"), Modifier.verticalScroll(rememberScrollState()))
            },
            confirmButton = {
                TextButton({ expanded = false }) { Text(stringResource(R.string.close)) }
            },
        )
}

@Composable
private fun Report(feedback: Feedback, ratings: Map<String, TechniqueRating>) {
    val r = LocalResources.current
    if (feedback.differences.isNotEmpty()) {
        val coords =
            feedback.differences.take(6).joinToString(stringResource(R.string.separator)) {
                r.coordinate(it)
            }
        Text(
            stringResource(R.string.guide_multiple, coords, feedback.differences.size),
            fontSize = 14.sp,
            lineHeight = 20.sp,
        )
    }
    feedback.report?.let { report ->
        val hardest = report.hardest
        if (!report.solved)
            Text(pluralStringResource(R.plurals.guide_partial, report.steps, report.steps))
        if (hardest != null) RatingReport(report, hardest, ratings)
        else if (report.solved) Text(stringResource(R.string.full_grid))
    }
    feedback.durationMs?.let {
        Text(
            stringResource(R.string.guide_performance, it),
            style = MaterialTheme.typography.labelMedium,
        )
    }
}

@Composable
private fun RatingReport(
    report: Assessment,
    hardest: String,
    ratings: Map<String, TechniqueRating>,
) {
    if (report.bruteForceSteps > 0) {
        Text(stringResource(R.string.rating_brute_steps, report.bruteForceSteps))
    }
    val tier =
        when {
            report.peak < 160 -> R.string.rating_tier_intro
            report.peak < 250 -> R.string.rating_tier_easy
            report.peak < 350 -> R.string.rating_tier_medium
            report.peak < 450 -> R.string.rating_tier_hard
            report.peak < 550 -> R.string.rating_tier_very_hard
            else -> R.string.rating_tier_extreme
        }
    Text(stringResource(R.string.rating_se, report.peak / 100.0), fontWeight = FontWeight.Medium)
    Text(stringResource(R.string.rating_se_sum, report.sum / 100.0))
    Text(
        stringResource(
            R.string.rating_highest,
            report.steps,
            techniqueName(hardest),
            report.hardestCount,
            stringResource(tier),
        )
    )
    if (report.bruteForceSteps > 0) {
        report.hardestLogical?.let { key ->
            Text(stringResource(R.string.rating_highest_logical, techniqueName(key)))
        }
    }
    Text(
        stringResource(
            R.string.rating_early,
            report.peak / 100.0,
            report.ep / 100.0,
            report.ed / 100.0,
        )
    )
    Text(stringResource(R.string.rating_base_sum, report.yzfSum))
    when {
        report.hodokuSteps == report.steps ->
            Text(stringResource(R.string.rating_hodoku_sum, report.hodokuSum))
        report.hodokuSteps > 0 ->
            Text(
                pluralStringResource(
                    R.plurals.rating_hodoku_partial,
                    report.hodokuSteps,
                    report.hodokuSum,
                    report.hodokuSteps,
                    report.steps,
                )
            )
        else -> Text(stringResource(R.string.rating_hodoku_unavailable))
    }
    for ((family, title) in ratingFamilies) {
        val key = report.familyPeaks[family] ?: continue
        val se = ratings[key]?.seWeight ?: continue
        Text(
            stringResource(
                R.string.rating_family_peak,
                stringResource(title),
                techniqueName(key),
                se / 100.0,
            )
        )
    }
    Text(stringResource(R.string.rating_explain), style = MaterialTheme.typography.bodySmall)
}

private val ratingFamilies =
    listOf(
        "sets" to R.string.rating_family_sets,
        "chains" to R.string.rating_family_chains,
        "rank" to R.string.rating_family_rank,
        "fish" to R.string.rating_family_fish,
    )
