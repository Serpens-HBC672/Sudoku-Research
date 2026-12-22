package io.github.serpenshbc672.sudoku

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.github.serpenshbc672.engine.BruteForceSolver

internal enum class SolverSettingsPage {
    Methods,
    Tdoku,
}

private val BruteForceSolver.titleId: Int
    get() = when (this) {
        BruteForceSolver.Backtracking -> R.string.solver_backtracking
        BruteForceSolver.Dlx -> R.string.solver_dlx
        BruteForceSolver.Tdoku -> R.string.solver_tdoku
    }

@Composable
internal fun SolverSettingsEntry(solver: BruteForceSolver, open: () -> Unit) {
    Surface(
        Modifier.fillMaxWidth(),
        shape = MaterialTheme.shapes.large,
        color = colors.surface,
    ) {
        Row(
            Modifier.fillMaxWidth().clickable(role = Role.Button, onClick = open)
                .heightIn(min = 48.dp).padding(horizontal = 14.dp, vertical = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f)) {
                Text(
                    stringResource(R.string.brute_force_settings),
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(
                    stringResource(solver.titleId),
                    color = colors.onSurfaceVariant,
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
            Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, contentDescription = null)
        }
    }
}

@Composable
internal fun SolverSettings(
    selected: BruteForceSolver,
    onSelect: (BruteForceSolver) -> Unit,
    goBack: () -> Unit,
    openTdokuDetails: () -> Unit,
) {
    var expanded by rememberSaveable { mutableStateOf<BruteForceSolver?>(null) }
    val title = stringResource(R.string.brute_force_settings)
    Column(
        Modifier.fillMaxWidth().semantics { paneTitle = title },
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        SettingsPageHeader(title, goBack)
        Surface(Modifier.fillMaxWidth(), shape = MaterialTheme.shapes.large, color = colors.surface) {
            Column(Modifier.selectableGroup().padding(horizontal = 14.dp)) {
                BruteForceSolver.entries.forEachIndexed { index, solver ->
                    if (index != 0) HorizontalDivider(color = colors.outlineVariant)
                    val name = stringResource(solver.titleId)
                    val active = solver == selected
                    val special = solver == BruteForceSolver.Tdoku
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Row(
                            Modifier.weight(1f)
                                .selectable(
                                    active,
                                    role = Role.RadioButton,
                                    onClick = { onSelect(solver) },
                                )
                                .heightIn(min = 56.dp).padding(end = 14.dp, top = 6.dp, bottom = 6.dp),
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(name, Modifier.weight(1f), style = MaterialTheme.typography.bodyLarge)
                            val ink = if (active) colors.primary else colors.outline
                            Canvas(Modifier.size(22.dp)) {
                                val width = if (active) 4.dp.toPx() else 1.5.dp.toPx()
                                drawCircle(
                                    ink,
                                    radius = (size.minDimension - width) / 2,
                                    style = Stroke(width),
                                )
                            }
                        }
                        ToolIcon(
                            if (special) Glyph.Details else Glyph.Help,
                            label = stringResource(
                                if (expanded == solver) R.string.hide_help else R.string.show_help,
                                name,
                            ),
                        ) {
                            if (special) openTdokuDetails()
                            else expanded = if (expanded == solver) null else solver
                        }
                    }
                    if (expanded == solver && !special) {
                        val detail =
                            if (solver == BruteForceSolver.Dlx) R.string.solver_dlx_details
                            else R.string.solver_backtracking_details
                        Text(
                            stringResource(detail),
                            Modifier.padding(end = 8.dp, bottom = 12.dp),
                            style = MaterialTheme.typography.bodyMedium,
                            color = colors.onSurfaceVariant,
                        )
                    }
                }
            }
        }
        Text(
            stringResource(R.string.solver_usage),
            Modifier.padding(horizontal = 14.dp),
            style = MaterialTheme.typography.bodyMedium,
            color = colors.onSurfaceVariant,
        )
    }
}

@Composable
internal fun TdokuSettingsDetails(goBack: () -> Unit) {
    val title = stringResource(R.string.tdoku_details_title)
    val uriHandler = LocalUriHandler.current
    val resources = LocalContext.current.resources
    var showLicense by rememberSaveable { mutableStateOf(false) }
    val repository = "https://github.com/t-dillon/tdoku"
    val revision = "$repository/blob/af426180dc53aef89b82868e7b3fdfcf42165654"
    Column(
        Modifier.fillMaxWidth().semantics { paneTitle = title },
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        SettingsPageHeader(title, goBack)
        Section(stringResource(R.string.tdoku_algorithm_title)) {
            Text(stringResource(R.string.tdoku_algorithm_details), style = MaterialTheme.typography.bodyLarge)
        }
        Section(stringResource(R.string.tdoku_simd_title)) {
            Text(stringResource(R.string.tdoku_simd_details), style = MaterialTheme.typography.bodyLarge)
        }
        Section(stringResource(R.string.tdoku_source_title)) {
            Text(stringResource(R.string.tdoku_source_details), style = MaterialTheme.typography.bodyLarge)
            for ((label, uri) in listOf(
                R.string.tdoku_repository_link to repository,
                R.string.tdoku_source_link to "$revision/src/solver_dpll_triad_simd.cc",
                R.string.tdoku_license_link to "$revision/LICENSE",
            )) {
                TextButton(
                    onClick = { uriHandler.openUri(uri) },
                    modifier = Modifier.heightIn(min = 48.dp),
                ) {
                    Text(stringResource(label))
                }
            }
            TextButton(
                onClick = { showLicense = !showLicense },
                modifier = Modifier.heightIn(min = 48.dp),
            ) {
                Text(stringResource(
                    if (showLicense) R.string.tdoku_hide_license else R.string.tdoku_show_license
                ))
            }
            if (showLicense) {
                val license = remember(resources) {
                    resources.openRawResource(R.raw.tdoku_license).bufferedReader().use { it.readText() }
                }
                Text(license, style = MaterialTheme.typography.bodyMedium)
            }
        }
    }
}

@Composable
internal fun SettingsPageHeader(title: String, goBack: () -> Unit) {
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        IconButton(onClick = goBack, modifier = Modifier.size(48.dp)) {
            Icon(
                Icons.AutoMirrored.Filled.ArrowBack,
                contentDescription = stringResource(R.string.settings_back),
            )
        }
        Text(
            title,
            Modifier.weight(1f).padding(end = 8.dp).semantics { heading() },
            style = MaterialTheme.typography.titleLarge,
        )
    }
}
