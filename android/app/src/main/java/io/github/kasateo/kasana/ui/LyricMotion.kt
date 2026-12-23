package io.github.kasateo.kasana.ui

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.ClipOp
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.Shadow
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.TextUnit
import kotlin.math.PI
import kotlin.math.cos

/** A moment of a letter's pop: progress, lift in font sizes, scale and glow. */
private class Key(val at: Float, val lift: Float, val scale: Float, val glow: Float)

/** The desktop's lyrics styles, with the same ids and keyframes. */
internal enum class LyricsStyle(val id: String, val label: String, val seconds: Float) {
    AppleMusic("apple-music", "Apple Music", 0f),
    Bounce("bounce", "Bounce", 0.62f),
    Ripple("ripple", "Ripple", 0.95f),
    Spring("spring", "Spring", 0.8f),
    Glow("glow", "Glow", 1.1f),
    Snap("snap", "Snap", 0.26f),
    Pulse("pulse", "Pulse", 0.8f),
    Floating("float", "Float", 1.4f),
    Jelly("jelly", "Jelly", 0.9f),
    Flash("flash", "Flash", 0.4f),
    Heartbeat("heartbeat", "Heartbeat", 1.0f),
    Drop("drop", "Drop", 0.75f);

    companion object {
        fun fromId(id: String?): LyricsStyle = entries.firstOrNull { it.id == id } ?: AppleMusic
    }
}

internal val LocalLyricsStyle = staticCompositionLocalOf { LyricsStyle.AppleMusic }

private fun keys(vararg values: Float): List<Key> =
    values.toList().chunked(4).map { Key(it[0], it[1], it[2], it[3]) }

private val Keyframes: Map<LyricsStyle, List<Key>> = mapOf(
    LyricsStyle.Bounce to keys(0f, -0.02f, 0.96f, 0f, 0.22f, 0.17f, 1.16f, 0.85f, 0.44f, -0.04f, 0.97f, 0.6f, 0.62f, 0.045f, 1.04f, 0.35f, 0.8f, -0.012f, 0.995f, 0.15f, 1f, 0f, 1f, 0f),
    LyricsStyle.Ripple to keys(0f, 0f, 1f, 0f, 0.35f, 0.11f, 1.05f, 0.45f, 0.7f, -0.015f, 1f, 0.25f, 1f, 0f, 1f, 0f),
    LyricsStyle.Spring to keys(0f, -0.06f, 0.92f, 0f, 0.16f, 0.2f, 1.24f, 1f, 0.36f, -0.07f, 0.95f, 0.7f, 0.56f, 0.08f, 1.07f, 0.4f, 0.76f, -0.025f, 0.99f, 0.18f, 1f, 0f, 1f, 0f),
    LyricsStyle.Glow to keys(0f, 0f, 1f, 0f, 0.22f, 0f, 1.07f, 1f, 0.65f, 0f, 1.02f, 0.6f, 1f, 0f, 1f, 0f),
    LyricsStyle.Snap to keys(0f, 0f, 1f, 0f, 0.35f, 0.1f, 1.03f, 0f, 1f, 0f, 1f, 0f),
    LyricsStyle.Pulse to keys(0f, 0f, 1f, 0f, 0.3f, 0f, 1.22f, 0.9f, 1f, 0f, 1f, 0f),
    LyricsStyle.Floating to keys(0f, 0f, 1f, 0f, 0.4f, 0.2f, 1.03f, 0.5f, 0.6f, 0.2f, 1.03f, 0.5f, 1f, 0f, 1f, 0f),
    LyricsStyle.Jelly to keys(0f, 0f, 0.84f, 0f, 0.2f, 0.12f, 1.26f, 0.6f, 0.42f, -0.02f, 0.92f, 0.4f, 0.62f, 0.04f, 1.08f, 0.25f, 0.82f, 0f, 0.98f, 0.1f, 1f, 0f, 1f, 0f),
    LyricsStyle.Flash to keys(0f, 0f, 1f, 0f, 0.12f, 0f, 1.04f, 1f, 1f, 0f, 1f, 0f),
    LyricsStyle.Heartbeat to keys(0f, 0f, 1f, 0f, 0.14f, 0f, 1.18f, 0.9f, 0.3f, 0f, 1f, 0.3f, 0.48f, 0f, 1.12f, 0.6f, 0.7f, 0f, 1f, 0.15f, 1f, 0f, 1f, 0f),
    LyricsStyle.Drop to keys(0f, 0f, 1f, 0f, 0.25f, -0.1f, 0.96f, 0.3f, 0.6f, 0.06f, 1.05f, 0.5f, 1f, 0f, 1f, 0f),
)

/** How a letter stands [elapsed] seconds into its pop, or null while it rests. */
private fun pop(style: LyricsStyle, elapsed: Float): Key? {
    if (elapsed < 0f || elapsed >= style.seconds) return null
    val frames = Keyframes[style] ?: return null
    val progress = elapsed / style.seconds
    val to = frames.indexOfFirst { progress <= it.at }.coerceAtLeast(1)
    val a = frames[to - 1]
    val b = frames[to]
    var along = (progress - a.at) / (b.at - a.at)
    // The bounce keeps straight lines between its keyframes, the others ease.
    if (style != LyricsStyle.Bounce) along = (1f - cos(along * PI.toFloat())) / 2f
    fun mix(x: Float, y: Float) = x + (y - x) * along
    return Key(progress, mix(a.lift, b.lift), mix(a.scale, b.scale), mix(a.glow, b.glow))
}

/** The moment each letter is sung, found from the sweep that already follows the song. */
internal fun letterStarts(length: Int, fromMs: Long, toMs: Long, cursorAt: (Long) -> Float): LongArray =
    LongArray(length) { letter ->
        var low = fromMs
        var high = toMs
        while (high - low > 8L) {
            val middle = (low + high) / 2
            if (cursorAt(middle) > letter + 0.05f) high = middle else low = middle
        }
        high
    }

/** A sung line whose letters pop one by one in the chosen style. */
@Composable
internal fun PoppingLyricText(
    text: AnnotatedString,
    style: LyricsStyle,
    starts: LongArray,
    positionMs: Long,
    glowColor: Color,
    fontSize: TextUnit,
    lineHeight: TextUnit,
    textAlign: TextAlign,
) {
    var layout by remember { mutableStateOf<TextLayoutResult?>(null) }
    Text(
        text = text,
        fontSize = fontSize,
        lineHeight = lineHeight,
        fontWeight = FontWeight.SemiBold,
        textAlign = textAlign,
        onTextLayout = { layout = it },
        modifier = Modifier
            .fillMaxWidth()
            .drawWithContent {
                val result = layout
                val moving = if (result == null) {
                    emptyList()
                } else {
                    starts.indices.mapNotNull { index ->
                        if (index >= result.layoutInput.text.length) return@mapNotNull null
                        val state = pop(style, (positionMs - starts[index]) / 1000f) ?: return@mapNotNull null
                        val box = result.getBoundingBox(index)
                        if (box.width <= 0f) null else box to state
                    }
                }
                if (result == null || moving.isEmpty()) {
                    drawContent()
                    return@drawWithContent
                }
                // The line without the moving letters, then each of them on its own.
                val holes = Path().apply { moving.forEach { addRect(it.first) } }
                clipPath(holes, clipOp = ClipOp.Difference) { this@drawWithContent.drawContent() }
                val em = fontSize.toPx()
                moving.forEach { (box, state) ->
                    withTransform({
                        translate(top = -state.lift * em)
                        scale(state.scale, state.scale, pivot = Offset(box.center.x, box.bottom))
                    }) {
                        clipRect(box.left, box.top, box.right, box.bottom) {
                            drawText(
                                textLayoutResult = result,
                                shadow = Shadow(
                                    color = glowColor.copy(alpha = state.glow.coerceIn(0f, 1f)),
                                    blurRadius = em * 0.45f * state.glow + 0.01f,
                                ),
                            )
                        }
                    }
                }
            },
    )
}
