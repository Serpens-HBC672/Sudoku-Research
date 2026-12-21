package io.github.serpenshbc672.sudoku

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.*
import androidx.compose.foundation.gestures.*
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.*
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.*
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.zIndex
import io.github.serpenshbc672.engine.TechniqueRating
import kotlin.math.abs
import kotlinx.coroutines.launch

@Composable
fun OrderDialog(game: GameViewModel, dismiss: () -> Unit) {
    var target by remember { mutableStateOf<String?>(null) }
    val state = rememberLazyListState()
    val screen = LocalConfiguration.current
    val width = (screen.screenWidthDp * .92f).coerceAtMost(570f).dp
    val height = (screen.screenHeightDp * .82f).coerceAtMost(700f).dp
    val key = target
    // Reuse the window while moving between the list and the position editor.
    Dialog(
        onDismissRequest = { if (target == null) dismiss() else target = null },
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Surface(
            Modifier.width(width).then(if (key == null) Modifier.height(height) else Modifier),
            shape = MaterialTheme.shapes.extraLarge,
            color = colors.surface,
        ) {
            Column(Modifier.fillMaxWidth().padding(16.dp)) {
                if (key == null) {
                    Text(
                        stringResource(R.string.technique_order),
                        style = MaterialTheme.typography.titleLarge,
                    )
                    Text(
                        stringResource(R.string.drag_help),
                        color = colors.onSurfaceVariant,
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    ReorderList(
                        game.order,
                        state,
                        Modifier.weight(1f),
                        game::move,
                        ratings = game.techniqueRatings,
                        bruteForce = game.bruteForce,
                    ) {
                        target = it
                    }
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                        TextButton(game::resetOrder) { Text(stringResource(R.string.reset_order)) }
                        TextButton(dismiss) { Text(stringResource(R.string.done)) }
                    }
                } else {
                    var number by remember(key) { mutableStateOf("") }
                    val destination = number.toIntOrNull()?.takeIf { it in 1..game.order.size }
                    val move: () -> Unit = {
                        if (destination != null) {
                            game.move(game.order.indexOf(key), destination - 1)
                            target = null
                        }
                    }
                    Text(techniqueName(key), style = MaterialTheme.typography.titleLarge)
                    OutlinedTextField(
                        number,
                        { number = it.filter(Char::isDigit).take(5) },
                        modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
                        label = { Text(stringResource(R.string.move_to, game.order.size)) },
                        singleLine = true,
                        keyboardOptions =
                            KeyboardOptions(keyboardType = KeyboardType.Number, imeAction = ImeAction.Done),
                        keyboardActions = KeyboardActions(onDone = { move() }),
                    )
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                        TextButton({ target = null }) { Text(stringResource(R.string.cancel)) }
                        TextButton(
                            move,
                            enabled = destination != null,
                            colors = textActionColors(),
                        ) {
                            Text(stringResource(R.string.move))
                        }
                    }
                }
            }
        }
    }
}

private class SettlingRow(val key: String, delta: Float) {
    val offset = Animatable(delta)
}

@Composable
internal fun ReorderList(
    order: List<String>,
    state: LazyListState,
    modifier: Modifier,
    move: (Int, Int) -> Unit,
    ratings: Map<String, TechniqueRating> = emptyMap(),
    bruteForce: Boolean = true,
    specify: (String) -> Unit,
) {
    // Keep the preview local. Cancelled drags never mutate the stored order.
    var preview by remember(order) { mutableStateOf(order) }
    var dragged by remember { mutableStateOf<String?>(null) }
    var pointerY by remember { mutableFloatStateOf(0f) }
    var grabOffset by remember { mutableFloatStateOf(0f) }
    val scope = rememberCoroutineScope()
    var settling by remember { mutableStateOf<SettlingRow?>(null) }
    val density = LocalDensity.current
    val edge = with(density) { 36.dp.toPx() }
    val scrollSpeed = with(density) { 690.dp.toPx() }
    val rtl = LocalLayoutDirection.current == LayoutDirection.Rtl
    val handleWidth = with(density) { 48.dp.toPx() }
    val commit by rememberUpdatedState(move)

    fun translation(item: LazyListItemInfo): Float {
        val viewport = state.layoutInfo
        val half = item.size / 2f
        val top = viewport.viewportStartOffset + half
        val bottom = (viewport.viewportEndOffset - half).coerceAtLeast(top)
        return (pointerY + grabOffset).coerceIn(top, bottom) - item.offset - half
    }

    fun reposition(direction: Float) {
        val active = dragged ?: return
        val from = preview.indexOf(active)
        val center = pointerY + grabOffset
        val rows = state.layoutInfo.visibleItemsInfo
        val target =
            if (direction > 0f)
                rows.lastOrNull {
                    it.index in (from + 1) until preview.size && center >= it.offset + it.size / 2f
                }
            else rows.firstOrNull { it.index < from && center <= it.offset + it.size / 2f }
        val to = preview.indexOf(target?.key as? String ?: return)
        if (to >= 0 && from >= 0 && from != to) {
            val first = state.firstVisibleItemIndex
            if (minOf(from, to) <= first) {
                // Anchor by index while reordering across the viewport boundary.
                // The default key anchor otherwise follows the moved row.
                state.requestScrollToItem(first, state.firstVisibleItemScrollOffset)
            }
            preview = preview.toMutableList().apply { add(to, removeAt(from)) }
        }
    }

    LaunchedEffect(dragged) {
        val active = dragged ?: return@LaunchedEffect
        var last = withFrameNanos { it }
        while (dragged == active) {
            val now = withFrameNanos { it }
            val seconds = ((now - last) / 1_000_000_000f).coerceIn(0f, .032f)
            last = now
            if (dragged != active) break
            val viewport = state.layoutInfo
            val top = viewport.viewportStartOffset + edge
            val bottom = viewport.viewportEndOffset - edge
            val pressure =
                when {
                    pointerY < top -> (pointerY - top) / edge
                    pointerY > bottom -> (pointerY - bottom) / edge
                    else -> 0f
                }.coerceIn(-1f, 1f)
            val step = pressure * scrollSpeed * seconds
            if (step != 0f && state.scrollBy(step) != 0f && dragged == active) reposition(step)
        }
    }

    // Own the gesture on the viewport so a recycled lazy row cannot lose the finger-up event.
    LazyColumn(
        modifier =
            modifier.pointerInput(order, rtl, handleWidth) {
                awaitEachGesture {
                    val down =
                        awaitFirstDown(requireUnconsumed = false, pass = PointerEventPass.Initial)
                    if (
                        if (rtl) down.position.x >= handleWidth
                        else down.position.x < size.width - handleWidth
                    ) {
                        return@awaitEachGesture
                    }
                    val row =
                        state.layoutInfo.visibleItemsInfo.firstOrNull {
                            down.position.y >= it.offset && down.position.y < it.offset + it.size
                        } ?: return@awaitEachGesture
                    val key = row.key as? String ?: return@awaitEachGesture
                    if (key !in order) return@awaitEachGesture
                    grabOffset = row.offset + row.size / 2f - down.position.y
                    var released = false
                    try {
                        while (true) {
                            val event = awaitPointerEvent(PointerEventPass.Initial)
                            val finger = event.changes.find { it.id == down.id } ?: break
                            if (finger.isConsumed) break
                            if (!finger.pressed) {
                                if (dragged == key) finger.consume()
                                released = true
                                break
                            }
                            val distance = finger.position.y - down.position.y
                            if (dragged == null && abs(distance) <= viewConfiguration.touchSlop)
                                continue
                            finger.consume()
                            if (dragged == null) {
                                settling = null
                                dragged = key
                            }
                            pointerY = finger.position.y
                            val delta = finger.position.y - finger.previousPosition.y
                            if (delta != 0f) reposition(delta)
                        }
                    } finally {
                        if (dragged == key) {
                            val destination = preview.indexOf(key)
                            if (released) {
                                state.layoutInfo.visibleItemsInfo
                                    .find { it.key == key }
                                    ?.let { item ->
                                        val rowAtRelease = SettlingRow(key, translation(item))
                                        settling = rowAtRelease
                                        scope.launch {
                                            rowAtRelease.offset.animateTo(
                                                0f,
                                                tween(145, easing = FastOutSlowInEasing),
                                            )
                                            if (settling === rowAtRelease) settling = null
                                        }
                                    }
                            }
                            dragged = null
                            if (released) commit(order.indexOf(key), destination)
                            else preview = order
                        }
                    }
                }
            },
        state = state,
        verticalArrangement = Arrangement.spacedBy(3.dp),
    ) {
        itemsIndexed(preview, key = { _, key -> key }) { index, key ->
            val label = techniqueName(key)
            val active = key == dragged
            val rest = settling?.takeIf { it.key == key }?.offset
            val ink = colors.techniqueInk(ratings[key], active)
            val tint by animateColorAsState(ink.background, tween(130), label = "dragTint")
            val adjust = stringResource(R.string.adjust_technique, label)
            val position = stringResource(R.string.position, index + 1)
            Row(
                Modifier.fillMaxWidth()
                    .zIndex(if (active || rest != null) 1f else 0f)
                    .animateItem(
                        fadeInSpec = null,
                        fadeOutSpec = null,
                        placementSpec =
                            if (active || dragged == null && settling == null) null
                            else tween(175, easing = FastOutSlowInEasing),
                    )
                    .graphicsLayer {
                        translationY =
                            if (active) {
                                val item = state.layoutInfo.visibleItemsInfo.find { it.key == key }
                                if (item == null) 0f else translation(item)
                            } else rest?.value ?: 0f
                    }
                    .background(tint, MaterialTheme.shapes.medium)
                    .padding(start = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text("${index + 1}", color = ink.foreground, modifier = Modifier.width(36.dp))
                TechniqueRowLabel(
                    key,
                    ratings[key],
                    ink.foreground,
                    Modifier.weight(1f).padding(vertical = 5.dp),
                )
                Box(
                    Modifier.size(48.dp)
                        .semantics {
                            contentDescription = adjust
                            stateDescription = position
                        }
                        .clickable(onClickLabel = stringResource(R.string.choose_position)) {
                            specify(key)
                        },
                    contentAlignment = Alignment.Center,
                ) {
                    CompositionLocalProvider(LocalContentColor provides ink.foreground) {
                        Symbol(Glyph.Grip)
                    }
                }
            }
        }
        item(key = "bruteForce") {
            val ink = colors.techniqueInk(null, fallback = true)
            TechniqueRowLabel(
                "bruteForce",
                ratings["bruteForce"],
                ink.foreground,
                Modifier.fillMaxWidth()
                    .background(ink.background, MaterialTheme.shapes.medium)
                    .padding(8.dp),
                fallbackEnabled = bruteForce,
            )
        }
    }
}
