// 3.0.3.153 - 表圈与刻度加强明暗层次，沿用缓存表盘和独立秒针。
// v3.0.3.70 - Allocate a timer tile transform RenderNode only while it is transformed.
// v3.0.3.69 - Keep timer readouts and moving hands on their parent grid RenderNodes.
// v2.22.30 - Stop perpetual decorative frames and isolate the dial's static face.

pub fn render(path: &str, base: &str) -> Result<String, String> {
    if path != "com/ofairyo/gridtimer/ui/GridTimerScreen.kt" {
        return Ok(base.to_owned());
    }
    let mut source = base.to_owned();
    replace_section(
        &mut source,
        "@Composable\nprivate fun rememberRunningEmphasis(",
        "@Composable\nprivate fun rememberNowState(",
        RUNNING_INDICATOR,
    )?;
    replace_section(
        &mut source,
        "@Composable\nprivate fun rememberNowState(",
        "@Composable\ninternal fun rememberCurrentTimeMillis(",
        FOREGROUND_CLOCK,
    )?;
    replace_section(
        &mut source,
        "@Composable\nprivate fun AmbientBackdrop(",
        "\n\n/*\nprivate fun MyAccountScreen(",
        BACKDROP,
    )?;
    replace_once(&mut source, "import androidx.lifecycle.LifecycleEventObserver\n",
        "import androidx.lifecycle.LifecycleEventObserver\nimport androidx.lifecycle.repeatOnLifecycle\n")?;
    replace_once(&mut source, "import androidx.compose.ui.draw.drawBehind\n",
        "import androidx.compose.ui.draw.drawBehind\nimport androidx.compose.ui.draw.drawWithCache\nimport androidx.compose.ui.text.drawText\nimport androidx.compose.ui.semantics.text as timerText\n")?;
    replace_once(
        &mut source,
        "import androidx.compose.ui.graphics.Brush\n",
        "import androidx.compose.ui.graphics.Brush\nimport androidx.compose.ui.graphics.Path\n",
    )?;
    replace_once(
        &mut source,
        "    val focusSuggestion = appData.homeFocusSuggestion()",
        "    val focusSuggestion = remember(appData.slots) { appData.homeFocusSuggestion() }",
    )?;
    replace_once(&mut source, "import androidx.compose.runtime.Composable\n",
        "import androidx.compose.runtime.Composable\nimport androidx.compose.runtime.produceState\n")?;

    // Keep elapsed time out of the cached face's parameters. A new drawWithCache
    // lambda capturing elapsedMillis would invalidate its cache every second.
    replace_section(
        &mut source,
        "@Composable\nprivate fun TimerDial(",
        "@Composable\nprivate fun rememberRunningEmphasis(",
        TIMER_DIAL,
    )?;
    Ok(source)
}

fn replace_once(source: &mut String, old: &str, new: &str) -> Result<(), String> {
    if source.matches(old).count() != 1 {
        return Err(format!(
            "responsiveness override expected exactly one {old:?}"
        ));
    }
    *source = source.replacen(old, new, 1);
    Ok(())
}

fn replace_section(source: &mut String, start: &str, end: &str, new: &str) -> Result<(), String> {
    if source.matches(start).count() != 1 || source.matches(end).count() != 1 {
        return Err(format!(
            "responsiveness override has ambiguous section {start:?}"
        ));
    }
    let from = source.find(start).unwrap();
    let to = source[from..]
        .find(end)
        .ok_or_else(|| format!("missing {end:?} after {start:?}"))?
        + from;
    source.replace_range(from..to, new);
    Ok(())
}

const RUNNING_INDICATOR: &str = r####"@Composable
private fun rememberRunningEmphasis(enabled: Boolean): State<Float> {
    // Running is a state, not an endless animation. The clock still updates each second.
    return rememberUpdatedState(if (enabled) 0.5f else 0f)
}

"####;

const FOREGROUND_CLOCK: &str = r####"@Composable
private fun rememberNowState(
    tickMillis: Long,
    enabled: Boolean = true
): MutableLongState {
    val lifecycleOwner = LocalLifecycleOwner.current
    val nowState = remember(tickMillis, enabled, lifecycleOwner) { mutableLongStateOf(System.currentTimeMillis()) }
    LaunchedEffect(tickMillis, enabled, lifecycleOwner) {
        if (!enabled) return@LaunchedEffect
        val interval = tickMillis.coerceAtLeast(1L)
        lifecycleOwner.lifecycle.repeatOnLifecycle(Lifecycle.State.STARTED) {
            while (isActive) {
                val now = System.currentTimeMillis()
                if (now / interval != nowState.longValue / interval) nowState.longValue = now
                // Align visible clocks; returning to the app reads the real timestamp.
                delay(interval - Math.floorMod(now, interval))
            }
        }
    }
    return nowState
}

@Composable
private fun rememberElapsed(slot: TimerSlot, clock: State<Long>, visible: Boolean = true): State<Long> {
    val live = visible && slot.runningSinceEpochMillis != null && !slot.isOnMicroBreak()
    return remember(slot.accumulatedMillis, slot.runningSinceEpochMillis, slot.microBreakPhase, live, clock) {
        // A paused or hidden tile never reads the shared snapshot clock.
        if (live) androidx.compose.runtime.derivedStateOf { slot.currentElapsed(clock.value) }
        else mutableLongStateOf(slot.currentElapsed(System.currentTimeMillis()))
    }
}

@Composable
private fun TimerReadout(
    elapsedMillis: State<Long>,
    compact: Boolean,
    style: TextStyle,
    modifier: Modifier = Modifier,
    measurer: androidx.compose.ui.text.TextMeasurer = androidx.compose.ui.text.rememberTextMeasurer()
) {
    val reading = remember(elapsedMillis, compact) {
        androidx.compose.runtime.derivedStateOf(androidx.compose.runtime.structuralEqualityPolicy()) {
            if (compact) formatCompactTimerDuration(elapsedMillis.value) else formatLongDuration(elapsedMillis.value)
        }
    }
    // Only a format change (e.g. crossing 100 hours) can resize a monospaced readout.
    val sample by remember(reading) {
        androidx.compose.runtime.derivedStateOf(androidx.compose.runtime.structuralEqualityPolicy()) {
            buildString { for (ch in reading.value) append(if (ch in '0'..'9') '0' else ch) }
        }
    }
    val instrument = style.instrumentStyle()
    val ink = if (style.color == Color.Unspecified) androidx.compose.material3.LocalContentColor.current else style.color
    val density = LocalDensity.current
    BoxWithConstraints(modifier = modifier) {
        val width = constraints.maxWidth
        val layout = remember(measurer, instrument, width, sample) {
            val text = androidx.compose.ui.text.AnnotatedString(sample)
            val natural = measurer.measure(
                text = text, style = instrument, softWrap = false, maxLines = 1
            )
            if (width >= natural.size.width) natural else measurer.measure(
                text = text,
                style = instrument.scaledBy((width - 1).coerceAtLeast(1).toFloat() / natural.size.width),
                softWrap = false, maxLines = 1
            )
        }
        // The badge, tile and hands observe the same clock snapshot during draw.
        // Keep actual text available to accessibility even when no layout is requested.
        Spacer(
            modifier = Modifier
                .size(with(density) { layout.size.width.toDp() }, with(density) { layout.size.height.toDp() })
                .semantics { timerText = androidx.compose.ui.text.AnnotatedString(reading.value) }
                .drawWithCache {
                    // The cache observes the formatted reading. Replaying an unchanged
                    // readout during scroll does not need another text-layout lookup.
                    val live = measurer.measure(
                        text = androidx.compose.ui.text.AnnotatedString(reading.value),
                        style = layout.layoutInput.style, softWrap = false, maxLines = 1
                    )
                    onDrawBehind { drawText(live, color = ink) }
                }
        )
    }
}

"####;

const BACKDROP: &str = r####"@Composable
private fun AmbientBackdrop(hasRunningSlots: Boolean) {
    val colors = MaterialTheme.colorScheme
    val light = colors.background.red > 0.5f
    val accent = colors.primary
    val highlight = colors.topHighlight
    val shadow = colors.depthShadow
    Spacer(
        modifier = Modifier.fillMaxSize().drawWithCache {
            val surface = Brush.verticalGradient(
                colors = listOf(
                    highlight.copy(alpha = if (light) 0.16f else 0.08f),
                    Color.Transparent,
                    shadow.copy(alpha = if (light) 0.035f else 0.08f)
                )
            )
            if (hasRunningSlots) {
                val runningGlow = Brush.radialGradient(
                    colors = listOf(accent.copy(alpha = if (light) 0.045f else 0.075f), Color.Transparent),
                    center = Offset(size.width * 0.5f, size.height * 0.82f),
                    radius = (size.minDimension * 0.7f).coerceAtLeast(1f)
                )
                onDrawBehind {
                    drawRect(surface)
                    drawRect(runningGlow)
                }
            } else {
                onDrawBehind { drawRect(surface) }
            }
        }
    )
}

"####;

const TIMER_DIAL: &str = r####"private fun timerDialSecondFraction(elapsedMillis: Long): Float =
    ((elapsedMillis % 60_000L).toFloat() / 60_000f).coerceIn(0f, 1f)

private fun timerDialOrbit(center: Offset, radius: Float, sweep: Float): Offset {
    val radians = (-90f + sweep) / 180f * PI.toFloat()
    return Offset(center.x + cos(radians) * radius, center.y + sin(radians) * radius)
}

// Four static ARGB faces at most, bounded to 2.25 MiB. Hands and clock
// reads remain on each tile. Only pixel geometry and the palette affect this layer.
private data class DialFaceKey(val bounds: Size, val inks: List<Color>)

private object DialFaceImages {
    private val images = android.util.LruCache<DialFaceKey, androidx.compose.ui.graphics.ImageBitmap>(4)

    fun paint(
        scope: androidx.compose.ui.graphics.drawscope.DrawScope,
        key: DialFaceKey,
        render: androidx.compose.ui.graphics.drawscope.DrawScope.() -> Unit
    ) {
        val bounds = key.bounds
        val w = bounds.width.toInt()
        val h = bounds.height.toInt()
        if (w !in 1..384 || h !in 1..384 || w.toFloat() != bounds.width ||
            h.toFloat() != bounds.height || android.os.Looper.myLooper() == null ||
            android.os.Looper.myLooper() != android.os.Looper.getMainLooper()) {
            scope.render()
            return
        }
        val image = images.get(key) ?: androidx.compose.ui.graphics.ImageBitmap(w, h).also { target ->
            androidx.compose.ui.graphics.drawscope.CanvasDrawScope().draw(
                scope, scope.layoutDirection, androidx.compose.ui.graphics.Canvas(target), bounds, render
            )
            images.put(key, target)
        }
        scope.drawImage(image)
    }
}

private class TimerDialTickGeometry(private val paths: List<Path>) {
    fun draw(
        scope: androidx.compose.ui.graphics.drawscope.DrawScope,
        colors: List<Color>,
        strokes: List<Stroke>
    ) {
        // DrawScope reads the paths; no consumer can modify the cached commands.
        for (tier in paths.indices) scope.drawPath(paths[tier], colors[tier], style = strokes[tier])
    }
}

private object TimerDialTickPaths {
    // Actual pixel Size is the complete key. Colors and stroke styles stay
    // outside the cache. The first valid dial draw builds geometry on demand.
    private val bySize = object : android.util.LruCache<Size, TimerDialTickGeometry>(4) {
        override fun create(size: Size): TimerDialTickGeometry = build(size)
    }

    fun forSize(size: Size): TimerDialTickGeometry? {
        if (size == Size.Unspecified ||
            !size.width.isFinite() || !size.height.isFinite() ||
            size.width <= 0f || size.height <= 0f) return null
        // Only the UI looper may share mutable platform Paths. A different
        // caller gets its own paths just as before, with no shared entry.
        val caller = android.os.Looper.myLooper()
        if (caller == null || caller != android.os.Looper.getMainLooper()) return build(size)
        return checkNotNull(bySize.get(size))
    }

    private fun build(size: Size): TimerDialTickGeometry {
        val radius = size.minDimension / 2f
        val center = Offset(size.width / 2f, size.height / 2f)
        val paths = List(4) { Path() }
        for (tick in 0 until 60) {
            val angle = tick / 60f * 2f * PI.toFloat() - PI.toFloat() / 2f
            val tier = when { tick % 15 == 0 -> 0; tick % 5 == 0 -> 1; tick % 2 == 0 -> 2; else -> 3 }
            val outside = when (tier) { 0 -> 0.76f; 1 -> 0.75f; else -> 0.735f }
            val inside = when (tier) { 0 -> 0.51f; 1 -> 0.57f; else -> 0.655f }
            val dx = cos(angle)
            val dy = sin(angle)
            paths[tier].moveTo(center.x + dx * radius * inside, center.y + dy * radius * inside)
            paths[tier].lineTo(center.x + dx * radius * outside, center.y + dy * radius * outside)
        }
        return TimerDialTickGeometry(paths)
    }
}

@Composable
private fun TimerDial(
    accent: Color,
    elapsedMillis: State<Long>,
    isRunning: Boolean,
    modifier: Modifier = Modifier
) {
    val dialTick = MaterialTheme.colorScheme.onSurface.copy(alpha = if (isRunning) 0.36f else 0.24f)
    val dialBright = MaterialTheme.colorScheme.surfaceBright
    val dialHighlight = MaterialTheme.colorScheme.topHighlight
    // Both drawings filled the exact same Box. An empty Box has the same minimum-
    // constraint size as a Box with only matchParentSize children. Keep the two
    // draw caches (face then hands) but do not measure or place those children.
    Box(modifier = TimerDialFace(accent, isRunning, modifier).drawWithCache {
        val radius = min(size.width, size.height) / 2f
        val arcRadius = radius * 0.73f
        val dialCenter = Offset(size.width / 2f, size.height / 2f)
        val arcStroke = Stroke(width = radius * 0.082f, cap = StrokeCap.Round)
        // Keep the live clock in the draw phase. A paused slot only rebuilds
        // its geometry when its saved elapsed value or the dial size changes.
        val pausedFraction = if (isRunning) 0f else timerDialSecondFraction(elapsedMillis.value)
        val pausedSweep = pausedFraction * 360f
        val pausedOrbit = if (isRunning) Offset.Zero else timerDialOrbit(dialCenter, arcRadius, pausedSweep)
        // Palette, state and dimensions can only change when this cache rebuilds.
        val arcInk = accent.copy(alpha = if (isRunning) 0.62f else 0.16f)
        val orbitInk = accent.copy(alpha = if (isRunning) 0.90f else 0.42f)
        val orbitGlint = dialBright.copy(alpha = 0.82f)
        val handInk = if (isRunning) accent else dialTick.copy(alpha = 0.56f)
        val counterweightInk = dialTick.copy(alpha = 0.28f)
        val handGlint = dialHighlight.copy(alpha = 0.46f)
        val hubShadow = accent.copy(alpha = 0.20f)
        val hubGlint = dialBright.copy(alpha = 0.62f)
        val hubInk = if (isRunning) accent else dialTick.copy(alpha = 0.45f)
        val arcOrigin = Offset(dialCenter.x - arcRadius, dialCenter.y - arcRadius)
        val arcSize = Size(arcRadius * 2f, arcRadius * 2f)
        val longTip = Offset(dialCenter.x, dialCenter.y - radius * 0.50f)
        val shortTip = Offset(dialCenter.x, dialCenter.y + radius * 0.22f)
        val glintBase = Offset(dialCenter.x, dialCenter.y - radius * 0.08f)
        val glintTip = Offset(dialCenter.x, dialCenter.y - radius * 0.46f)
        onDrawBehind {
            val secondFraction = if (isRunning) timerDialSecondFraction(elapsedMillis.value) else pausedFraction
            val sweepAngle = if (isRunning) secondFraction * 360f else pausedSweep
            val orbitCenter = if (isRunning) timerDialOrbit(dialCenter, arcRadius, sweepAngle) else pausedOrbit
            drawArc(
                color = arcInk,
                startAngle = -90f, sweepAngle = sweepAngle, useCenter = false,
                topLeft = arcOrigin,
                size = arcSize,
                style = arcStroke
            )
            drawCircle(orbitInk, radius * 0.044f, orbitCenter)
            drawCircle(orbitGlint, radius * 0.018f, orbitCenter)
            rotate(degrees = -90f + secondFraction * 360f, pivot = center) {
                drawLine(handInk, center,
                    longTip, radius * 0.046f, StrokeCap.Round)
                drawLine(counterweightInk, center,
                    shortTip, radius * 0.022f, StrokeCap.Round)
                drawLine(handGlint, glintBase,
                    glintTip, radius * 0.012f, StrokeCap.Round)
            }
            drawCircle(hubShadow, radius * 0.17f)
            drawCircle(hubGlint, radius * 0.11f)
            drawCircle(hubInk, radius * 0.075f)
        }
    })
}

@Composable
private fun TimerDialFace(accent: Color, isRunning: Boolean, modifier: Modifier): Modifier {
    val colors = MaterialTheme.colorScheme
    val outer = if (isRunning) accent.copy(alpha = 0.24f) else colors.outline.copy(alpha = 0.18f)
    val tickColor = colors.onSurface.copy(alpha = if (isRunning) 0.36f else 0.24f)
    val surface = colors.surface.copy(alpha = 0.97f)
    val bright = colors.surfaceBright
    val inner = colors.surfaceContainerLow
    val highlight = colors.topHighlight
    val chrome = colors.chrome
    val shadow = colors.depthShadow.copy(alpha = if (isRunning) 0.16f else 0.10f)
    return modifier.drawWithCache {
        val radius = size.minDimension / 2f
        val center = Offset(size.width / 2f, size.height / 2f)
        val bezel = Brush.radialGradient(
            0f to bright, 0.48f to surface, 0.77f to surface,
            0.82f to chrome, 0.87f to bright, 0.95f to chrome, 1f to shadow.copy(alpha = 0.58f),
            center = Offset(center.x - radius * 0.027f, center.y - radius * 0.032f),
            radius = radius.coerceAtLeast(1f)
        )
        val tickGeometry = TimerDialTickPaths.forSize(size)
        val strokes = listOf(0.046f, 0.031f, 0.018f, 0.014f).map { Stroke(radius * it, cap = StrokeCap.Round) }
        val tickColors = listOf(
            if (isRunning) accent.copy(alpha = 0.94f) else tickColor.copy(alpha = 0.78f),
            tickColor.copy(alpha = if (isRunning) 0.65f else 0.56f),
            tickColor.copy(alpha = 0.36f), tickColor.copy(alpha = 0.30f)
        )
        val bezelRimStroke = Stroke(radius * 0.02f)
        val outerRingStroke = Stroke(radius * 0.11f)
        val innerRimStroke = Stroke(radius * 0.012f)
        val minuteRingStroke = Stroke(radius * 0.07f)
        val rimGlint = highlight.copy(alpha = 0.32f)
        val faceSurface = surface.copy(alpha = 0.98f)
        val faceInner = inner.copy(alpha = 0.92f)
        val rimShade = shadow.copy(alpha = 0.16f)
        val minuteTrack = tickColor.copy(alpha = 0.08f)
        val faceKey = DialFaceKey(size, listOf(
            bright, surface, chrome, shadow, outer, rimGlint, faceSurface,
            faceInner, rimShade, minuteTrack
        ) + tickColors)
        onDrawBehind {
            DialFaceImages.paint(this, faceKey) {
                drawCircle(bezel, radius * 0.94f)
                drawCircle(rimGlint, radius * 0.94f, style = bezelRimStroke)
                drawCircle(outer, radius * 0.82f, style = outerRingStroke)
                drawCircle(faceSurface, radius * 0.62f)
                drawCircle(faceInner, radius * 0.62f * 0.82f)
                drawCircle(rimShade, radius * 0.62f, style = innerRimStroke)
                tickGeometry?.draw(this, tickColors, strokes)
                drawCircle(minuteTrack, radius * 0.73f, style = minuteRingStroke)
            }
        }
    }
}

"####;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_screen_stops_idle_frames_without_removing_live_time() {
        let base = crate::kotlin_sources::SOURCES
            .iter()
            .find(|s| s.path.ends_with("/GridTimerScreen.kt"))
            .unwrap();
        let previous =
            crate::android_performance_override::render(base.path, base.contents).unwrap();
        let screen = render(base.path, &previous).unwrap();
        assert!(!screen.contains("emphasis.animateTo("));
        assert!(!screen.contains("emphasis.snapTo("));
        assert!(screen.contains("repeatOnLifecycle(Lifecycle.State.STARTED)"));
        assert!(screen.contains("enabled = tickEnabled && activeSlots.isNotEmpty()"));
        let readout = screen
            .split("private fun TimerReadout(")
            .nth(1)
            .unwrap()
            .split("@Composable\nprivate fun TimerDial(")
            .next()
            .unwrap();
        assert!(!readout.contains(".graphicsLayer { }"));
        let dial = screen
            .split("private fun TimerDial(")
            .nth(1)
            .unwrap()
            .split("@Composable\nprivate fun TimerDialFace(")
            .next()
            .unwrap();
        assert!(!dial.contains(".graphicsLayer { }"));
        assert!(screen.contains("visualAlpha != 1f || tileLift != 0f || tileScale != 1f"));
        assert!(screen.contains("neutralSurfaceModifier.graphicsLayer"));
        let face = screen
            .split("private fun TimerDialFace(")
            .nth(1)
            .unwrap()
            .split("@Composable")
            .next()
            .unwrap();
        assert!(!face.contains("elapsedMillis"));
        assert!(
            face.find("TimerDialTickPaths.forSize(size)").unwrap()
                < face.find("onDrawBehind").unwrap()
        );
        assert!(!face.contains("Path()") && !face.contains("cos(angle)"));
        assert!(screen.contains("testTag(\"slot_timer_toggle_${slot.id}\")"));
    }

    #[test]
    fn readout_layout_is_observed_in_the_cache_builder_not_the_draw_callback() {
        let base = crate::kotlin_sources::SOURCES
            .iter()
            .find(|s| s.path.ends_with("/GridTimerScreen.kt"))
            .unwrap();
        let previous = crate::android_performance_override::render(base.path, base.contents).unwrap();
        let screen = render(base.path, &previous).unwrap();
        let readout = screen.split_once("private fun TimerReadout(").unwrap().1
            .split_once("\n}\n").unwrap().0;
        let (sizing, cached) = readout.split_once(".drawWithCache {").unwrap();
        assert!(sizing.contains(".semantics { timerText = androidx.compose.ui.text.AnnotatedString(reading.value) }"));
        assert!(sizing.contains("layout.size.width.toDp()"));
        assert!(sizing.contains("layout.size.height.toDp()"));
        let (build, draw) = cached.split_once("onDrawBehind {").unwrap();
        assert_eq!(build.matches("measurer.measure(").count(), 1);
        assert!(build.contains("text = androidx.compose.ui.text.AnnotatedString(reading.value)"));
        assert!(build.contains("style = layout.layoutInput.style, softWrap = false, maxLines = 1"));
        assert_eq!(draw.split_once('}').unwrap().0.trim(), "drawText(live, color = ink)");
    }

    #[test]
    fn board_tiles_share_a_bounded_measurer_and_keep_their_clock_and_geometry() {
        let base = crate::kotlin_sources::SOURCES.iter()
            .find(|s| s.path.ends_with("/GridTimerScreen.kt")).unwrap();
        let previous = crate::android_performance_override::render(base.path, base.contents).unwrap();
        let screen = render(base.path, &previous).unwrap();
        assert_eq!(screen.matches("val tileTextMeasurer = androidx.compose.ui.text.rememberTextMeasurer(cacheSize = 16)").count(), 1);
        assert_eq!(screen.matches("textMeasurer = tileTextMeasurer,").count(), 2); // cell and drag overlay
        // Both widths place the same measured text and live dial. Check that
        // neither path constructs a separate measurer or drops the clock.
        let body = screen.split_once("private fun TimerTile(").unwrap().1
            .split_once("private fun TimerTileBodyText(").unwrap().0;
        assert_eq!(body.matches("textMeasurer = textMeasurer,").count(), 1);
        assert_eq!(body.matches("elapsedMillis = elapsedMillis").count(), 2); // text and dial
        assert!(!body.contains("rememberTextMeasurer("));
        assert_eq!(screen.matches("measurer = textMeasurer,").count(), 1);
        let icon = screen.split_once("internal fun BalancedIcon(").unwrap().1
            .split_once("private fun opticalIconScale(").unwrap().0;
        for token in ["modifier.size(size)", "Modifier.fillMaxSize(0.88f)", "opticalScale == 1f -> Modifier",
            "contentDescription != null -> Modifier.graphicsLayer", "scaleX = opticalScale", "scaleY = opticalScale",
            "scale(opticalScale, pivot = center) { this@drawWithContent.drawContent() }",
            "contentDescription = contentDescription", "imageVector = imageVector", "tint = tint"] {
            assert!(icon.contains(token), "{token}");
        }
        assert_eq!(icon.matches("graphicsLayer").count(), 1);
    }

    #[test]
    fn dial_draws_both_cached_passes_on_one_empty_box_in_painter_order() {
        let (_, component) = TIMER_DIAL.split_once("private fun TimerDial(\n").unwrap();
        let (hands, face) = component.split_once("private fun TimerDialFace(").unwrap();
        // Empty Box and the old Box containing only matchParentSize children both
        // occupy the incoming minimum width and height. Caller layout modifiers
        // are outermost; the face must draw its content (the hands) afterwards.
        assert_eq!(hands.matches("Box(modifier = ").count(), 1);
        assert!(hands.contains("Box(modifier = TimerDialFace(accent, isRunning, modifier).drawWithCache {"));
        assert!(hands.trim_end().ends_with("@Composable"));
        assert!(hands.contains("\n    })\n}"));
        assert!(!hands.contains("Modifier.matchParentSize()") && !hands.contains("Spacer("));
        assert!(face.contains("modifier: Modifier): Modifier {"));
        assert!(face.contains("return modifier.drawWithCache {"));
        for pass in [hands, face] {
            assert_eq!(pass.matches(".drawWithCache {").count(), 1);
            assert_eq!(pass.matches("onDrawBehind {").count(), 1);
            assert!(!pass.contains("graphicsLayer") && !pass.contains("drawWithContent"));
        }
    }


    #[test]
    fn dial_redraw_reuses_exact_palette_and_local_hand_endpoints() {
        let (_, component) = TIMER_DIAL.split_once("private fun TimerDial(\n").unwrap();
        let (hands, face) = component.split_once("private fun TimerDialFace(").unwrap();
        let (hand_cache, hand_draw) = hands.split_once("onDrawBehind {").unwrap();
        let (face_cache, face_draw) = face.split_once("onDrawBehind {").unwrap();
        for (cache, draw, bindings) in [
            (hand_cache, hand_draw, &[
                ("arcInk", "accent.copy(alpha = if (isRunning) 0.62f else 0.16f)"),
                ("orbitInk", "accent.copy(alpha = if (isRunning) 0.90f else 0.42f)"),
                ("orbitGlint", "dialBright.copy(alpha = 0.82f)"),
                ("handInk", "if (isRunning) accent else dialTick.copy(alpha = 0.56f)"),
                ("counterweightInk", "dialTick.copy(alpha = 0.28f)"),
                ("handGlint", "dialHighlight.copy(alpha = 0.46f)"),
                ("hubShadow", "accent.copy(alpha = 0.20f)"),
                ("hubGlint", "dialBright.copy(alpha = 0.62f)"),
                ("hubInk", "if (isRunning) accent else dialTick.copy(alpha = 0.45f)"),
                ("arcOrigin", "Offset(dialCenter.x - arcRadius, dialCenter.y - arcRadius)"),
                ("arcSize", "Size(arcRadius * 2f, arcRadius * 2f)"),
                ("longTip", "Offset(dialCenter.x, dialCenter.y - radius * 0.50f)"),
                ("shortTip", "Offset(dialCenter.x, dialCenter.y + radius * 0.22f)"),
                ("glintBase", "Offset(dialCenter.x, dialCenter.y - radius * 0.08f)"),
                ("glintTip", "Offset(dialCenter.x, dialCenter.y - radius * 0.46f)"),
            ][..]),
            (face_cache, face_draw, &[
                ("rimGlint", "highlight.copy(alpha = 0.32f)"),
                ("faceSurface", "surface.copy(alpha = 0.98f)"),
                ("faceInner", "inner.copy(alpha = 0.92f)"),
                ("rimShade", "shadow.copy(alpha = 0.16f)"),
                ("minuteTrack", "tickColor.copy(alpha = 0.08f)"),
            ][..]),
        ] {
            assert!(!draw.contains(".copy(alpha"));
            for (name, value) in bindings {
                assert!(cache.contains(&format!("val {name} = {value}")), "{name} palette or geometry");
                assert_eq!(draw.matches(name).count(), 1, "{name} should be consumed once");
            }
        }
        assert!(hand_draw.contains("if (isRunning) timerDialSecondFraction(elapsedMillis.value)"));
        assert!(hand_draw.contains("rotate(degrees = -90f + secondFraction * 360f, pivot = center)"));
    }

    #[test]
    fn timer_face_reuses_its_four_size_dependent_outline_strokes() {
        let face = TIMER_DIAL.split_once("private fun TimerDialFace(").unwrap().1;
        let (build, draw) = face.split_once("onDrawBehind {").unwrap();
        for (style, width) in [
            ("bezelRimStroke", "0.02f"),
            ("outerRingStroke", "0.11f"),
            ("innerRimStroke", "0.012f"),
            ("minuteRingStroke", "0.07f"),
        ] {
            assert!(build.contains(&format!("val {style} = Stroke(radius * {width})")));
            assert_eq!(draw.matches(&format!("style = {style}")).count(), 1);
        }
        assert!(!draw.contains("Stroke("));
        assert_eq!(draw.matches("drawCircle(").count(), 7);
        assert_eq!(draw.matches("tickGeometry?.draw(").count(), 1);
    }

    #[test]
    fn timer_dial_shares_only_exact_size_static_geometry() {
        let geometry = TIMER_DIAL
            .split("private object TimerDialTickPaths")
            .nth(1)
            .unwrap()
            .split("@Composable")
            .next()
            .unwrap();
        for fragment in [
            "android.util.LruCache<Size, TimerDialTickGeometry>(4)",
            "override fun create(size: Size): TimerDialTickGeometry = build(size)",
            "size == Size.Unspecified",
            "!size.width.isFinite() || !size.height.isFinite()",
            "size.width <= 0f || size.height <= 0f",
            "caller == null || caller != android.os.Looper.getMainLooper()",
            "checkNotNull(bySize.get(size))",
            "val paths = List(4) { Path() }",
            "for (tick in 0 until 60)",
            "val angle = tick / 60f * 2f * PI.toFloat() - PI.toFloat() / 2f",
            "val dx = cos(angle)",
            "val dy = sin(angle)",
            "center.x + dx * radius * inside",
            "center.y + dy * radius * inside",
            "center.x + dx * radius * outside",
            "center.y + dy * radius * outside",
        ] {
            assert!(geometry.contains(fragment), "{fragment}");
        }
        for excluded in ["elapsedMillis", "accent", "isRunning", "MaterialTheme", "graphicsLayer"] {
            assert!(!geometry.contains(excluded), "{excluded}");
        }
        assert_eq!(geometry.matches("cos(angle)").count(), 1);
        assert_eq!(geometry.matches("sin(angle)").count(), 1);
        let key_lookup = geometry.find("checkNotNull(bySize.get(size))").unwrap();
        assert!(geometry.find("size.width <= 0f").unwrap() < key_lookup);
        assert!(geometry.find("Looper.getMainLooper()").unwrap() < key_lookup);
        assert!(TIMER_DIAL.contains("private class TimerDialTickGeometry(private val paths: List<Path>)"));
        assert!(TIMER_DIAL.contains("scope.drawPath(paths[tier], colors[tier], style = strokes[tier])"));
        assert!(TIMER_DIAL.contains("tickGeometry?.draw(this, tickColors, strokes)"));
        assert!(TIMER_DIAL.contains("((elapsedMillis % 60_000L).toFloat() / 60_000f).coerceIn(0f, 1f)"));
    }

    #[test]
    fn paused_dial_caches_orbit_without_subscribing_live_cache_to_clock() {
        let dial = TIMER_DIAL.split_once("private fun TimerDial(\n").unwrap().1
            .split_once("private fun TimerDialFace(").unwrap().0;
        let (build, draw) = dial.split_once("onDrawBehind {").unwrap();
        assert_eq!(build.matches("elapsedMillis.value").count(), 1);
        assert!(build.contains("if (isRunning) 0f else timerDialSecondFraction(elapsedMillis.value)"));
        assert!(build.contains("if (isRunning) Offset.Zero else timerDialOrbit(dialCenter, arcRadius, pausedSweep)"));
        assert!(build.contains("Offset(size.width / 2f, size.height / 2f)"));
        assert!(build.contains("val arcStroke = Stroke(width = radius * 0.082f, cap = StrokeCap.Round)"));
        assert_eq!(draw.matches("elapsedMillis.value").count(), 1);
        assert!(draw.contains("if (isRunning) timerDialSecondFraction(elapsedMillis.value) else pausedFraction"));
        assert!(draw.contains("if (isRunning) timerDialOrbit(dialCenter, arcRadius, sweepAngle) else pausedOrbit"));
        assert!(!draw.contains("Stroke("));
        assert!(draw.contains("style = arcStroke"));
        assert_eq!(draw.matches("drawArc(").count(), 1);
        assert_eq!(draw.matches("drawLine(").count(), 3);
        assert_eq!(draw.matches("drawCircle(").count(), 5);
    }

    #[test]
    fn timer_strip_reuses_the_original_gradient_and_idle_backdrop_skips_unused_brush() {
        let base = crate::kotlin_sources::SOURCES.iter()
            .find(|entry| entry.path.ends_with("/GridTimerScreen.kt")).unwrap();
        let previous = crate::android_performance_override::render(base.path, base.contents).unwrap();
        let actual = render(base.path, &previous).unwrap();
        let (before, after) = actual.split_once("val pulse = runningHighlight.value").unwrap();
        assert!(before.trim_end().ends_with(".drawWithCache {"));
        let (cache, _) = after.split_once("onDrawBehind { drawRect(brush = stripBrush) }").unwrap();
        assert_eq!(cache.matches("Brush.horizontalGradient(").count(), 1);
        assert_eq!(cache.matches("Color.Transparent").count(), 2);
        assert!(cache.contains("categoryAccent.copy(alpha = 0.16f + pulse * 0.24f)"));
        let (_, running) = BACKDROP.split_once("if (hasRunningSlots) {").unwrap();
        let (active, idle) = running.split_once("} else {").unwrap();
        assert_eq!(active.matches("Brush.radialGradient(").count(), 1);
        assert!(active.contains("drawRect(surface)\n                    drawRect(runningGlow)"));
        assert!(!idle.contains("radialGradient"));
        assert!(idle.contains("onDrawBehind { drawRect(surface) }"));
    }

    #[test]
    fn stale_or_double_applied_screen_override_is_rejected() {
        assert!(render(
            "com/ofairyo/gridtimer/ui/GridTimerScreen.kt",
            "changed template"
        )
        .is_err());
        assert_eq!(render("unrelated.kt", "original").unwrap(), "original");
    }
}
