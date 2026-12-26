package io.github.serpenshbc672.sudoku

import android.app.Application
import android.content.res.Configuration
import androidx.test.core.app.ApplicationProvider
import io.github.serpenshbc672.engine.NativeEngine
import io.github.serpenshbc672.engine.LinkKind
import io.github.serpenshbc672.engine.Position
import java.util.Locale
import kotlin.test.assertEquals
import kotlin.test.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34], qualifiers = "zh-rCN")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class ReasoningTest {
    @Test
    fun lineFindingsRetainTheirEvidenceAcrossJniAndRendering() {
        // Benchmark 11 contains all four, including a column-oriented swordfish.
        val board =
            NativeEngine.load(
                "340000000050090000000300926000102730030079000704000010420900560005087000000004090"
            )
        val keys = listOf("xWing", "swordfish", "skyscraper", "twoStringKite")
        val steps = NativeEngine.hints(board, keys)
        val r = ApplicationProvider.getApplicationContext<Application>().resources
        assertEquals(keys, steps.map { it.finding.technique })
        val cues = listOf("第2行、第8行", "第3列、第5列、第6列", "第2行第9列和第8行第9列", "第4行第9列和第2行第4列")
        for ((i, step) in steps.withIndex()) {
            val finding = step.finding
            assertTrue(cues[i] in r.explain(finding), r.explain(finding))
            val layers = Highlights(finding, board)
            for (cell in finding.pattern) assertTrue(layers.keep[cell] and (1 shl (finding.digits.single() - 1)) != 0)
            assertTrue("\n\n" in r.explain(finding))
            if (i >= 2) {
                val path = finding.proof!!.paths.single()
                assertEquals(listOf(LinkKind.Strong, LinkKind.Weak, LinkKind.Strong), path.links)
                assertEquals(listOf(2, 0, 1, 3).map { finding.pattern[it] }, path.nodes.map { it.cells.single() })
                assertTrue("第" in r.linkDescription(path.nodes[0], path.links[0], path.nodes[1]))
            }
            for ((cell, digit) in finding.eliminations) {
                assertTrue(r.coordinate(cell) in r.action(finding))
                assertTrue(layers.remove[cell] and (1 shl (digit - 1)) != 0)
                assertEquals(0, step.after.masks[cell] and (1 shl (digit - 1)))
            }
        }
    }

    @Test
    fun studioHintsKeepTheirEvidenceAndLocalizeInEveryLanguage() {
        // Sudoku Studio candidate snapshots, including the swapped XZ and restored Qiu cases.
        val cases = listOf(
            "extendedSubsetPrinciple" to
                "009000706050178000000030000008500000000000940230940010005000020000017000003000090",
            "uniqueMatrix" to
                "501309680000600090006005370040290067792186453683704029369017200210060705850430916",
            "braidAnalysisLite" to
                "+9+8+4+3...61.+5+791..+48.+128...+97+1+93.8.+62+57+25+1+6+94+83+46+8.3.7+1+95+3+1+6.89+7.8+7+6.93+1+5.24+9..+1+8+3+6:516",
            "fatRing" to
                ".7.+9+8534.8+9.+2..+5+71+5+3.7.18.9..38+927+542+49+5....+8+75+8+4+162+9+3.+85+629..+7...1.+8+9.59..+35..8.:425 633 171 681 283 483 293 493 693 197",
            "fatRing" to
                "5....3..66.+3...2.8...16.37......6....97.4.68...+68......38.72.+6.4+65...+7.27..6..+8.3:112 212 412 213 414 914 915 524 526 428 545 147 148 448 548 948 549 151 554 565 566 167 168 468 568 968 569 179 579 185 985 596",
            "tripletOddagon" to
                "0000000010000023400+46013502000+470035000089400004500000012600050403100620650000100:511 711 811 911 712 812 912 915 616 716 816 721 821 921 925 665 668 779 879 979 794 894 994 799 899 999",
            "brokenLoop" to
                "..5+9+74..3..4..579.73+9..+8.45+4.+6.+5+31.+9..+1.49+3..39+8.6145..1+75.28.+4.42.+86...8.3+4.+7...:212 218 618 621 124 224 125 229 629 234 744 258 259 297 697 198",
            "qiuDeadlyPattern" to
                "5....4+762..+4...5+9.....6.41.2.+7.5..34..6+48+32+7.43..7...9.72.9..+4...1.+4....84.3.+6..7:321 126 331 942 144 677 379 879 687 588 389 889",
            "reverseBug" to
                ".+7..4.+69.5+4+67+9.1...+8+91.6..48+2+4+519+367+93+74+6...1+6+15..7+4.+9.+986...4.7+6..8+49..+45.+9....6:816 828 329 538 577 579 283",
        )
        val app = ApplicationProvider.getApplicationContext<Application>()
        val locales = LanguageOption.entries.mapNotNull { it.tag }.map { tag ->
            val config = Configuration(app.resources.configuration)
            config.setLocale(Locale.forLanguageTag(tag))
            app.createConfigurationContext(config).resources
        }
        assertEquals(4, locales.map { it.getString(R.string.language_layout_note) }.distinct().size)
        for ((key, snapshot) in cases) {
            val grid = snapshot.substringBefore(':')
            val givens = grid.replace(Regex("[+][1-9]"), "0").replace('.', '0')
            val current = grid.replace("+", "").replace('.', '0')
            val exclusions = MutableList(81) { 0 }
            for (drc in snapshot.substringAfter(':', "").split(" ").filter(String::isNotEmpty)) {
                val cell = (drc[1].digitToInt() - 1) * 9 + drc[2].digitToInt() - 1
                exclusions[cell] = exclusions[cell] or (1 shl (drc[0].digitToInt() - 1))
            }
            val board = NativeEngine.restore(Position(givens, current, exclusions))
            val hint = NativeEngine.hints(board, listOf(key)).single()
            val f = hint.finding
            assertEquals(key, f.technique)
            assertTrue(f.proof!!.groups.isNotEmpty())
            val layers = Highlights(f, board)
            for ((cell, digit) in f.eliminations) {
                val mask = 1 shl (digit - 1)
                assertTrue(layers.remove[cell] and mask != 0)
                assertEquals(0, hint.after.masks[cell] and mask)
            }
            val guides = locales.map { r ->
                val guide = r.explain(f)
                assertTrue(guide.isNotBlank() && guide != r.action(f) && '%' !in guide, key)
                guide
            }
            assertEquals(4, guides.distinct().size, key)
        }
    }
}
