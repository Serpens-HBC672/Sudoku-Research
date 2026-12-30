package io.github.serpenshbc672.sudoku

import android.app.Activity
import android.app.LocaleManager
import android.content.Context
import android.content.res.Configuration
import android.os.LocaleList
import android.os.Looper
import androidx.test.core.app.ApplicationProvider
import java.util.Locale
import kotlin.test.assertEquals
import kotlin.test.assertSame
import kotlin.test.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
class AppLanguageTest {
    @Test
    @Config(sdk = [24], qualifiers = "en-rUS")
    fun legacyChoicePersistsAcrossContextsAndCanReturnToSystem() {
        val app = ApplicationProvider.getApplicationContext<Context>()
        val controller = Robolectric.buildActivity(Activity::class.java).setup()
        val activity = controller.get()
        assertEquals(LanguageOption.System, AppLanguage.selected(app))
        AppLanguage.select(activity, LanguageOption.Japanese)
        shadowOf(Looper.getMainLooper()).idle()
        assertSame(activity, controller.get())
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

    @Test
    @Config(sdk = [34])
    fun stepAndSubsetCountsUseTheSelectedLanguage() {
        val app = ApplicationProvider.getApplicationContext<Context>()
        for (tag in listOf("zh-CN", "en", "fr", "ja")) {
            val config = Configuration().apply { setLocale(Locale.forLanguageTag(tag)) }
            val res = app.createConfigurationContext(config).resources
            for (n in 0..2) {
                val progress = res.getQuantityString(R.plurals.guide_partial, n, n)
                val scored = res.getQuantityString(R.plurals.rating_hodoku_partial, n, 50, n, 3)
                assertTrue("$n" in progress && "$n" in scored)
                if (tag == "en") {
                    val steps = if (n == 1) "step" else "steps"
                    assertTrue("$n $steps." in progress && "$n $steps scored" in scored)
                }
                if (tag == "fr") {
                    val steps = if (n < 2) "étape" else "étapes"
                    assertTrue("$n $steps," in progress && "$n $steps " in scored)
                }
                if (n == 0) continue
                val subset = res.getQuantityString(
                    R.plurals.guide_almost_subset, n, "A", "B", "D", n + 1, n,
                )
                assertTrue("$n" in subset)
                val cells = if (n == 1) "cell that" else "cells that"
                if (tag == "en") assertTrue("$n $cells" in subset)
                val cases = if (n == 1) "case dont" else "cases dont"
                if (tag == "fr") assertTrue("$n $cases" in subset)
            }
        }
    }
}
