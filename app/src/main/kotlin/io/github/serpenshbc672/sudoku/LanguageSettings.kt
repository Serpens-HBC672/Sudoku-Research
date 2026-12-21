package io.github.serpenshbc672.sudoku

/*
 * UI draft for the app-language implementation.
 *
 * Use the Settings.kt entry below Appearance to open a sibling of the solver settings page.
 * Route both the header and Android Back to the settings landing page.
 * Add the settings_language resource and share SettingsPageHeader from SolverSettings.kt.
 * Pass only supported locales, with names shown in their own language (e.g. 简体中文, English,
 * 日本語, Français). Resolve the current option and apply/persist changes in the locale layer.
 *
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

internal data class LanguageOption(val tag: String, val nativeName: String)

@Composable
internal fun LanguageSettingsEntry(currentLanguage: LanguageOption, open: () -> Unit) {
    Surface(Modifier.fillMaxWidth(), shape = MaterialTheme.shapes.large, color = colors.surface) {
        Row(
            Modifier.fillMaxWidth().clickable(role = Role.Button, onClick = open)
                .heightIn(min = 48.dp).padding(horizontal = 14.dp, vertical = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f)) {
                Text(stringResource(R.string.settings_language), style = MaterialTheme.typography.titleMedium)
                Text(
                    currentLanguage.nativeName,
                    color = colors.onSurfaceVariant,
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
            Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, contentDescription = null)
        }
    }
}

@Composable
internal fun LanguageSettings(
    options: List<LanguageOption>,
    currentLanguage: LanguageOption,
    onSelect: (LanguageOption) -> Unit,
    goBack: () -> Unit,
) {
    val title = stringResource(R.string.settings_language)
    Column(
        Modifier.fillMaxWidth().semantics { paneTitle = title },
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        SettingsPageHeader(title, goBack)
        Surface(Modifier.fillMaxWidth(), shape = MaterialTheme.shapes.large, color = colors.surface) {
            Column(Modifier.selectableGroup().padding(horizontal = 14.dp)) {
                options.forEachIndexed { index, language ->
                    if (index > 0) HorizontalDivider(color = colors.outlineVariant)
                    val selected = language.tag == currentLanguage.tag
                    Row(
                        Modifier.fillMaxWidth()
                            .selectable(selected, role = Role.RadioButton, onClick = { onSelect(language) })
                            .heightIn(min = 56.dp).padding(vertical = 6.dp),
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(language.nativeName, Modifier.weight(1f), style = MaterialTheme.typography.bodyLarge)
                        RadioButton(selected = selected, onClick = null)
                    }
                }
            }
        }
    }
}
 */
