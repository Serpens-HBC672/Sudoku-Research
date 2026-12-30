package io.github.serpenshbc672.sudoku

import android.content.ClipData
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.text.input.InputTransformation
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.maxLength
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.layout.*
import androidx.compose.ui.platform.ClipEntry
import androidx.compose.ui.platform.LocalClipboard
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.*
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.launch

@Composable
fun Controls(game: GameViewModel, messageMaxHeight: Dp, onBounds: (Rect) -> Unit) {
    val board = game.board ?: return
    val selected = game.selected
    val lobby = game.lobby && !game.creating
    val editing = !lobby && !game.working && !game.auto && game.solution == null
    val canType = editing && selected != null && board.givens[selected] == '0'
    MessagePanel(game, messageMaxHeight)
    if (!game.creating) TimerRow(game, editing)
    Actions(game, editing)
    Toolbar(game, editing)
    NumberPad(game, canType)
    StringPanel(game, onBounds)
}

internal fun GameViewModel.timeLabel() = "%02d:%02d".format(seconds / 60, seconds % 60)

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun TimerRow(game: GameViewModel, editing: Boolean) {
    val started = !game.lobby && game.clockStarted
    FlowRow(
        Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Row(
            Modifier.align(Alignment.CenterVertically),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (started) {
                Text(
                    game.timeLabel(),
                    fontFamily = FontFamily.Monospace,
                    color = colors.onSurfaceVariant,
                )
            }
            TextButton(
                game::toggleTimer,
                enabled = editing && game.board?.complete == false,
                colors = textActionColors(),
            ) {
                Text(
                    stringResource(
                        when {
                            game.timing -> R.string.pause_clock
                            started -> R.string.resume_clock
                            else -> R.string.start
                        }
                    )
                )
            }
        }
        Row(
            Modifier.align(Alignment.CenterVertically),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ToolIcon(Glyph.Pencil, editing, game.tool == Tool.Pencil) {
                game.toggleTool(Tool.Pencil)
            }
            ToolIcon(Glyph.Eraser, editing, game.tool == Tool.Eraser) {
                game.toggleTool(Tool.Eraser)
            }
            Chip(
                stringResource(R.string.candidates),
                game.candidates || game.auto,
                editing,
                game::toggleCandidates,
            )
        }
    }
}

@Composable
private fun NumberPad(game: GameViewModel, canType: Boolean) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
        for (digit in 1..9) {
            Surface(
                onClick = { game.input(digit) },
                enabled = canType,
                modifier = Modifier.weight(1f),
                color = colors.surfaceContainerLowest,
                shape = MaterialTheme.shapes.small,
            ) {
                Box(Modifier.heightIn(min = 48.dp), contentAlignment = Alignment.Center) {
                    Text(
                        "$digit",
                        fontSize = 22.sp,
                        fontFamily = FontFamily.Monospace,
                        fontWeight = FontWeight.Medium,
                        color = if (canType) colors.primary else colors.onSurfaceVariant,
                    )
                }
            }
        }
    }
}

@Composable
private fun Actions(game: GameViewModel, editing: Boolean) {
    var clear by remember { mutableStateOf(false) }
    var challenge by remember { mutableStateOf(false) }
    val board = game.board ?: return
    Row(
        Modifier.fillMaxWidth().height(IntrinsicSize.Min),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        val slot = Modifier.weight(1f).fillMaxHeight()
        if (game.creating) {
            Action(stringResource(R.string.verify), slot, editing, primary = true, game::validate)
            Action(
                stringResource(R.string.clear_board),
                slot,
                editing && board.grid.any { it != '0' },
            ) { clear = true }
        } else {
            val showingAnswer = game.solution != null
            val hintLabel =
                when {
                    game.auto && game.paused -> R.string.resume
                    game.auto -> R.string.pause
                    game.pending == null -> R.string.hint
                    game.pending?.finding?.technique == "fix" -> R.string.fix_apply
                    game.pending?.finding?.fill != null -> R.string.reveal
                    else -> R.string.apply_removals
                }
            Action(
                stringResource(hintLabel),
                slot,
                enabled = game.auto || (editing && !board.complete && game.choices.isEmpty()),
                primary = true,
                onClick = if (game.auto) game::togglePause else game::hint,
            )
            Action(
                stringResource(if (game.auto) R.string.takeover else R.string.auto_play),
                slot,
                enabled = game.auto || (editing && !board.complete),
                onClick = if (game.auto) game::stopAuto else game::startAuto,
            )
            Action(
                stringResource(if (showingAnswer) R.string.back_play else R.string.view_answer),
                slot,
                enabled = showingAnswer || editing,
                onClick = game::toggleSolution,
            )
        }
    }
    if (clear)
        Confirm(
            stringResource(R.string.clear_title),
            stringResource(R.string.clear_body),
            { clear = false },
            game::clearDraft,
        )
    if (game.creating && game.validated) {
        Action(
            stringResource(R.string.own_challenge),
            Modifier.fillMaxWidth(),
            editing,
            primary = true,
        ) {
            challenge = true
        }
    }
    if (challenge)
        Confirm(
            stringResource(R.string.challenge_title),
            stringResource(R.string.challenge_body),
            { challenge = false },
            game::challenge,
        )
}

@Composable
private fun Toolbar(game: GameViewModel, editing: Boolean) {
    var confirm by remember { mutableStateOf(false) }
    val history = game.timeline ?: return
    Surface(color = colors.surface, shape = MaterialTheme.shapes.medium) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceEvenly) {
            ToolIcon(Glyph.Undo, editing && history.past.isNotEmpty(), onClick = game::undo)
            ToolIcon(Glyph.Forward, editing && history.future.isNotEmpty(), onClick = game::redo)
            if (!game.creating) {
                val changed =
                    history.now.grid != history.now.givens ||
                        history.now.excluded.any { it != 0 } ||
                        history.now.manual.isNotEmpty()
                TextButton(game::assess, enabled = editing, colors = textActionColors()) {
                    Text(stringResource(R.string.rate))
                }
                ToolIcon(Glyph.Reset, editing && changed) { confirm = true }
            }
            val selected = game.selected
            val clearable =
                editing &&
                    selected != null &&
                    history.now.givens[selected] == '0' &&
                    history.now.grid[selected] != '0'
            if (game.creating) {
                TextButton({ game.input(0) }, enabled = clearable, colors = textActionColors()) {
                    Text(stringResource(R.string.clear_cell))
                }
            } else ToolIcon(Glyph.Clear, clearable) { game.input(0) }
        }
    }
    if (confirm)
        Confirm(
            stringResource(R.string.reset_title),
            stringResource(R.string.reset_body),
            { confirm = false },
            game::reset,
        )
}

@Composable
fun Action(
    text: String,
    modifier: Modifier,
    enabled: Boolean = true,
    primary: Boolean = false,
    onClick: () -> Unit,
) {
    Surface(
        onClick = onClick,
        enabled = enabled,
        modifier = modifier,
        shape = MaterialTheme.shapes.medium,
        color =
            if (primary && enabled) colors.primary
            else if (enabled) colors.surface else colors.background,
        border =
            if (primary && enabled) null
            else BorderStroke(1.dp, if (enabled) colors.outline else colors.outlineVariant),
        contentColor =
            when {
                !enabled -> colors.onSurfaceVariant
                primary -> colors.onPrimary
                else -> colors.onSurface
            },
    ) {
        Box(
            Modifier.heightIn(min = 48.dp).padding(vertical = 6.dp),
            contentAlignment = Alignment.Center,
        ) {
            Text(text, fontWeight = FontWeight.Medium, fontSize = 14.sp)
        }
    }
}

@Composable
private fun StringPanel(game: GameViewModel, onBounds: (Rect) -> Unit) {
    DisposableEffect(game) { onDispose { game.keyboardEditing = false } }
    val lobby = game.lobby && !game.creating
    val grid = (if (lobby) emptyBoard else game.board!!).grid.chunked(9).joinToString("\n")
    val input = game.draftInput.text.toString()
    val focus = LocalFocusManager.current
    var copied by remember { mutableStateOf(false) }
    LaunchedEffect(copied) {
        if (copied) {
            kotlinx.coroutines.delay(1200)
            copied = false
        }
    }
    val clipboard = LocalClipboard.current
    val scope = rememberCoroutineScope()
    val text = if (game.creating) input else grid
    Section(
        if (game.creating) stringResource(R.string.draft_string)
        else stringResource(R.string.current_grid)
    ) {
        if (game.creating) {
            OutlinedTextField(
                state = game.draftInput,
                modifier = Modifier.fillMaxWidth()
                    .onGloballyPositioned { onBounds(it.boundsInRoot()) }
                    .onFocusChanged { game.keyboardEditing = it.isFocused },
                placeholder = { Text(stringResource(R.string.input_hint)) },
                textStyle = LocalTextStyle.current.copy(fontFamily = FontFamily.Monospace),
                lineLimits = TextFieldLineLimits.MultiLine(minHeightInLines = 3, maxHeightInLines = 9),
                inputTransformation = InputTransformation.maxLength(512),
            )
        } else {
            Text(
                grid,
                fontFamily = FontFamily.Monospace,
                color = colors.onSurfaceVariant,
                fontSize = 15.sp,
                letterSpacing = 4.sp,
                modifier = Modifier.align(Alignment.CenterHorizontally),
            )
        }
        if (game.creating) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Action(
                    stringResource(R.string.to_grid),
                    Modifier.weight(1f),
                    !game.working && input.isNotBlank(),
                    true,
                ) {
                    focus.clearFocus()
                    game.importDraft(input)
                }
                Action(
                    stringResource(R.string.to_text),
                    Modifier.weight(1f),
                    !game.working && game.board!!.grid.any { it != '0' },
                ) {
                    game.exportDraft()
                }
            }
        }
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            if (copied) Text(stringResource(R.string.copied))
            Spacer(Modifier.weight(1f))
            ToolIcon(Glyph.Copy, !lobby && text.isNotBlank()) {
                scope.launch {
                    clipboard.setClipEntry(ClipEntry(ClipData.newPlainText(null, text)))
                    copied = true
                }
            }
            if (game.creating) ToolIcon(Glyph.Close, input.isNotEmpty()) { game.draftInput.clearText() }
        }
    }
}
