package io.github.serpenshbc672.sudoku

import android.app.Application
import android.content.Context
import android.os.SystemClock
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.edit
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import io.github.serpenshbc672.engine.*
import kotlin.random.Random
import kotlinx.coroutines.*
import kotlinx.serialization.json.Json

private val sessionJson = Json { ignoreUnknownKeys = true }
private val emptyGrid = "0".repeat(81)

/** UI state is confined to Main. A cancelled request cannot publish a stale snapshot. */
class GameViewModel(app: Application) : AndroidViewModel(app) {
    private val store = app.getSharedPreferences("sudoku", Context.MODE_PRIVATE)
    // Read the saved appearance before the very first composition.
    private var initial =
        store.getString("session", null)?.let {
            runCatching { sessionJson.decodeFromString<SavedSession>(it) }.getOrNull()
        }
    private val engine: SudokuEngine = NativeEngine
    var working by mutableStateOf(false)
        private set

    var paused by mutableStateOf(false)
        private set

    var lastStep by mutableStateOf<Finding?>(null)
        private set

    private var playFeedback by mutableStateOf(Feedback())
    private var editorFeedback by mutableStateOf(Feedback())
    internal var feedback: Feedback
        get() = if (creating) editorFeedback else playFeedback
        private set(value) {
            if (creating) editorFeedback = value else playFeedback = value
        }

    internal var hintMode by mutableStateOf(HintMode.Regular)
        private set

    var bruteForce by mutableStateOf(initial?.bruteForce ?: true)
        private set

    var bruteForceSolver by mutableStateOf(
        store.getString("bruteForceSolver", null)?.let { key ->
            BruteForceSolver.entries.firstOrNull { it.key == key }
        } ?: BruteForceSolver.Dlx
    )
        private set

    var interval by
        mutableIntStateOf((initial?.intervalMs ?: 3000).coerceIn(MIN_STEP_MS, MAX_STEP_MS))
        private set

    var monitor by mutableStateOf(false)
        private set

    var rememberKeys by mutableStateOf(initial?.rememberKeys ?: false)
        private set

    var bindings by mutableStateOf(initial?.takeIf { it.rememberKeys }?.bindings ?: defaultBindings)
        private set

    var keyboardEditing = false
    var custom by mutableStateOf<Int?>(null)
        private set

    private var advancedOrder = emptyList<String>()
    var techniqueRatings by mutableStateOf<Map<String, TechniqueRating>>(emptyMap())
        private set

    private var request: Job? = null
    private var play by mutableStateOf<Timeline?>(null)
    private var draft by mutableStateOf<Timeline?>(null)
    var screen by mutableStateOf(Screen.Play)
        private set

    internal var solverSettingsPage by mutableStateOf<SolverSettingsPage?>(null)

    val creating
        get() = screen == Screen.Create

    val timeline
        get() = if (creating) draft else play

    var lobby by mutableStateOf(true)
        private set

    // Keep the stored position intact. Resume is intentionally unavailable
    // until restoring the puzzle and the whole play session is supported.
    val hasPreviousGame
        get() = play?.now?.givens?.any { it != '0' } == true

    val board
        get() = timeline?.now

    val givenCount
        get() =
            if (creating) board?.grid?.count { it != '0' } ?: 0
            else if (lobby) 0 else board?.givens?.count { it != '0' } ?: 0

    var draftEdited by mutableStateOf(false)
        private set

    // Share text and selection with the IME across recompositions and page changes.
    internal val draftInput = TextFieldState()

    fun exportDraft() {
        if (!creating || busy || draft?.now?.grid == emptyGrid) return
        draftInput.setTextAndPlaceCursorAtEnd(draft!!.now.grid.chunked(9).joinToString("\n"))
        feedback = Feedback(R.string.draft_exported)
    }

    private var draftSelection: Int? = null
    private var playSelection: Int? = null

    var selected by mutableStateOf<Int?>(null)
        private set

    var tool by mutableStateOf(Tool.Entry)
        private set

    var level by mutableStateOf<Level?>(Level.Medium)
        private set

    var pending by mutableStateOf<Suggestion?>(null)
        private set

    var proofLayer by mutableStateOf<Int?>(null)
        private set

    var choices by mutableStateOf<List<Suggestion>>(emptyList())
        private set

    private var answer by mutableStateOf<String?>(null)
    val solution
        get() = if (screen == Screen.Play) answer else null

    var validated by mutableStateOf(false)
        private set

    var busy by mutableStateOf(false)
        private set

    var auto by mutableStateOf(false)
        private set

    private var elapsed by mutableLongStateOf(0L)
    private var runningSince by mutableStateOf<Long?>(null)
    private var accumulated = 0L
    private var clockRequested = false
    private var foreground = false
    private var clockHold: Any? = null
    var clockStarted by mutableStateOf(false)
        private set

    val seconds
        get() = elapsed / 1000

    val timing
        get() = runningSince != null

    private val clockAvailable
        get() =
            foreground && screen == Screen.Play && !lobby && !auto && answer == null &&
                play?.now?.complete == false && clockHold == null

    fun toggleTimer() {
        if (busy || !clockAvailable) return
        clockRequested = !timing
        if (clockRequested) clockStarted = true
        syncClock()
    }

    fun setForeground(value: Boolean) {
        foreground = value
        syncClock()
    }

    private fun syncClock() {
        if (clockRequested && clockAvailable) {
            if (!timing) runningSince = SystemClock.elapsedRealtime()
        } else if (timing) {
            tick()
            accumulated = elapsed
            runningSince = null
        }
    }

    private fun clearClock() {
        clockRequested = false
        clockStarted = false
        runningSince = null
        elapsed = 0
        accumulated = 0
    }

    private suspend fun withoutTiming(block: suspend () -> Unit) {
        val hold = Any()
        clockHold = hold
        syncClock()
        try {
            block()
        } finally {
            if (clockHold === hold) {
                clockHold = null
                syncClock()
            }
        }
    }

    var candidates by mutableStateOf(false)
        private set

    var theme by
        mutableStateOf(
            ThemeChoice.entries.find { it.name == store.getString("appearance", null) }
                ?: initial?.theme
                ?: ThemeChoice.System
        )
        private set

    var order by mutableStateOf<List<String>>(emptyList())
        private set

    private var defaults = emptyList<String>()

    init {
        open()
    }

    private fun launchRequest(block: suspend () -> Unit) {
        if (busy) return
        busy = true
        request =
            viewModelScope.launch {
                // A short JNI call must not dim and re-enable every control for one frame.
                val progress = launch {
                    delay(220)
                    working = true
                }
                try {
                    block()
                } catch (e: CancellationException) {
                    throw e
                } catch (e: EngineError) {
                    auto = false
                    feedback = Feedback.error(e)
                } catch (e: LinkageError) {
                    auto = false
                    feedback = Feedback(R.string.library_error, Tone.Error)
                } finally {
                    progress.cancel()
                    if (isActive) {
                        working = false
                        busy = false
                    }
                }
            }
    }

    fun open() = launchRequest {
        val saved = initial
        val catalog = withContext(Dispatchers.Default) { engine.techniqueCatalog() }
        techniqueRatings = catalog.ratings
        defaults =
            catalog.keys.sortedWith(
                compareBy(
                    { techniqueRatings[it]?.seWeight ?: Int.MAX_VALUE },
                    { techniqueRatings[it]?.yzfBase ?: Int.MAX_VALUE },
                )
            )
        advancedOrder = catalog.advanced
        val known = saved?.order.orEmpty().filter { it in defaults }.distinct()
        order =
            if (
                saved?.customTechniqueOrder != true &&
                    (known == catalog.keys.filter { it in known } ||
                        known == defaults.filter { it in known })
            )
                defaults
            else (known + defaults).distinct()
        val restored =
            withContext(Dispatchers.Default) {
                try {
                    saved?.let {
                        // Older snapshots stored manual marks outside Position.
                        val play = it.play
                        engine.restore(
                            if (play.manual.isEmpty()) play.copy(manual = it.manual) else play
                        ) to engine.restore(it.draft)
                    }
                } catch (_: EngineError) {
                    null
                }
            }
        if (saved != null && restored != null) {
            play = Timeline(restored.first)
            custom = saved.custom
            draft = Timeline(restored.second)
            level = saved.level
            draftEdited = restored.second.grid != emptyGrid
            elapsed = saved.seconds * 1000
            accumulated = elapsed
            clockStarted = saved.seconds > 0
            candidates = saved.candidates
            hintMode =
                when {
                    saved.listHints -> HintMode.List
                    saved.advancedHints -> HintMode.Advanced
                    else -> HintMode.Regular
                }
        } else {
            val empty = withContext(Dispatchers.Default) { engine.load(emptyGrid, draft = true) }
            play = Timeline(empty)
            draft = Timeline(empty)
            save()
        }
        initial = null
    }

    fun save() {
        val playState = play?.now ?: return
        val draftState = draft?.now ?: return
        val state =
            SavedSession(
                playState.position(),
                draftState.position(),
                level,
                seconds,
                candidates,
                theme,
                order,
                listHints = hintMode == HintMode.List,
                custom = custom,
                bindings = if (rememberKeys) bindings else emptyMap(),
                rememberKeys = rememberKeys,
                intervalMs = interval,
                bruteForce = bruteForce,
                customTechniqueOrder = order != defaults,
                advancedHints = hintMode == HintMode.Advanced,
            )
        store.edit { putString("session", Json.encodeToString(state)) }
    }

    fun tick() {
        runningSince?.let { elapsed = accumulated + (SystemClock.elapsedRealtime() - it) }
    }

    private fun dismissPreview(clearFeedback: Boolean = true) {
        if (clearFeedback) feedback = Feedback()
        lastStep = null
        pending = null
        proofLayer = null
        choices = emptyList()
    }

    fun navigate(to: Screen) {
        if (to == screen || board == null) return
        if (screen == Screen.Settings) save()
        stopAuto()
        request?.cancel()
        clockHold = null
        working = false
        busy = false
        dismissPreview(clearFeedback = false)
        if (creating) draftSelection = selected
        if (screen == Screen.Play) playSelection = selected
        screen = to
        solverSettingsPage = null
        selected = if (creating) draftSelection else playSelection
        tool = Tool.Entry
        syncClock()
    }

    private fun update(value: Timeline) {
        dismissPreview()
        if (creating) {
            draft = value
            draftEdited = true
            validated = false
        } else {
            play = value
            if (value.now.complete) finishAuto()
            else syncClock()
        }
        save()
    }

    private fun begin(game: Board, difficulty: Level?, clues: Int? = null) {
        screen = Screen.Play
        lobby = false
        clearClock()
        answer = null
        custom = clues
        level = difficulty
        tool = Tool.Entry
        selected = null
        finishAuto()
        update(Timeline(game))
        if (difficulty == null && clues == null) feedback = Feedback(R.string.guide_challenge)
    }

    // Only commit the difficulty together with a successfully generated board.
    fun generate(difficulty: Level, clues: Int? = null) = launchRequest {
        val game =
            withContext(Dispatchers.Default) {
                if (clues == null) engine.generate(difficulty, Random.nextLong())
                else engine.custom(clues, Random.nextLong())
            }
        begin(game, if (clues == null) difficulty else null, clues)
    }

    fun select(cell: Int) {
        if (busy || auto || solution != null) return
        if (
            pending != null ||
                lastStep != null ||
                (!creating && (feedback.report != null || feedback.notice == R.string.stalled))
        )
            dismissPreview()
        selected = cell
    }

    fun input(digit: Int) {
        val history = timeline ?: return
        val cell = selected ?: return
        if (
            (!creating && lobby) ||
                busy ||
                auto ||
                solution != null ||
                history.now.givens[cell] != '0'
        )
            return
        if ((digit == 0 || tool == Tool.Entry) && history.now.grid[cell].digitToInt() == digit)
            return
        val before = history.now
        val mode = if (digit == 0) Tool.Entry else tool
        if (mode != Tool.Entry) {
            if (before.grid[cell] != '0') return
            val visible = before.visibleMask(cell, candidates) and (1 shl (digit - 1)) != 0
            if (visible == (mode == Tool.Pencil)) return
        }
        launchRequest {
            val next =
                withContext(Dispatchers.Default) {
                    if (mode == Tool.Entry) engine.enter(before, cell, digit)
                    else engine.candidate(before, cell, digit, remove = mode == Tool.Eraser)
                }
            if (next != before) {
                update(
                    history.push(
                        next.copy(
                            hintCells =
                                if (mode == Tool.Entry) before.hintCells - cell
                                else before.hintCells
                        )
                    )
                )
                if (!creating && mode == Tool.Entry && !next.complete)
                    feedback =
                        Feedback(
                            if (digit == 0) R.string.guide_cleared_cell else R.string.guide_continue
                        )
            }
        }
    }

    private fun restoreStep(step: Timeline) {
        selected = null
        update(step)
        if (!creating && !step.now.complete && tool == Tool.Entry)
            feedback = Feedback(R.string.guide_continue)
    }

    fun undo() {
        if (busy || auto || solution != null) return
        timeline?.takeIf { it.past.isNotEmpty() }?.let { restoreStep(it.undo()) }
    }

    fun redo() {
        if (busy || auto || solution != null) return
        timeline?.takeIf { it.future.isNotEmpty() }?.let { restoreStep(it.redo()) }
    }

    fun reset() = launchRequest {
        if (screen != Screen.Play || lobby || auto || solution != null) return@launchRequest
        val givens = play!!.now.givens
        val initial = withContext(Dispatchers.Default) { engine.load(givens) }
        selected = null
        clearClock()
        update(play!!.push(initial))
        feedback = Feedback(R.string.guide_reset)
    }

    fun importDraft(text: String, clearing: Boolean = false) = launchRequest {
        feedback = Feedback()
        val next = withContext(Dispatchers.Default) { engine.load(text, draft = true) }
        selected = null
        update(Timeline(next))
        feedback = Feedback(if (clearing) R.string.draft_cleared else R.string.draft_imported)
    }

    fun clearDraft() = importDraft(emptyGrid, clearing = true)

    fun validate() = launchRequest {
        dismissPreview()
        val grid = draft!!.now.grid
        if (grid == emptyGrid) {
            feedback =
                Feedback(
                    if (draftInput.text.isBlank()) R.string.draft_empty else R.string.draft_map_first
                )
            return@launchRequest
        }
        measure {
            feedback = Feedback(report = assessGrid(grid))
            validated = true
        }
    }

    fun assess() = launchRequest {
        if (screen != Screen.Play || lobby || auto || solution != null) return@launchRequest
        dismissPreview()
        val grid = play!!.now.givens
        withoutTiming {
            measure {
                feedback = Feedback(R.string.guide_assessment, report = assessGrid(grid))
            }
        }
    }

    private suspend fun assessGrid(grid: String): Assessment {
        val solver = bruteForceSolver
        val allowFallback = bruteForce
        return withContext(Dispatchers.Default) {
            engine.assess(grid, solver, allowBruteForce = allowFallback)
        }
    }

    private suspend fun measure(block: suspend () -> Unit) {
        val start = SystemClock.elapsedRealtime()
        try {
            block()
            if (monitor)
                feedback = feedback.copy(durationMs = SystemClock.elapsedRealtime() - start)
        } catch (e: EngineError) {
            feedback =
                Feedback.error(e)
                    .copy(durationMs = if (monitor) SystemClock.elapsedRealtime() - start else null)
        }
    }

    fun challenge() {
        if (!creating || !validated) return
        draftSelection = selected
        launchRequest {
            val grid = draft!!.now.grid
            begin(withContext(Dispatchers.Default) { engine.load(grid) }, null)
        }
    }

    fun toggleSolution() {
        if (busy || screen != Screen.Play || lobby || auto) return
        if (answer != null) {
            answer = null
            feedback = Feedback(R.string.guide_return)
            syncClock()
            return
        }
        dismissPreview()
        val givens = play!!.now.givens
        val solver = bruteForceSolver
        launchRequest {
            withoutTiming {
                answer = withContext(Dispatchers.Default) { engine.solveUnique(givens, solver) }
            }
        }
    }

    fun leavePlayMode() {
        if (auto) stopAuto()
        else if (solution != null) toggleSolution()
    }

    fun pickHint(item: Suggestion) {
        if (!busy && choices.any { it === item }) choose(item)
    }

    fun cycleProofLayer() {
        val proof = pending?.finding?.proof ?: return
        val count = maxOf(proof.paths.size, proof.branches.size)
        if (count > 1) proofLayer = ((proofLayer ?: -1) + 1).takeIf { it < count }
    }

    private fun choose(item: Suggestion) {
        dismissPreview()
        pending = item
        selected = item.finding.fill?.cell
    }

    private fun applyStep(step: Suggestion) {
        val history = play ?: return
        if (!auto && step.finding.eliminations.isNotEmpty()) candidates = true
        val hints =
            step.finding.fill?.let { history.now.hintCells + it.cell } ?: history.now.hintCells
        update(history.push(step.after.copy(hintCells = hints)))
        lastStep = step.finding
        selected = step.finding.fill?.cell
    }

    private val hintOrder
        get() = if (hintMode == HintMode.Advanced) advancedOrder else order

    fun hint() {
        if (busy || lobby || creating || solution != null || auto || choices.isNotEmpty()) return
        val history = play ?: return
        pending?.let {
            applyStep(it)
            return
        }
        dismissPreview()
        tool = Tool.Entry
        val keys = hintOrder
        val all = hintMode == HintMode.List
        val allowReveal = bruteForce
        val solver = if (allowReveal) bruteForceSolver else BruteForceSolver.Dlx
        launchRequest {
            val steps =
                withContext(Dispatchers.Default) {
                    val found = engine.hints(history.now, keys, all, solver)
                    val available =
                        if (all && allowReveal && found.isEmpty()) {
                            // Match the existing interactive correction/reveal rules.
                            engine.hints(history.now, keys, all = false, solver = solver)
                        } else found
                    available.mapNotNull { item ->
                        when {
                            item.finding.technique != "advanced" -> item
                            allowReveal ->
                                item.copy(finding = item.finding.copy(technique = "bruteForce"))
                            else -> null
                        }
                    }
                }
            when {
                steps.isEmpty() -> feedback = Feedback(R.string.no_choices)
                all -> choices = steps
                else -> choose(steps.first())
            }
        }
    }

    fun cancelChoices() {
        choices = emptyList()
    }

    private var autoJob: Job? = null

    fun togglePause() {
        if (!auto) return
        paused = !paused
        if (paused) autoJob?.cancel() else runAuto()
    }

    fun startAuto() {
        if (busy || auto || lobby || creating || solution != null || board?.complete != false)
            return
        dismissPreview()
        paused = false
        tool = Tool.Entry
        auto = true
        syncClock()
        runAuto()
    }

    private fun runAuto() {
        autoJob =
            viewModelScope.launch {
                try {
                    autoSteps(
                        engine = engine,
                        order = hintOrder,
                        interval = interval,
                        initial = pending,
                        current = { if (auto && !paused) play?.now else null },
                        preview = ::choose,
                        apply = ::applyStep,
                        stalled = { cell ->
                            finishAuto()
                            dismissPreview()
                            selected = cell
                            feedback = Feedback(R.string.stalled)
                        },
                    )
                } catch (e: EngineError) {
                    finishAuto()
                    dismissPreview()
                    feedback = Feedback.error(e)
                }
            }
    }

    private fun finishAuto() {
        auto = false
        paused = false
        syncClock()
    }

    fun stopAuto() {
        if (!auto) return
        autoJob?.cancel()
        finishAuto()
        dismissPreview()
        feedback = Feedback(R.string.guide_takeover)
    }

    fun toggleTool(value: Tool) {
        if (busy || auto || lobby || creating || solution != null) return
        dismissPreview()
        tool = if (tool == value) Tool.Entry else value

        save()
    }

    fun toggleCandidates() {
        if (busy || auto || lobby || creating || solution != null) return
        candidates = !candidates

        save()
    }

    // Android creates the next starting window before the Activity can draw.
    // Update its mode on selection, even if the user immediately leaves Settings.
    fun applyLaunchTheme() {
        if (android.os.Build.VERSION.SDK_INT >= 31) {
            val mode = launchMode(theme)
            getApplication<Application>()
                .getSystemService(android.app.UiModeManager::class.java)
                ?.setApplicationNightMode(mode)
        }
    }

    fun setAppearance(value: ThemeChoice) {
        theme = value
        store.edit { putString("appearance", value.name) }
        applyLaunchTheme()
        save()
    }

    internal fun setHintMode(mode: HintMode) {
        if (hintMode == mode) return
        hintMode = mode
        save()
    }

    fun setIntervalMs(value: Int) {
        interval = value.coerceIn(MIN_STEP_MS, MAX_STEP_MS)
    }

    fun monitorPerformance(value: Boolean) {
        monitor = value
    }

    fun keepKeys(value: Boolean) {
        rememberKeys = value
        save()
    }

    fun resetBindings() {
        bindings = defaultBindings
        save()
    }

    fun bind(action: String, key: String?) {
        bindings = if (key == null) bindings - action else bindings + (action to key)
        save()
    }

    fun allowBruteForce(value: Boolean) {
        bruteForce = value
        save()
    }

    fun chooseBruteForceSolver(value: BruteForceSolver) {
        bruteForceSolver = value
        store.edit { putString("bruteForceSolver", value.key) }
    }

    fun resetOrder() {
        order = defaults
        save()
    }

    fun move(from: Int, to: Int) {
        if (from !in order.indices || to !in order.indices || from == to) return
        order = order.toMutableList().apply { add(to, removeAt(from)) }
        save()
    }
}
