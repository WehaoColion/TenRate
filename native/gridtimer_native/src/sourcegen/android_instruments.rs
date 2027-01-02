// 3.0.3.153 - 统一原生色表、工作台物件、纸面和按键的绘制。
//! One palette drives JNI and the no-native-library fallback. The small
//! illustrations are authored on a 32-unit grid and cached per displayed item.
use gridtimer_native::theme_core::{resolve_theme, ThemePreference, THEME_TOKEN_JNI_FIELD_COUNT};

pub fn theme_tables() -> String {
    let mut output = format!("private const val ThemeTokenFieldCount = {THEME_TOKEN_JNI_FIELD_COUNT}\n");
    for (name, mode) in [
        ("Light", ThemePreference::Light),
        ("Dark", ThemePreference::Dark),
        ("Oled", ThemePreference::Oled),
    ] {
        let fields = resolve_theme(mode, false)
            .to_jni_values()
            .iter()
            .map(|argb| format!("0x{argb:08X}L"))
            .collect::<Vec<_>>()
            .join(", ");
        output.push_str(&format!("private val Fallback{name}Tokens = longArrayOf({fields})\n"));
    }
    output
}

pub const PATH: &str = "com/ofairyo/gridtimer/ui/TenfoldComponents.kt";
pub const CONTENTS: &str = r####"package com.ofairyo.gridtimer.ui

import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Shader
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.core.graphics.PathParser
import androidx.core.graphics.withSave

internal enum class DeskMark { WATCH, PAD, BOOK, WALLET, BADGE, HISTORY, LANGUAGE, TOOLBOX, SYNC, FILE, LAMP, CHART, BOARD, NETWORK }

private class DeskObjectArtwork(mark: DeskMark) {
    private class Layer(val path: android.graphics.Path, val ink: Paint)
    private val layers = ArrayList<Layer>(16)

    private fun shape(data: String, top: Long, base: Long = top, stroke: Float = 0f) {
        val contour = requireNotNull(PathParser.createPathFromPathData(data))
        val ink = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            if (top == base) color = top.toInt() else {
                shader = LinearGradient(0f, 3f, 0f, 30f, top.toInt(), base.toInt(), Shader.TileMode.CLAMP)
            }
            if (stroke > 0f) {
                style = Paint.Style.STROKE
                strokeWidth = stroke
                strokeCap = Paint.Cap.ROUND
                strokeJoin = Paint.Join.ROUND
            }
        }
        layers.add(Layer(contour, ink))
    }

    init {
        when (mark) {
            DeskMark.WATCH -> {
                shape("M12 1H20V4H18V7H14V4H12Z M23 7L26 4L29 7L26 10Z",0xFFF7B673,0xFFAB5620)
                shape("M16 4A13.5 13.5 0 1 1 15.99 4Z",0xFF829394,0xFF344B50)
                shape("M16 6.1A11.4 11.4 0 1 1 15.99 6.1Z",0xFFFFFEF6,0xFFEDEADF)
                shape("M16 8V10 M16 25V27 M6.5 17.5H8.5 M23.5 17.5H25.5 M9.5 11L10.6 12.1 M21.4 22.9L22.5 24 M9.5 24L10.6 22.9 M21.4 12.1L22.5 11",0xFF5A6463,stroke=1.2f)
                shape("M11 14L16 17.5L20 16.5",0xFF263A3B,stroke=1.9f)
                shape("M14 20.5L21 9.8",0xFFC44025,stroke=1.6f)
                shape("M16 15.6A1.9 1.9 0 1 1 15.99 15.6Z",0xFFD74C32)
            }
            DeskMark.PAD -> {
                shape("M4 7Q4 5 6 5H26Q28 5 28 7V27Q28 30 25 30H7Q4 30 4 27Z",0xFFCF842D,0xFF99500E)
                shape("M4 6H28V23L22 28H6Q4 28 4 26Z",0xFFFFF1BD,0xFFF9D57B)
                shape("M4 9V6Q4 3 7 3H25Q28 3 28 6V9Z",0xFFEEAD44,0xFFD28017)
                shape("M9 2V6 M16 2V6 M23 2V6",0xFF745136,stroke=2.1f)
                shape("M9 13H23 M9 17.5H23 M9 22H17",0xFFA96D26,stroke=1.5f)
                shape("M22 28V23Q22 22 23 22H28Z",0xFFFFFFFF)
            }
            DeskMark.BOOK -> {
                shape("M5 6Q5 2 10 2H26Q28 2 28 4V29H8Q4 29 4 25Z",0xFF497F71,0xFF123B34)
                shape("M8 23H26V28H8Q4 28 4 25.5Q4 23 8 23Z",0xFFF5E6CA,0xFFFFF3DC)
                shape("M8 25H25",0xFFC3AF93,stroke=0.9f)
                shape("M4 25V6Q4 2 8 2H26Q28 2 28 4V22H8Q5 22 4 25Z",0xFF3D8876,0xFF145345)
                shape("M9 2.8V21.5",0x6613322A,stroke=1.4f)
                shape("M10 3.2V21.4",0x33FFFBDD,stroke=0.8f)
                shape("M14 8H23 M14 11H20",0xFFFFE6A9,stroke=1.5f)
                shape("M17.5 22H22V31L19.7 29L17.5 31Z",0xFFF48260,0xFFC44428)
            }
            DeskMark.WALLET -> {
                shape("M2 10Q2 6 6 6L23 3Q26 3 26 6V22H2Z",0xFF855130,0xFF4F2C1B)
                shape("M6 9L10 2L26 6L22 14Z",0xFF77B99B,0xFF2F735F)
                shape("M5 7H26Q28 7 28 9V13H5Z",0xFFFFE6B0)
                shape("M2 9Q3 10 5 10H26Q29 10 29 13V25Q29 29 25 29H6Q2 29 2 25Z",0xFFE49D5F,0xFFA6572F)
                shape("M5 13H25 M5 25.5H25",0x75FFEDC4,stroke=0.95f)
                shape("M31 15V23H22A4 4 0 0 1 22 15Z",0xFF975133,0xFF69311C)
                shape("M22.5 17A2 2 0 1 1 22.49 17Z",0xFFFFF2AC,0xFFF4B34F)
            }
            DeskMark.BADGE -> {
                shape("M6 5H26Q29 5 29 8V26Q29 29 26 29H6Q3 29 3 26V8Q3 5 6 5Z",0xFF7395AF,0xFF2D526F)
                shape("M5 11H27V25Q27 27 25 27H7Q5 27 5 25Z",0xFFFFFDF3,0xFFE7ECE9)
                shape("M12 2H20V8H12Z",0xFFD0D8CF,0xFF90A1A3)
                shape("M14 4.5H18",0xFF425867,stroke=1.4f)
                shape("M16 12.7A3.6 3.6 0 1 1 15.99 12.7Z M9 25Q9 20.7 16 20.7Q23 20.7 23 25Z",0xFF7293AE,0xFF315775)
            }
            DeskMark.HISTORY -> {
                shape("M6 5H26Q29 5 29 8V27Q29 30 26 30H6Q3 30 3 27V8Q3 5 6 5Z",0xFFF8F6EC,0xFFC9C5B7)
                shape("M3 9H29V25L27 27H5Q3 27 3 25Z",0xFFFFFFFF,0xFFFFF9EB)
                shape("M3 11V7Q3 4 6 4H26Q29 4 29 7V11Z",0xFFE66D47,0xFFAB3D25)
                shape("M9 2V7 M23 2V7",0xFF6F7776,stroke=2f)
                shape("M16 13A6.3 6.3 0 1 1 15.99 13Z",0xFF43575C)
                shape("M16 15.4V19.5L19 21",0xFFFFF4DC,stroke=1.65f)
            }
            DeskMark.LANGUAGE -> {
                shape("M16 2A14 14 0 1 1 15.99 2Z",0xFF79A5C1,0xFF284D71)
                shape("M16 4C8 9 8 23 16 28C24 23 24 9 16 4Z M5 11Q16 14 27 11 M5 21Q16 18 27 21 M4 16H28",0xFFDBF0F6,stroke=1.35f)
            }
            DeskMark.TOOLBOX -> {
                shape("M10 10V6Q10 4 12 4H20Q22 4 22 6V10",0xFF52656A,stroke=3f)
                shape("M2 16H30V25Q30 28 27 28H5Q2 28 2 25Z",0xFFD7DDDA,0xFF6F858D)
                shape("M1 17V11Q1 8 4 8H28Q31 8 31 11V17Z",0xFFE97F4D,0xFF9D4022)
                shape("M6 14H11V21H6Z M21 14H26V21H21Z",0xFFF4EBD7,0xFFCCB483)
            }
            DeskMark.SYNC -> {
                shape("M7 25A6.5 6.5 0 0 1 6 12A10 10 0 0 1 25 11A7 7 0 0 1 24 25Z",0xFF6FA6AD,0xFF24505D)
                shape("M8 16L12 12L16 16 M12 12V23 M16 19L20 23L24 19 M20 12V23",0xFFFFF8DE,stroke=1.9f)
            }
            DeskMark.FILE -> {
                shape("M4 6H13L17 10H28Q30 10 30 12V26Q30 28 28 28H4Q2 28 2 26V8Q2 6 4 6Z",0xFFB57029,0xFF8E4D1C)
                shape("M5 12H27V24H5Z",0xFFFFFEF4)
                shape("M2 17Q2 15 4 15H28Q30 15 30 17V25Q30 27 28 27H4Q2 27 2 25Z",0xFFFFCD68,0xFFE59838)
                shape("M6 20H14",0xFFFFF7DB,stroke=2f)
            }
            DeskMark.LAMP -> {
                shape("M13 25L12 21Q5 16 7 10A9.5 9.5 0 1 1 25 16Q24 19 20 21L19 25Z",0xFFFFDA74,0xFFE48A25)
                shape("M13 24H19V28H13Z M15 28H17V30H15Z",0xFF90A197,0xFF566761)
                shape("M12 14L16 18L20 14 M16 18V23",0xFFFFFBDE,stroke=1.8f)
            }
            DeskMark.BOARD -> {
                shape("M5 4H27Q30 4 30 7V25Q30 28 27 28H5Q2 28 2 25V7Q2 4 5 4Z",0xFF82928A,0xFF465853)
                shape("M4 6H28V25H4Z",0xFFEBF4ED,0xFFC4D7CD)
                shape("M9 6V25 M16 6V25 M23 6V25 M4 12H28 M4 19H28",0x70446165,stroke=0.6f)
                shape("M6 9H15V17H6Z",0xFFFFD470,0xFFE89435)
                shape("M17 14H26V22H17Z",0xFF639DB7,0xFF2F6081)
                shape("M20 17H24 M20 19H22",0xFFFEFAEA,stroke=0.9f)
            }
            DeskMark.NETWORK -> {
                shape("M5 23L16 8L27 23H5Z",0xFF4F757C,stroke=2.2f)
                shape("M16 2A5.7 5.7 0 1 1 15.99 2Z",0xFFFFCD7A,0xFFBB6E2F)
                shape("M6 17A5.5 5.5 0 1 1 5.99 17Z",0xFF73B2A6,0xFF285F53)
                shape("M26 17A5.5 5.5 0 1 1 25.99 17Z",0xFF8EBCD8,0xFF305F7F)
                shape("M14 6L15 5 M4 21L5 20 M24 21L25 20",0xCCFFFFFF,stroke=1.6f)
            }
            DeskMark.CHART -> {
                shape("M3 4H29V27H3Z",0xFFFFFEF5,0xFFDBD8C8)
                shape("M5.8 24V17H10V24Z M13.9 24V13H18.1V24Z M22 24V9H26.2V24Z",0xFF529582,0xFF19574D)
                shape("M6 14L13 9L17 10L26 4",0xFFC95131,stroke=1.8f)
            }
        }
    }

    fun draw(canvas: android.graphics.Canvas, width: Float, height: Float) {
        if (width <= 0f || height <= 0f) return
        val side = minOf(width, height)
        canvas.withSave {
            translate((width - side) * 0.5f, (height - side) * 0.5f)
            scale(side / 32f, side / 32f)
            for (i in layers.indices) {
                val layer = layers[i]
                drawPath(layer.path, layer.ink)
            }
        }
    }
}

// Decorative objects share one drawing per shape. Their labelled parent owns
// the hit area and announces state, so TalkBack does not read a caption twice.
private val deskObjects = DeskMark.values().map { mark -> lazy { DeskObjectArtwork(mark) } }

@Composable
internal fun DeskObject(mark: DeskMark, modifier: Modifier = Modifier) {
    val illustration = remember(mark) { deskObjects[mark.ordinal].value }
    Spacer(modifier.size(30.dp).drawWithCache {
        onDrawBehind { illustration.draw(drawContext.canvas.nativeCanvas, size.width, size.height) }
    })
}

// Applied inside the clipped surface. The highlights occupy only the rim;
// the rest of the page can stay opaque and free of tinted overlays.
internal fun Modifier.machinedFace(depth: Dp = 1.dp) = drawWithCache {
    val lip = depth.toPx().coerceIn(0f, size.height / 2f)
    val light = Brush.verticalGradient(
        listOf(Color.White.copy(0.115f), Color.Transparent), endY = (size.height * 0.44f).coerceAtLeast(1f))
    onDrawBehind {
        drawRect(light)
        drawRect(Color.White.copy(0.14f), size = Size(size.width, lip))
        drawRect(Color.Black.copy(0.08f), topLeft = Offset(0f, size.height - lip), size = Size(size.width, lip))
    }
}

internal fun Modifier.insetFace() = drawWithCache {
    val shadow = Brush.verticalGradient(
        listOf(Color.Black.copy(0.12f), Color.Transparent), endY = 5.dp.toPx())
    onDrawBehind {
        drawRect(shadow)
        drawRect(Color.White.copy(0.11f), topLeft = Offset(0f, size.height - 1.dp.toPx()),
            size = Size(size.width, 1.dp.toPx()))
    }
}

internal fun Modifier.paperEdge(ink: Color) = drawWithCache {
    val crease = 1.dp.toPx()
    val edge = ink.copy(alpha = 0.08f)
    onDrawBehind {
        drawRect(Color.White.copy(0.10f), size = Size(size.width, crease))
        drawRect(edge, topLeft = Offset(0f, size.height - crease), size = Size(size.width, crease))
    }
}

// Render a recessed key base and a separate bevel. The parent owns input so
// a long press, cancellation or disabled state never moves the hit target.
internal fun Modifier.keyFace(face: Color, rim: Color, radius: Dp, enabled: Boolean) = drawWithCache {
    val r = CornerRadius(radius.toPx().coerceAtMost(size.minDimension * 0.5f))
    val glint = if (!enabled) 0f else 0.075f
    val finish = Brush.verticalGradient(
        colors = listOf(Color.White.copy(glint), Color.Transparent, Color.Black.copy(glint * 0.54f)),
        endY = size.height.coerceAtLeast(1f))
    val hair = 1.dp.toPx()
    val edge = Stroke(width = hair)
    onDrawBehind {
        drawRoundRect(face, cornerRadius = r)
        if (enabled) drawRoundRect(finish, cornerRadius = r)
        if (size.minDimension > hair) {
            drawRoundRect(rim, topLeft = Offset(hair / 2f, hair / 2f),
                size = Size(size.width - hair, size.height - hair), cornerRadius = r, style = edge)
        }
    }
}

internal fun Modifier.bookBinding(ink: Color, width: Dp = 7.dp) = drawWithCache {
    val reverse = layoutDirection == androidx.compose.ui.unit.LayoutDirection.Rtl
    val band = width.toPx().coerceAtMost(size.width)
    val x = if (reverse) size.width - band else 0f
    val seamX = if (reverse) x else band
    val line = 1.dp.toPx()
    onDrawBehind {
        drawRect(ink, Offset(x, 0f), Size(band, size.height))
        drawLine(Color.Black.copy(0.13f), Offset(seamX, 0f), Offset(seamX, size.height), line)
        drawLine(Color.White.copy(0.14f), Offset(seamX + line, 0f), Offset(seamX + line, size.height), line)
    }
}

internal fun Modifier.perforatedRule(ink: Color) = drawWithCache {
    val dash = 3.dp.toPx()
    val spacing = dash * 1.9f
    val start = 12.dp.toPx()
    val limit = size.width - start
    val y = size.height - 1.dp.toPx()
    onDrawBehind {
        var x = start
        while (x < limit) {
            drawLine(ink, Offset(x, y), Offset(minOf(x + dash, limit), y), 1.dp.toPx())
            x += spacing
        }
    }
}

internal fun Modifier.memoCorner(fold: Color, under: Color, dogEar: Dp = 15.dp) = drawWithCache {
    val sizePx = dogEar.toPx().coerceAtMost(size.minDimension * 0.3f)
    val reverse = layoutDirection == androidx.compose.ui.unit.LayoutDirection.Rtl
    fun x(inset: Float) = if (reverse) inset else size.width - inset
    val paper = androidx.compose.ui.graphics.Path().apply {
        moveTo(x(sizePx), size.height)
        lineTo(x(sizePx), size.height - sizePx)
        lineTo(x(0f), size.height - sizePx)
        close()
    }
    val gap = androidx.compose.ui.graphics.Path().apply {
        moveTo(x(sizePx), size.height)
        lineTo(x(0f), size.height - sizePx)
        lineTo(x(0f), size.height)
        close()
    }
    onDrawBehind {
        drawPath(paper, fold)
        drawPath(gap, under)
    }
}

@Composable
internal fun DeskHeading(mark: DeskMark, title: String, modifier: Modifier = Modifier) {
    Row(modifier, verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(9.dp)) {
        DeskObject(mark, Modifier.size(28.dp))
        com.ofairyo.gridtimer.i18n.Text(text = title, modifier = Modifier.weight(1f, fill = false),
            style = MaterialTheme.typography.titleMedium,
            fontWeight = androidx.compose.ui.text.font.FontWeight.SemiBold)
    }
}
@Composable
internal fun <T> DeskSegments(
    options: List<T>,
    selected: T,
    accent: Color,
    label: (T) -> String,
    onSelect: (T) -> Unit
) {
    val palette = MaterialTheme.colorScheme
    val tap = rememberHapticPerformer()
    Row(Modifier.fillMaxWidth().selectableGroup()
        .clip(RoundedCornerShape(12.dp)).background(palette.surfaceContainerHighest)
        .insetFace().padding(3.dp).heightIn(min = 44.dp).height(IntrinsicSize.Min),
        horizontalArrangement = Arrangement.spacedBy(2.dp)) {
        options.forEach { option ->
            val active = option == selected
            Box(
                Modifier.weight(1f).fillMaxHeight().heightIn(min = 44.dp)
                    .clip(RoundedCornerShape(9.dp))
                    .selectable(selected = active, role = androidx.compose.ui.semantics.Role.Tab) {
                        if (!active) { tap(); onSelect(option) }
                    }
                    .then(if (active) Modifier.keyFace(palette.surface, palette.outlineVariant, 9.dp, true) else Modifier)
                    .padding(horizontal = 3.dp, vertical = 7.dp),
                contentAlignment = Alignment.Center
            ) {
                com.ofairyo.gridtimer.i18n.Text(label(option), color = if (active) accent else palette.onSurfaceVariant,
                    textAlign = androidx.compose.ui.text.style.TextAlign.Center,
                    fontWeight = if (active) androidx.compose.ui.text.font.FontWeight.Bold else androidx.compose.ui.text.font.FontWeight.Medium,
                    style = MaterialTheme.typography.labelLarge)
            }
        }
    }
}
"####;
