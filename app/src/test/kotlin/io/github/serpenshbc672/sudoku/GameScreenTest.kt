package io.github.serpenshbc672.sudoku

import android.content.ClipboardManager
import android.graphics.Bitmap
import android.graphics.Canvas
import android.os.Looper
import android.view.InputDevice
import android.view.KeyCharacterMap
import android.view.KeyEvent
import androidx.activity.compose.setContent
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.*
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.unit.dp
import androidx.lifecycle.ViewModelProvider
import io.github.serpenshbc672.engine.Fact
import io.github.serpenshbc672.engine.Finding
import io.github.serpenshbc672.engine.LinkKind
import io.github.serpenshbc672.engine.NativeEngine
import io.github.serpenshbc672.engine.Proof
import io.github.serpenshbc672.engine.ProofBranch
import io.github.serpenshbc672.engine.ProofGroup
import io.github.serpenshbc672.engine.ProofNode
import io.github.serpenshbc672.engine.ProofPath
import io.github.serpenshbc672.engine.ProofRole
import java.time.Duration
import kotlin.math.abs
import kotlin.test.assertEquals
import kotlin.test.assertNotEquals
import kotlin.test.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34], qualifiers = "zh-rCN-w390dp-h850dp-xhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class GameScreenTest {
    @get:Rule(order = 0)
    val freshSession: org.junit.rules.ExternalResource =
        object : org.junit.rules.ExternalResource() {
            override fun before() {
                val app =
                    androidx.test.core.app.ApplicationProvider.getApplicationContext<
                        android.app.Application
                    >()
                app.getSharedPreferences("sudoku", android.content.Context.MODE_PRIVATE)
                    .edit()
                    .clear()
                    .commit()
            }
        }

    @get:Rule(order = 1) val ui = createAndroidComposeRule<MainActivity>()

    private fun waitFor(matcher: SemanticsMatcher, timeoutMs: Long = 10_000) {
        ui.waitUntil(timeoutMs) { ui.onAllNodes(matcher).fetchSemanticsNodes().isNotEmpty() }
    }

    private fun press(text: String) {
        waitFor(hasText(text) and isEnabled())
        ui.onNodeWithText(text).performScrollTo().performClick()
    }

    private fun pickTechnique(id: Int) {
        val label = ui.activity.getString(id)
        waitFor(hasText(label) and isEnabled())
        // The option is nested inside both the message scroll and the page scroll.
        ui.onNodeWithText(label).performSemanticsAction(androidx.compose.ui.semantics.SemanticsActions.OnClick)
    }

    private fun generateFromLobby() {
        press("生成新题")
        waitFor(hasText("开始挑战") and isEnabled())
    }

    private fun icon(label: String) {
        waitFor(hasContentDescription(label) and isEnabled())
        ui.onNodeWithContentDescription(label).performScrollTo().performClick()
    }

    @Test
    fun layoutNoteAppearsOnlyOnLanguagePage() {
        press("设置")
        val note = ui.activity.getString(R.string.language_layout_note)
        ui.onNodeWithText(note).assertDoesNotExist()
        press(ui.activity.getString(R.string.settings_language))
        ui.onNodeWithText(note).performScrollTo().assertIsDisplayed()
        for (option in LanguageOption.entries) {
            val name = option.nativeName ?: ui.activity.getString(R.string.language_follow_system)
            ui.onNodeWithText(name).assertHasClickAction()
        }
    }

    @Test
    @Config(qualifiers = "zh-rCN-w390dp-h850dp-night-xhdpi")
    fun appearancePersistsUntilAnotherChoiceEvenOnKeyReset() {
        press("设置")
        ui.onNodeWithText("跟随系统").assertIsSelected()
        press("浅色")
        ui.onNodeWithText("下次启动也用此外观").assertDoesNotExist()
        val app = ui.activity.application
        // New ViewModel reads persisted data, unlike a configuration change.
        fun restored() =
            ui.runOnIdle {
                val store = androidx.lifecycle.ViewModelStore()
                try {
                    androidx.lifecycle
                        .ViewModelProvider(
                            store,
                            androidx.lifecycle.ViewModelProvider.AndroidViewModelFactory(app),
                        )[GameViewModel::class.java]
                        .theme
                } finally {
                    store.clear()
                }
            }
        kotlin.test.assertEquals(ThemeChoice.Light, restored())
        kotlin.test.assertEquals(android.app.UiModeManager.MODE_NIGHT_NO, launchMode(restored()))
        press("键盘快捷键")
        ui.onNodeWithText("W").assertExists()
        ui.onAllNodesWithText("移除")[0].performScrollTo().performClick()
        press("恢复默认快捷键")
        ui.onNodeWithText("W").assertExists()
        ui.onNodeWithText("浅色").assertIsSelected()
        kotlin.test.assertEquals(ThemeChoice.Light, restored())
        press("深色")
        kotlin.test.assertEquals(ThemeChoice.Dark, restored())
        press("跟随系统")
        kotlin.test.assertEquals(ThemeChoice.System, restored())
    }

    @Test
    fun createChallengeHintAndUndo() {
        waitFor(hasText("做题"))
        press("自建")
        ui.onNodeWithContentDescription("第1行第1列 空格").performClick()
        press("4")
        waitFor(hasContentDescription("第1行第1列 数字 4"))
        icon("撤销")
        ui.onNodeWithContentDescription("第1行第1列 空格").assertExists()
        ui.onNode(hasSetTextAction())
            .performScrollTo()
            .performTextInput(
                "006000000080003600900100050000000420600700800000459000031000200000008007590000004"
            )
        press("字符串转为盘面")
        waitFor(hasContentDescription("第1行第3列 数字 6"))
        press("校验")
        waitFor(hasText("挑战这道自己出的题"), timeoutMs = 45_000)
        press("挑战这道自己出的题")
        ui.onNodeWithText("确定").performClick()
        waitFor(hasContentDescription("第1行第3列 已知数 6"))
        press("自动候选数")
        ui.onNodeWithContentDescription("第1行第3列 已知数 6").performClick()
        ui.onNodeWithContentDescription("第3行第5列 空格").assert(hasStateDescription("同数候选 6"))
        press("自动候选数")
        icon("笔记")
        ui.onNodeWithContentDescription("第1行第1列 空格").performScrollTo().performClick()
        press("3")
        waitFor(hasContentDescription("撤销") and isEnabled())
        ui.onNodeWithText("自动候选数").assertIsNotSelected()
        icon("撤销")
        icon("笔记")
        press("提示")
        waitFor(hasText("揭晓数字"))
        press("揭晓数字")
        ui.onNodeWithContentDescription("第8行第2列 数字 6").assertExists()
        icon("撤销")
        ui.onNodeWithContentDescription("第8行第2列 空格").assertExists()
        icon("前进")
        ui.onNodeWithContentDescription("第8行第2列 数字 6").assertExists()
        icon("重置")
        ui.onNodeWithText("确定").performClick()
        waitFor(hasContentDescription("第8行第2列 空格"))
        icon("撤销")
        ui.onNodeWithContentDescription("第8行第2列 数字 6").assertExists()
        press("查看答案")
        waitFor(hasContentDescription("第1行第1列 数字 3"))
        press("返回做题")
        ui.onNodeWithContentDescription("第1行第1列 空格").assertExists()
        press("设置")
        press("深色")
        ui.onNodeWithContentDescription("主题说明").assertDoesNotExist()
        ui.onNodeWithText("常规提示").assertIsSelected()
        press("高级技巧优先")
        ui.onNodeWithText("高级技巧优先").assertIsSelected()
        press("列出全部可用技巧")
        ui.onNodeWithText("高级技巧优先").assertIsNotSelected()
        icon("高级技巧优先说明")
        ui.onNodeWithText("列出全部可用技巧").assertIsSelected()
        icon("收起高级技巧优先说明")
        press("列出全部可用技巧")
        ui.onNodeWithText("列出全部可用技巧").assertIsSelected()
        press("常规提示")
        ui.onNodeWithText("列出全部可用技巧").assertIsNotSelected()
        icon("技巧顺序说明")
        ui.onNodeWithText("拖动右侧", substring = true).assertExists()
        val locked = ui.activity.getString(R.string.locked_candidate)
        ui.onNodeWithText(locked).assertDoesNotExist()
        press("调整顺序")
        ui.onNodeWithContentDescription("调整$locked").performClick()
        ui.onNode(hasSetTextAction()).performTextInput("2")
        ui.onNodeWithText("移动").performClick()
        ui.onNodeWithContentDescription("调整$locked").assert(hasStateDescription("第 2 位"))
        ui.onNodeWithText("完成").performClick()
        press("做题")
        ui.onNodeWithContentDescription("第8行第2列 数字 6").assertExists()
        icon("撤销")
        press("提示")
        waitFor(hasText("应用排除"))
        press("应用排除")
        icon("撤销")
        press("自动候选数")
        press("自动推理")
        ui.onNodeWithText("自动候选数").assertIsSelected().assertIsNotEnabled()
        press("暂停")
        press("继续")
        press("接手")
        ui.onNodeWithText("查看答案").assertExists()
    }

    @Test
    fun difficultyRatingUsesBruteForceSettingInEditorAndPlay() {
        // Golden Nugget (benchmark #22) needs more than one fallback step.
        val puzzle =
            "000000039000010005003005800008009006070020000100400000009008050020000600400700000"
        val game = ui.runOnIdle { ViewModelProvider(ui.activity)[GameViewModel::class.java] }
        val panel = SemanticsMatcher.keyIsDefined(SemanticsProperties.LiveRegion)
        waitFor(panel)
        val message = ui.onNode(panel).assertIsDisplayed()
        val shortBounds = message.getUnclippedBoundsInRoot()
        assertTrue(shortBounds.bottom - shortBounds.top < 120.dp)
        val bruteForce = ui.activity.getString(R.string.technique_brute_force)
        val toggle = hasText(bruteForce) and hasClickAction()
        press("设置")
        ui.onNode(toggle).performScrollTo().assertIsOn().performClick()
        press("自建")
        ui.onNode(hasSetTextAction()).performScrollTo().performTextInput(puzzle)
        press("字符串转为盘面")
        waitFor(hasText(ui.activity.getString(R.string.draft_imported)))
        press("校验")
        waitFor(hasText("无法评定完整难度", substring = true), timeoutMs = 45_000)

        press("设置")
        ui.onNode(toggle).performScrollTo().assertIsOff().performClick()
        press("自建")
        press("校验")
        waitFor(hasText("已完成整题评分", substring = true), timeoutMs = 45_000)
        val report = ui.runOnIdle { requireNotNull(game.feedback.report) }
        assertEquals(true, report.solved)
        assertEquals("bruteForce", report.hardest)
        assertEquals(2, report.bruteForceSteps)
        assertEquals(1200, report.peak)

        press("挑战这道自己出的题")
        ui.onNodeWithText("确定").performClick()
        press("测难度")
        waitFor(hasText(ui.activity.getString(R.string.guide_assessment)), timeoutMs = 45_000)
        assertEquals(report, ui.runOnIdle { game.feedback.report })
        assertEquals(puzzle, ui.runOnIdle { game.board?.grid })
        val reportBounds = message.getUnclippedBoundsInRoot()
        assertTrue(reportBounds.bottom - reportBounds.top > 152.dp)
    }

    @Test
    fun presetChangesAreAtomicAndTimerRemainsExplicit() {
        waitFor(hasText("做题"))
        ui.onAllNodes(hasContentDescription("空格", substring = true)).assertCountEquals(81)
        ui.onNodeWithText("继续上局").assertDoesNotExist()
        ui.onNodeWithText("选好难度后", substring = true).assertExists()
        ui.onNodeWithText("中等").assertIsSelected().performClick()
        ui.onNodeWithText("应用").assertDoesNotExist()
        ui.onNodeWithContentDescription("第5行第5列 空格").performClick().assertIsSelected()
        ui.onNodeWithText("提示").assertIsNotEnabled()
        ui.onNodeWithText("自动推理").assertIsNotEnabled()
        ui.onNodeWithText("查看答案").assertIsNotEnabled()
        ui.onNodeWithText("测难度").assertIsNotEnabled()
        ui.onNodeWithText("清除单格").assertDoesNotExist()
        ui.onNodeWithContentDescription("清除单格").assertIsNotEnabled()
        ui.onNodeWithText("1").assertIsNotEnabled()
        press("简单")
        ui.onNodeWithText("取消").performClick()
        ui.onAllNodes(hasContentDescription("空格", substring = true)).assertCountEquals(81)
        ui.onNodeWithText("开始挑战").assertIsNotEnabled()
        ui.onNodeWithText("生成新题").assertExists()
        generateFromLobby()
        val givens = ui.onAllNodes(hasContentDescription("已知数", substring = true))
        val count = givens.fetchSemanticsNodes().size
        kotlin.test.assertTrue(count in 30..80)
        press("自建")
        ui.onAllNodes(hasContentDescription("空格", substring = true)).assertCountEquals(81)
        press("做题")
        givens.assertCountEquals(count)
        press("困难")
        ui.onNodeWithText("取消").performClick()
        ui.onNodeWithText("中等").assertIsSelected()
        ui.onNodeWithText("开始挑战").assertExists()
        press("开始挑战")
        ui.onNodeWithText("开始挑战").assertDoesNotExist()
        press("生成新题")
        ui.onNodeWithText("取消").performClick()
        ui.onNodeWithText("中等").assertIsSelected()
        press("简单")
        ui.onNodeWithText("应用").performClick()
        waitFor(hasText("简单") and isSelected())
        ui.onNodeWithText("当前为简单 · 已知 41 格").assertExists()
        ui.onNodeWithText("开始挑战").assertExists()
    }

    @Test
    fun messageFlingStaysInsideUntilADragUsesThePage() {
        val page = ScrollState(0)
        val message = ScrollState(0)
        ui.runOnUiThread {
            ui.activity.setContent {
                Column(Modifier.fillMaxWidth().height(300.dp).verticalScroll(page)) {
                    Box(
                        Modifier.fillMaxWidth()
                            .height(150.dp)
                            .testTag("message")
                            .messageScroll(message)
                    ) {
                        Spacer(Modifier.height(370.dp))
                    }
                    Spacer(Modifier.height(600.dp))
                }
            }
        }
        ui.runOnIdle { message.dispatchRawDelta(message.maxValue - 145f) }
        fun flingMessage() = ui.onNodeWithTag("message").performTouchInput {
            swipe(center, center.copy(y = center.y - 90f), durationMillis = 60)
        }
        flingMessage()
        ui.runOnIdle {
            assertEquals(message.maxValue, message.value)
            assertEquals(0, page.value)
        }
        flingMessage()
        ui.runOnIdle { assertTrue(page.value > 90) }
    }

    @Test
    fun firstTapWorksAsSoonAsTheHintListHasSettledAtEitherEdge() {
        val page = ScrollState(0)
        val message = ScrollState(0)
        var picked = -1
        ui.runOnUiThread {
            ui.activity.setContent {
                Column(Modifier.fillMaxWidth().height(660.dp).verticalScroll(page)) {
                    Column(
                        Modifier.fillMaxWidth().height(520.dp).testTag("choices").messageScroll(message)
                    ) {
                        repeat(34) { index ->
                            Surface(
                                onClick = { picked = index },
                                modifier = Modifier.fillMaxWidth().height(48.dp).testTag("row$index"),
                            ) {}
                        }
                    }
                    Spacer(Modifier.height(500.dp))
                }
            }
        }
        for (direction in listOf(1, -1)) {
            val edge = ui.runOnIdle { if (direction == 1) message.maxValue else 0 }
            val target = if (direction == 1) 32 else 1
            ui.runOnIdle { message.dispatchRawDelta(edge - message.value - direction * 360f) }
            ui.mainClock.autoAdvance = false
            try {
                ui.onNodeWithTag("choices").performTouchInput {
                    swipe(center, center - Offset(0f, direction * 240f), durationMillis = 80)
                }
                // Sample before the unbounded fling would have stopped.
                ui.mainClock.advanceTimeBy(160)
                ui.onNodeWithTag("row$target").assertIsDisplayed().performTouchInput { click() }
            } finally {
                ui.mainClock.autoAdvance = true
            }
            ui.runOnIdle {
                assertEquals(edge, message.value)
                assertEquals(0, page.value)
                assertEquals(target, picked)
            }
        }
    }

    @Test
    fun framedCellsLeaveClearSpaceAroundAllEightOuterDigits() {
        val board = NativeEngine.load("0".repeat(81), draft = true)
        val proof = Proof(
            groups = listOf(
                ProofGroup(ProofRole.Base, cells = listOf(0, 19), houses = listOf(19)),
                ProofGroup(ProofRole.Cover, houses = listOf(2, 14)),
            ),
            branches = listOf(ProofBranch(Fact(35, 9), true, listOf(35), 2)),
        )
        val hint = Finding("xWing", Fact(37, 5), emptyList(), emptyList(), emptyList(), null, null, proof = proof)
        ui.runOnUiThread {
            ui.activity.setContent {
                MaterialTheme(colorScheme = day) {
                    Box(Modifier.width(360.dp).testTag("denseBoard")) {
                        BoardView(board, 40, hint, null, true, true) {}
                    }
                }
            }
        }
        val bounds = ui.onNodeWithTag("denseBoard").fetchSemanticsNode().boundsInRoot
        // At xhdpi each cell is 80 px wide. Sample the gap, not the antialiased stroke.
        assertEquals(720f, bounds.width)
        val pixels = Bitmap.createBitmap(720, 720, Bitmap.Config.ARGB_8888)
        ui.runOnIdle {
            val canvas = Canvas(pixels)
            canvas.translate(-bounds.left, -bounds.top)
            ui.activity.findViewById<android.view.View>(android.R.id.content).draw(canvas)
        }
        for (cell in listOf(0, 4, 14, 19, 35, 37, 40)) {
            fun pixel(x: Int, y: Int) = pixels.getPixel(cell % 9 * 80 + x, cell / 9 * 80 + y)
            val background = pixel(28, 28)
            for (edge in listOf(6, 73)) for (i in 10..69) {
                assertEquals(background, pixel(i, edge), "cell $cell at ($i, $edge)")
                assertEquals(background, pixel(edge, i), "cell $cell at ($edge, $i)")
            }
            for (digit in 1..9) {
                val center = candidateCenter(0, digit, 80f)
                val x = center.x.toInt()
                val y = center.y.toInt()
                assertTrue((-4..4).any { pixel(x + it, y) != background }, "cell $cell digit $digit")
            }
        }
    }

    @Test
    fun proofArrowsStayInsideBoardAndRerouteForOnePath() {
        val left = ProofNode(listOf(0), 1)
        val right = ProofNode(listOf(8), 1)
        val forward = ProofPath(listOf(left, right), listOf(LinkKind.Strong))
        val backward = ProofPath(listOf(right, left), listOf(LinkKind.Weak))
        val bounds = Rect(.06f, .06f, 8.94f, 8.94f)
        val grid = "0".repeat(81)
        val masks = IntArray(81)
        masks[0] = 1
        masks[8] = 1
        fun arrows(paths: List<ProofPath>) =
            layoutProof(paths, 1f, bounds, grid, masks, masks.toList()).arrows
        val focused = arrows(listOf(forward)).single()
        val combined = arrows(listOf(forward, backward))
        assertEquals(2, combined.size)
        assertNotEquals(focused.shaft.getBounds(), combined.first().shaft.getBounds())
        for (arrow in combined + focused) {
            for (path in listOf(arrow.shaft, arrow.head)) {
                val ink = path.getBounds()
                assertTrue(ink.left >= bounds.left && ink.top >= bounds.top)
                assertTrue(ink.right <= bounds.right && ink.bottom <= bounds.bottom)
            }
        }
    }

    @Test
    fun proofPortsAreLiveMembersEvenWhenTheMiddleCellIsFilled() {
        val grid = "080" + "0".repeat(78)
        val masks = IntArray(81) { 1 shl 4 }
        val left = ProofNode(listOf(18, 27), 5)
        val right = ProofNode(listOf(2, 0, 2), 5)
        val path = ProofPath(listOf(left, right), listOf(LinkKind.Strong))
        val reverse = ProofPath(listOf(right, left), listOf(LinkKind.Weak))
        val bounds = Rect(.06f, .06f, 8.94f, 8.94f)
        fun layout(paths: List<ProofPath>, legal: List<Int> = masks.toList()) =
            layoutProof(paths, 1f, bounds, grid, masks, legal)

        val result = layout(listOf(path, path, reverse))
        assertEquals(2, result.groups.size)
        assertEquals(2, result.arrows.size)
        val target = ProofNode(listOf(0, 2), 5)
        assertTrue(result.groups.getValue(target).connectors != null)
        assertTrue(result.groups.getValue(left).connectors == null)
        fun atMember(point: Offset, node: ProofNode) =
            node.cells.any {
                val distance = (point - candidateCenter(it, node.digit, 1f)).getDistance()
                abs(distance - GROUP_RADIUS) < .0001f
            }
        val forward = result.arrows.first()
        assertTrue(atMember(forward.tip, right))
        assertTrue(atMember(forward.start, left))
        assertTrue(atMember(result.arrows.last().start, right))
        assertTrue((forward.tip - candidateCenter(1, 5, 1f)).getDistance() > .75f)

        val legal = masks.toMutableList()
        legal[0] = 0
        val partial = layout(listOf(path), legal)
        assertEquals(setOf(left), partial.groups.keys)
        assertTrue((partial.arrows.single().tip - candidateCenter(2, 5, 1f)).getDistance() < .17f)
        legal[2] = 0
        assertTrue(layout(listOf(path), legal).arrows.isEmpty())
        masks[0] = 0
        masks[2] = 0
        assertTrue(layout(listOf(path)).arrows.isEmpty())
    }

    @Test
    fun proofGroupsRespectBystandersAndInvalidNodesBreakTheChain() {
        val bounds = Rect(.06f, .06f, 8.94f, 8.94f)
        val masks = IntArray(81)
        val grid = "0".repeat(81)
        val group = ProofNode(listOf(0, 2, 18), 5)
        val end = ProofNode(listOf(80), 5)
        for (cell in group.cells + end.cells) masks[cell] = 16
        val path = ProofPath(listOf(group, end), listOf(LinkKind.Weak))
        fun layout(p: ProofPath) = layoutProof(listOf(p), 1f, bounds, grid, masks, masks.toList())
        val clean = layout(path).groups.getValue(group)
        assertEquals(3, clean.hull.size)
        assertTrue(clean.connectors == null)
        masks[1] = 16
        assertTrue(layout(path).groups.getValue(group).connectors != null)
        val broken = ProofPath(
            listOf(group, ProofNode(listOf(81, -1, 40), 5), end),
            listOf(LinkKind.Strong, LinkKind.Weak),
        )
        assertTrue(layout(broken).arrows.isEmpty())
        masks[80] = 16 or 32
        val short = ProofPath(listOf(end, ProofNode(listOf(80), 6)), listOf(LinkKind.Strong))
        assertEquals(1, layout(short).arrows.size)
    }

    @Test
    fun realGroupAndAlsPathsKeepTheirVisibleLinks() {
        val board = NativeEngine.load(
            "006000000080003600900100050000000420600700800000459000031000200000008007590000004"
        )
        val bounds = Rect(.06f, .06f, 8.94f, 8.94f)
        for (key in listOf("groupedAic", "alsChain", "deathBlossom")) {
            val hint = NativeEngine.hints(board, listOf(key)).single().finding
            val paths = requireNotNull(hint.proof).paths
            val masks = board.masks.toIntArray()
            val layout = layoutProof(paths, 1f, bounds, board.grid, masks, board.masks)
            val members = paths.flatMap { it.nodes }.filter { it.cells.size > 1 }.toSet()
            assertTrue(members.isNotEmpty())
            assertEquals(members, layout.groups.keys, key)
            val links = paths.flatMap { it.nodes.zipWithNext().zip(it.links) }.distinct()
            assertEquals(links.size, layout.arrows.size, key)
            for (index in paths.indices) {
                val focus = paths.focusing(index)
                val focused = layoutProof(focus, 1f, bounds, board.grid, masks, board.masks)
                assertEquals(paths[index].nodes.filter { it.cells.size > 1 }.toSet(), focused.groups.keys)
            }
        }
    }

    @Test
    fun answerAndAutoKeepControlsAndSuspendTheChallengeClock() {
        generateFromLobby()
        val game = ui.runOnIdle { ViewModelProvider(ui.activity)[GameViewModel::class.java] }
        press("开始挑战")
        press("查看答案")
        waitFor(hasText("返回做题"))
        ui.onNodeWithText("测难度").assertIsNotEnabled()
        ui.runOnIdle { assertEquals(false, game.timing) }

        press("设置")
        press("做题")
        ui.onNodeWithText("返回做题").assertExists()
        press("返回做题")
        ui.runOnIdle { assertEquals(true, game.timing) }

        press("自动推理")
        press("暂停")
        ui.onNodeWithText("继续").assertIsEnabled()
        ui.onNodeWithText("查看答案").assertIsNotEnabled()
        ui.onNodeWithText("测难度").assertIsNotEnabled()
        ui.runOnIdle { assertEquals(false, game.timing) }

        press("接手")
        ui.onNodeWithText("查看答案").assertIsEnabled()
        ui.runOnIdle { assertEquals(true, game.timing) }
    }

    @Test
    fun draftCursorAndSelectionFollowArrowKeysWithoutEditingTheBoard() {
        press("自建")
        val field = ui.onNode(hasSetTextAction())
        val puzzle = "123456789\n456789123\n789123456"
        field.performScrollTo().performClick().performTextInput(puzzle)
        val game = ui.runOnIdle { ViewModelProvider(ui.activity)[GameViewModel::class.java] }
        val board = game.board
        fun selection(range: TextRange) {
            field.assertIsFocused()
            assertEquals(range, field.fetchSemanticsNode().config[SemanticsProperties.TextSelectionRange])
        }
        field.performTextInputSelection(TextRange(14))
        field.performKeyInput { pressKey(Key.DirectionUp) }
        selection(TextRange(4))
        field.performKeyInput { pressKey(Key.DirectionRight) }
        selection(TextRange(5))
        field.performKeyInput { pressKey(Key.DirectionDown) }
        selection(TextRange(15))
        field.performKeyInput {
            withKeyDown(Key.ShiftLeft) {
                pressKey(Key.DirectionLeft)
                pressKey(Key.DirectionLeft)
            }
        }
        selection(TextRange(15, 13))
        field.performTextInput("00")
        field.assertTextEquals(puzzle.replaceRange(13, 15, "00"))
        selection(TextRange(15))
        // A soft keyboard can send shifted DPAD events instead of setSelection.
        ui.runOnIdle {
            for (action in listOf(KeyEvent.ACTION_DOWN, KeyEvent.ACTION_UP)) {
                ui.activity.dispatchKeyEvent(
                    KeyEvent(
                        0L, 0L, action, KeyEvent.KEYCODE_DPAD_DOWN, 0, KeyEvent.META_SHIFT_ON,
                        KeyCharacterMap.VIRTUAL_KEYBOARD, 0, KeyEvent.FLAG_SOFT_KEYBOARD,
                        InputDevice.SOURCE_KEYBOARD,
                    )
                )
            }
        }
        selection(TextRange(15, 25))
        field.performTextInput("1".repeat(513))
        field.assertTextEquals(puzzle.replaceRange(13, 15, "00"))
        ui.runOnIdle { assertEquals(board, game.board) }
    }

    @Test
    fun editorTextSurvivesNavigationAndClearsIndependently() {
        press("自建")
        ui.onNodeWithText("在格子里填入", substring = true).assertExists()
        ui.onNodeWithText("清除单格").assertIsNotEnabled()
        ui.onNodeWithText("盘面转为字符串").assertIsNotEnabled()
        ui.onNode(hasSetTextAction()).performScrollTo().performClick().performTextInput("123")
        ui.onNode(hasSetTextAction()).assertIsFocused()
        ui.onNodeWithText("题面字符串").performTouchInput { click() }
        ui.onNode(hasSetTextAction()).assertIsNotFocused()
        press("校验")
        waitFor(hasText("盘面是空的", substring = true))
        press("做题")
        press("自建")
        ui.onNode(hasSetTextAction()).assertTextEquals("123")
        icon(ui.activity.getString(R.string.copy))
        ui.runOnIdle {
            val clipboard = ui.activity.getSystemService(ClipboardManager::class.java)
            assertEquals("123", clipboard?.primaryClip?.getItemAt(0)?.text?.toString())
        }
        icon("清空输入框")
        ui.onNodeWithContentDescription("第1行第1列 空格").performScrollTo().performClick()
        press("4")
        waitFor(hasContentDescription("第1行第1列 数字 4"))
        ui.onNodeWithText("继续编辑", substring = true).assertExists()
        press("清除单格")
        waitFor(hasContentDescription("第1行第1列 空格"))
        icon("撤销")
        press("盘面转为字符串")
        press("清空盘面")
        ui.onNodeWithText("确定").performClick()
        waitFor(hasContentDescription("第1行第1列 空格"))
        ui.onNode(hasSetTextAction()).assertTextContains("400000000", substring = true)
        ui.onNodeWithContentDescription("撤销").assertIsNotEnabled()
    }

    @Test
    @Config(qualifiers = "zh-rCN-w850dp-h390dp-land-xhdpi")
    fun landscapeHasGridAndControls() {
        waitFor(hasText("做题"))
        generateFromLobby()
        ui.onNodeWithText("提示").assertIsDisplayed()
        ui.onNode(hasContentDescription("第9行第9列", substring = true)).assertIsDisplayed()
    }

    @Test
    fun chosenTechniqueKeepsItsProofUntilAppliedAndCanBeUndone() {
        val puzzle =
            "340000000050090000000300926000102730030079000704000010420900560005087000000004090"
        press("设置")
        press("列出全部可用技巧")
        press("自建")
        ui.onNode(hasSetTextAction()).performScrollTo().performTextInput(puzzle)
        press("字符串转为盘面")
        waitFor(hasContentDescription("第1行第1列 数字 3"))
        press("校验")
        press("挑战这道自己出的题")
        ui.onNodeWithText("确定").performClick()
        press("提示")
        pickTechnique(R.string.kite)
        // Bring the panel into the page viewport before scrolling inside it.
        ui.onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.LiveRegion)).performScrollTo()
        press("查看推理细节")
        ui.onAllNodes(hasText("（强链）", substring = true)).assertCountEquals(2)
        ui.onAllNodes(hasText("（弱链）", substring = true)).assertCountEquals(1)
        ui.onNodeWithText("关闭").performClick()
        press("应用排除")
        ui.onNodeWithText("查看推理细节").assertDoesNotExist()
        icon("撤销")
        press("提示")
        pickTechnique(R.string.kite)
        ui.onNodeWithText("查看推理细节").assertExists()
    }

    @Test
    fun stalledAutoSelectsFirstMinimumWithoutRevealingIt() {
        // Benchmark 21 still stalls with the full catalog, after applying several steps.
        val puzzle =
            "100000002090400050006000700050903000000070000000850040700000600030009080002000001"
        press("自建")
        ui.onNode(hasSetTextAction()).performScrollTo().performTextInput(puzzle)
        press("字符串转为盘面")
        waitFor(hasContentDescription("第1行第1列 数字 1"))
        press("校验")
        press("挑战这道自己出的题")
        ui.onNodeWithText("确定").performClick()
        val game = ui.runOnIdle {
            ViewModelProvider(ui.activity)[GameViewModel::class.java].also {
                it.setIntervalMs(MIN_STEP_MS)
            }
        }
        press("自动推理")
        val looper = shadowOf(Looper.getMainLooper())
        val stopped = hasText("自动推理已经停下", substring = true)
        // Compose advances its frame clock, while the auto-step delays run on Android's looper.
        ui.waitUntil(45_000) {
            looper.idleFor(Duration.ofMillis(MIN_STEP_MS.toLong()))
            ui.onAllNodes(stopped).fetchSemanticsNodes().isNotEmpty()
        }
        val before = ui.runOnIdle { checkNotNull(game.board) }
        val minimum = before.grid.indices.filter { before.grid[it] == '0' }
            .minBy { before.masks[it].countOneBits() }
        val position = ui.activity.getString(R.string.cell_coordinates, minimum / 9 + 1, minimum % 9 + 1)
        ui.onNodeWithContentDescription("$position 空格").assertIsSelected()
        press("提示")
        waitFor(hasText(ui.activity.getString(R.string.technique_brute_force)))
        ui.onNodeWithContentDescription("$position 空格").assertIsSelected()
        ui.runOnIdle { assertEquals(before, game.board) }
        press("揭晓数字")
        waitFor(hasContentDescription("$position 数字", substring = true))
        icon("撤销")
        ui.runOnIdle { assertEquals(before, game.board) }
    }

    @Test
    fun customAndPresetAreCommittedOnlyAfterConfirmation() {
        press("自定义")
        ui.onNode(
                SemanticsMatcher.keyIsDefined(
                    androidx.compose.ui.semantics.SemanticsActions.SetProgress
                )
            )
            .performSemanticsAction(androidx.compose.ui.semantics.SemanticsActions.SetProgress) {
                it(17f)
            }
        ui.onNodeWithText("应用").performClick()
        waitFor(hasText("当前为自定义已知数"))
        ui.onNodeWithText("17 格").assertIsSelected()
        // A fresh ViewModel reads the saved custom choice, but cold starts in
        // the lobby. An Activity recreation alone would reuse the old model.
        val store = androidx.lifecycle.ViewModelStore()
        try {
            val model =
                ui.runOnIdle {
                    androidx.lifecycle
                        .ViewModelProvider(
                            store,
                            androidx.lifecycle.ViewModelProvider.AndroidViewModelFactory(
                                ui.activity.application
                            ),
                        )[GameViewModel::class.java]
                }
            ui.waitUntil(10_000) { ui.runOnIdle { !model.busy } }
            ui.runOnIdle {
                kotlin.test.assertTrue(model.lobby)
                kotlin.test.assertEquals(17, model.custom)
                kotlin.test.assertEquals(0, model.givenCount)
                kotlin.test.assertNull(model.level)
                kotlin.test.assertFalse(model.timing)
            }
        } finally {
            ui.runOnIdle { store.clear() }
        }
        press("简单")
        ui.onNodeWithText("取消").performClick()
        ui.onNodeWithText("17 格").assertIsSelected()
        ui.onNodeWithText("当前为自定义已知数").assertExists()
        press("简单")
        ui.onNodeWithText("应用").performClick()
        waitFor(hasText("当前为简单 · 已知 41 格"))
        ui.onNodeWithText("简单").assertIsSelected()
        ui.onNodeWithText("自定义").assertIsNotSelected()
    }

    @Test
    fun onlyAConfirmedCorrectionReplacesAWrongDigit() {
        val puzzle =
            "006000000080003600900100050000000420600700800000459000031000200000008007590000004"
        press("自建")
        ui.onNode(hasSetTextAction()).performScrollTo().performTextInput(puzzle)
        press("字符串转为盘面")
        waitFor(hasContentDescription("第1行第3列 数字 6"))
        press("校验")
        press("挑战这道自己出的题")
        ui.onNodeWithText("确定").performClick()
        waitFor(hasContentDescription("第1行第3列 已知数 6"))
        ui.onNodeWithContentDescription("第8行第2列 空格").performScrollTo().performClick()
        press("1")
        waitFor(hasContentDescription("第8行第2列 数字 1"))
        press("设置")
        press("列出全部可用技巧")
        press("做题")
        press("提示")
        waitFor(hasText("当前盘面上发现了", substring = true))
        ui.onNodeWithText("提示").assertIsNotEnabled()
        press("纠正填错的格子")
        ui.onNodeWithText("收起列表").assertDoesNotExist()
        waitFor(hasText("纠正填错的格子"))
        ui.onNodeWithContentDescription("第8行第2列 数字 1").assertIsSelected()
        press("纠正数字")
        waitFor(hasContentDescription("第8行第2列 数字 6"))
        ui.onNodeWithText("已经把这一格换成正确答案了", substring = true).assertExists()
        icon("撤销")
        ui.onNodeWithContentDescription("第8行第2列 数字 1").assertExists()
    }
}
