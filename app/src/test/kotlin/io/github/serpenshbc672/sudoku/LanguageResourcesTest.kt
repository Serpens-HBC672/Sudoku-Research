package io.github.serpenshbc672.sudoku

import java.io.File
import java.util.Locale
import javax.xml.parsers.DocumentBuilderFactory
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertTrue
import org.junit.Test
import org.w3c.dom.Element

class LanguageResourcesTest {
    @Test
    fun everyLocaleCoversAllResourceKeysAndFormatTokens() {
        val root = assertNotNull(
            listOf(File("src/main/res"), File("app/src/main/res")).firstOrNull { it.isDirectory },
        )
        val source = strings(root.resolve("values"))
        assertTrue(source.size > 400)
        for (language in listOf("en", "ja", "fr")) {
            val translation = strings(root.resolve("values-$language"))
            assertEquals(source.keys, translation.keys, "$language resource names")
            for ((name, base) in source) {
                val text = translation.getValue(name)
                assertTrue(text.isNotBlank(), "$language:$name must not be empty")
                assertEquals(tokens(base), tokens(text), "$language:$name format tokens")
            }
        }
    }

    @Test
    fun followsSupportedLocalesAndFallsBackToSimplifiedChinese() {
        assertEquals("en", AppLanguage.effectiveTag(LanguageOption.System, Locale.UK))
        assertEquals("fr", AppLanguage.effectiveTag(LanguageOption.System, Locale.CANADA_FRENCH))
        assertEquals("ja", AppLanguage.effectiveTag(LanguageOption.System, Locale.JAPAN))
        assertEquals("zh-CN", AppLanguage.effectiveTag(LanguageOption.System, Locale.TAIWAN))
        assertEquals("zh-CN", AppLanguage.effectiveTag(LanguageOption.System, Locale.GERMANY))
        assertEquals("zh-CN", AppLanguage.effectiveTag(LanguageOption.System, null))
    }

    @Test
    fun overridesSystemWithEveryExplicitChoiceAndDefaultsUnknownTagsToSystem() {
        for (option in LanguageOption.entries.filter { it.tag != null }) {
            assertEquals(option, LanguageOption.fromTag(option.tag))
            assertEquals(option.tag, AppLanguage.effectiveTag(option, Locale.GERMAN))
        }
        assertEquals(LanguageOption.System, LanguageOption.fromTag(null))
        assertEquals(LanguageOption.System, LanguageOption.fromTag("invalid-tag"))
    }

    private fun strings(directory: File): Map<String, String> = buildMap {
        val files = assertNotNull(directory.listFiles { file -> file.extension == "xml" })
        for (file in files) {
            val document = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(file)
            val plurals = document.getElementsByTagName("plurals")
            for (i in 0 until plurals.length) {
                val element = plurals.item(i) as Element
                val key = "plurals/" + element.getAttribute("name")
                val items = element.getElementsByTagName("item")
                val translations = (0 until items.length).associate { index ->
                    val item = items.item(index) as Element
                    item.getAttribute("quantity") to item.textContent
                }
                val other = translations.getValue("other")
                if (directory.name in setOf("values-en", "values-fr")) {
                    assertTrue("one" in translations, "$directory:$key needs a singular")
                }
                for ((quantity, text) in translations) {
                    assertTrue(text.isNotBlank())
                    assertEquals(tokens(other), tokens(text), "$directory:$key/$quantity")
                }
                check(put(key, other) == null) { "Duplicate $key in $directory" }
            }
            val strings = document.getElementsByTagName("string")
            for (i in 0 until strings.length) {
                val element = strings.item(i) as Element
                if (element.getAttribute("translatable") == "false") continue
                val name = element.getAttribute("name")
                check(put(name, element.textContent) == null) { "Duplicate string $name in $directory" }
            }
        }
    }

    private fun tokens(text: String): List<String> =
        Regex("%(?:\\d+\\$[-+0# ,(]*\\d*(?:\\.\\d+)?[a-zA-Z]|[%n])")
            .findAll(text).map { it.value }.sorted().toList()
}
