package io.github.serpenshbc672.sudoku

import android.app.Activity
import android.app.LocaleManager
import android.content.Context
import android.content.res.Configuration
import android.os.Build
import android.os.LocaleList
import androidx.core.content.edit
import java.util.Locale

internal enum class LanguageOption(val tag: String?, val nativeName: String?) {
    System(null, null),
    SimplifiedChinese("zh-CN", "简体中文"),
    English("en", "English"),
    Japanese("ja", "日本語"),
    French("fr", "Français"),
    ;

    companion object {
        fun fromTag(tag: String?): LanguageOption =
            entries.firstOrNull { it.tag == tag } ?: System
    }
}

internal object AppLanguage {
    private const val preferencesName = "sudoku_language"
    private const val preferenceKey = "language_tag"

    private fun preferences(context: Context) =
        context.getSharedPreferences(preferencesName, Context.MODE_PRIVATE)

    fun selected(context: Context): LanguageOption =
        if (Build.VERSION.SDK_INT >= 33) {
            val locales = context.getSystemService(LocaleManager::class.java)?.applicationLocales
            supported(locales?.get(0))
        } else {
            LanguageOption.fromTag(preferences(context).getString(preferenceKey, null))
        }

    fun select(activity: Activity, language: LanguageOption) {
        if (language == selected(activity)) return
        if (Build.VERSION.SDK_INT >= 33) {
            // The platform owns persistence and dispatches the locale configuration change.
            val manager = checkNotNull(activity.getSystemService(LocaleManager::class.java))
            manager.applicationLocales =
                language.tag?.let { LocaleList.forLanguageTags(it) } ?: LocaleList.getEmptyLocaleList()
        } else {
            preferences(activity).edit { putString(preferenceKey, language.tag) }
        }
    }

    fun effectiveTag(selection: LanguageOption, systemLocale: Locale?): String =
        selection.tag ?: supported(systemLocale).tag ?: checkNotNull(LanguageOption.SimplifiedChinese.tag)

    private fun supported(locale: Locale?): LanguageOption =
        when (locale?.language) {
            "zh" -> LanguageOption.SimplifiedChinese
            "en" -> LanguageOption.English
            "ja" -> LanguageOption.Japanese
            "fr" -> LanguageOption.French
            else -> LanguageOption.System
        }

    fun forActivity(base: Context, language: LanguageOption = selected(base)): Context {
        val current = base.resources.configuration.locales
        val deviceLocales =
            if (Build.VERSION.SDK_INT >= 33)
                base.getSystemService(LocaleManager::class.java)?.systemLocales ?: current
            else current
        val locale = Locale.forLanguageTag(effectiveTag(language, deviceLocales[0]))
        if (current.size() == 1 && current[0] == locale) return base
        // Use one locale so an unsupported system language falls back to Chinese, not a secondary locale.
        // An otherwise empty override lets Android continue managing size, theme and font scale.
        val override = Configuration().apply { setLocales(LocaleList(locale)) }
        return base.createConfigurationContext(override)
    }
}
