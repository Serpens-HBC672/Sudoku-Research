package io.github.serpenshbc672.sudoku

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import kotlin.test.assertEquals
import kotlin.test.assertSame
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34], qualifiers = "zh-rCN-w320dp-h640dp-xhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class LanguageNavigationTest {
    @get:Rule val ui = createAndroidComposeRule<MainActivity>()

    @Test
    fun titleBackAndAndroidBackBothReturnToSettings() = verifyLanguagePage("zh")

    @Test
    @Config(qualifiers = "en-w320dp-h640dp-xhdpi")
    fun englishLanguagePage() = verifyLanguagePage("en")

    @Test
    @Config(qualifiers = "fr-w320dp-h640dp-xhdpi")
    fun frenchLanguagePage() = verifyLanguagePage("fr")

    @Test
    @Config(qualifiers = "ja-w320dp-h640dp-xhdpi")
    fun japaneseLanguagePage() = verifyLanguagePage("ja")

    @Test
    fun changingLanguagesKeepsTheWindowAndCurrentPage() {
        val activity = ui.activity
        val window = activity.window
        ui.waitUntil(10_000) { ui.onAllNodes(hasText("设置")).fetchSemanticsNodes().isNotEmpty() }
        ui.onNodeWithText("设置").performClick()
        ui.onNodeWithText("语言").performScrollTo().performClick()
        for ((choice, title) in listOf(
            "English" to "Language",
            "Français" to "Langue",
            "日本語" to "言語",
            "简体中文" to "语言",
            "跟随系统语言" to "语言",
        )) {
            ui.onNodeWithText(choice).performScrollTo().performClick()
            ui.onNodeWithText(title).assertExists()
            ui.onNodeWithText(choice).assertIsSelected()
            assertSame(activity, ui.activity)
            assertSame(window, ui.activity.window)
        }
        assertEquals(LanguageOption.System, AppLanguage.selected(activity))
    }

    private fun verifyLanguagePage(language: String) {
        assertEquals(language, ui.activity.resources.configuration.locales[0].language)
        val languageName = ui.activity.getString(R.string.settings_language)
        val backName = ui.activity.getString(R.string.settings_back)
        val settingsName = ui.activity.getString(R.string.settings)
        val appearanceName = ui.activity.getString(R.string.appearance)
        ui.waitUntil(10_000) { ui.onAllNodes(hasText(settingsName)).fetchSemanticsNodes().isNotEmpty() }
        ui.onNodeWithText(settingsName).performClick()
        ui.onNodeWithText(languageName).performScrollTo().performClick()
        ui.onNodeWithText("Français").assertIsDisplayed()
        ui.onNodeWithContentDescription(backName).performClick()
        ui.onNodeWithText(appearanceName).assertIsDisplayed()

        ui.onNodeWithText(languageName).performScrollTo().performClick()
        ui.onNodeWithText("日本語").assertIsDisplayed()
        ui.onNodeWithText(ui.activity.getString(R.string.language_layout_note))
            .performScrollTo().assertIsDisplayed()
        val activity = ui.activity
        ui.runOnIdle { activity.onBackPressedDispatcher.onBackPressed() }
        ui.onNodeWithText(appearanceName).assertIsDisplayed()
    }
}
