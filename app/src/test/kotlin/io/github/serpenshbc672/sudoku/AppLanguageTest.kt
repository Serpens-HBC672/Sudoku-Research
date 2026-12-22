package io.github.serpenshbc672.sudoku

import android.app.Activity
import android.app.LocaleManager
import android.content.Context
import android.os.LocaleList
import androidx.test.core.app.ApplicationProvider
import kotlin.test.assertEquals
import kotlin.test.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
class AppLanguageTest {
    @Test
    @Config(sdk = [24], qualifiers = "en-rUS")
    fun legacyChoicePersistsAcrossContextsAndCanReturnToSystem() {
        val app = ApplicationProvider.getApplicationContext<Context>()
        val activity = Robolectric.buildActivity(Activity::class.java).setup().get()
        assertEquals(LanguageOption.System, AppLanguage.selected(app))
        AppLanguage.select(activity, LanguageOption.Japanese)
        assertEquals(LanguageOption.Japanese, AppLanguage.selected(app))
        assertEquals("ja", AppLanguage.forActivity(app).resources.configuration.locales[0].language)
        AppLanguage.select(activity, LanguageOption.System)
        assertEquals(LanguageOption.System, AppLanguage.selected(app))
        assertEquals("en", AppLanguage.forActivity(app).resources.configuration.locales[0].language)
    }

    @Test
    @Config(sdk = [34], qualifiers = "en-rUS")
    fun modernChoiceUsesTheAndroidApplicationLocaleAndCanBeCleared() {
        val app = ApplicationProvider.getApplicationContext<Context>()
        val activity = Robolectric.buildActivity(Activity::class.java).setup().get()
        val manager = checkNotNull(activity.getSystemService(LocaleManager::class.java))
        AppLanguage.select(activity, LanguageOption.French)
        assertEquals(LocaleList.forLanguageTags("fr"), manager.applicationLocales)
        assertEquals(LanguageOption.French, AppLanguage.selected(activity))
        assertEquals("fr", AppLanguage.forActivity(activity).resources.configuration.locales[0].language)
        AppLanguage.select(activity, LanguageOption.System)
        assertTrue(manager.applicationLocales.isEmpty)
    }
}
