package io.github.serpenshbc672.sudoku

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.*
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun Settings(
    game: GameViewModel,
    currentLanguage: LanguageOption,
    openLanguageSettings: () -> Unit,
    openSolverSettings: () -> Unit,
) {
    var sorting by remember { mutableStateOf(false) }
    Section(stringResource(R.string.appearance)) {
        FlowRow(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            ThemeChoice.entries.forEach { theme ->
                Chip(theme.title, game.theme == theme) { game.setAppearance(theme) }
            }
        }
    }
    LanguageSettingsEntry(currentLanguage, openLanguageSettings)
    Section(stringResource(R.string.hint_settings)) {
        HintModeSettings(game.hintMode, game::setHintMode)
        HorizontalDivider()
        Setting(techniqueName("bruteForce"), stringResource(R.string.brute_force_help)) {
            Toggle(techniqueName("bruteForce"), game.bruteForce, game::allowBruteForce)
        }
        HorizontalDivider()
        Setting(stringResource(R.string.technique_order), stringResource(R.string.order_help)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    stringResource(R.string.order_count, game.order.size),
                    Modifier.weight(1f),
                    fontSize = 15.sp,
                )
                TextButton({ sorting = true }) { Text(stringResource(R.string.change_order)) }
            }
        }
        Text(stringResource(R.string.auto_time, game.interval / 1000f))
        val intervalLabel = stringResource(R.string.auto_interval)
        Slider(
            value = game.interval.toFloat(),
            onValueChange = { game.setIntervalMs(kotlin.math.round(it / 100f).toInt() * 100) },
            valueRange = MIN_STEP_MS.toFloat()..MAX_STEP_MS.toFloat(),
            steps = (MAX_STEP_MS - MIN_STEP_MS) / 100 - 1,
            colors =
                SliderDefaults.colors(
                    activeTickColor = androidx.compose.ui.graphics.Color.Transparent,
                    inactiveTickColor = androidx.compose.ui.graphics.Color.Transparent,
                ),
            modifier =
                Modifier.padding(horizontal = 22.dp).semantics {
                    contentDescription = intervalLabel
                },
        )
        Text(
            stringResource(R.string.interval_help),
            style = MaterialTheme.typography.bodySmall,
            color = colors.onSurfaceVariant,
        )
    }
    SolverSettingsEntry(game.bruteForceSolver, openSolverSettings)
    Section(stringResource(R.string.more_settings)) {
        Setting(stringResource(R.string.performance), stringResource(R.string.performance_help)) {
            Toggle(stringResource(R.string.performance), game.monitor, game::monitorPerformance)
        }
        KeyboardSettings(game)
        TextButton(
            game::resetBindings,
            enabled = game.bindings != defaultBindings,
            colors = textActionColors(),
        ) {
            Text(stringResource(R.string.clear_preferences))
        }
    }
    if (sorting) OrderDialog(game) { sorting = false }
}

@Composable
private fun HintModeSettings(selected: HintMode, onSelect: (HintMode) -> Unit) {
    Text(
        stringResource(R.string.hint_mode),
        Modifier.semantics { heading() },
        style = MaterialTheme.typography.titleSmall,
    )
    Column(Modifier.selectableGroup()) {
        HintMode.entries.forEachIndexed { index, mode ->
            if (index > 0) HorizontalDivider(color = colors.outlineVariant)
            HintModeOption(mode, selected == mode) { onSelect(mode) }
        }
    }
}

@Composable
private fun HintModeOption(mode: HintMode, selected: Boolean, onSelect: () -> Unit) {
    val title = stringResource(mode.titleId)
    Setting(title, stringResource(mode.helpId)) {
        Row(
            Modifier.fillMaxWidth()
                .selectable(selected, role = Role.RadioButton, onClick = onSelect)
                .heightIn(min = 56.dp)
                .padding(top = 6.dp, bottom = 6.dp, end = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(title, fontSize = 15.sp)
                Text(
                    stringResource(mode.summaryId),
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.onSurfaceVariant,
                )
            }
            RadioButton(selected = selected, onClick = null)
        }
    }
}

@Composable
internal fun Toggle(label: String, value: Boolean, change: (Boolean) -> Unit) {
    Row(
        Modifier.fillMaxWidth()
            .toggleable(value, role = Role.Switch, onValueChange = change)
            .heightIn(min = 48.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(label, Modifier.weight(1f), fontSize = 15.sp)
        Switch(checked = value, onCheckedChange = null)
    }
}

@Composable
private fun Setting(title: String, help: String, content: @Composable () -> Unit) {
    var expanded by remember { mutableStateOf(false) }
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.weight(1f)) { content() }
        ToolIcon(
            Glyph.Help,
            label =
                if (expanded) stringResource(R.string.hide_help, title)
                else stringResource(R.string.show_help, title),
        ) {
            expanded = !expanded
        }
    }
    if (expanded) Text(help, fontSize = 14.sp, color = colors.onSurfaceVariant)
}

@Composable
fun Section(title: String, content: @Composable ColumnScope.() -> Unit) {
    Surface(Modifier.fillMaxWidth(), shape = MaterialTheme.shapes.large, color = colors.surface) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(title, fontWeight = FontWeight.Bold, fontSize = 17.sp)
            content()
        }
    }
}
