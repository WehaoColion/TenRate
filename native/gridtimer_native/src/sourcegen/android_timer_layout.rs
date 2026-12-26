// v2.22.43 - Keep pause controls and timer geometry stable across state changes.
const SCREEN: &str = "com/ofairyo/gridtimer/ui/GridTimerScreen.kt";

fn replace(source: &mut String, old: &str, new: &str) -> Result<(), String> {
    if source.matches(old).count() != 1 {
        return Err(format!("timer layout anchor changed: {old}"));
    }
    *source = source.replacen(old, new, 1);
    Ok(())
}

fn section(
    source: &mut String,
    start: &str,
    end: &str,
    edit: impl FnOnce(&mut String) -> Result<(), String>,
) -> Result<(), String> {
    let begin = source.find(start).ok_or("timer layout section missing")?;
    let finish = source[begin..]
        .find(end)
        .map(|offset| begin + offset)
        .ok_or("timer layout section end missing")?;
    let mut part = source[begin..finish].to_owned();
    edit(&mut part)?;
    source.replace_range(begin..finish, &part);
    Ok(())
}

pub fn render(path: &str, base: &str) -> Result<String, String> {
    if path != SCREEN {
        return Ok(base.to_owned());
    }
    let mut source = base.to_owned();
    // Foundation's lambda offset uses placeRelativeWithLayer even at (0, 0).
    // Retain the layout node and animation; only a displaced tile needs that
    // extra layer. Read the animated pixel value in placement, not composition.
    replace(
        &mut source,
        "import androidx.compose.ui.unit.IntOffset\n",
        "import androidx.compose.ui.layout.layout\nimport androidx.compose.ui.unit.IntOffset\n",
    )?;
    section(
        &mut source,
        "private fun TimerTile(\n",
        "private fun TimerTileBodyText(\n",
        |tile| {
            replace(tile,
                r####"                                testTag = "slot_quick_actions_${slot.id}","####,
                r####"                                testTag = "slot_quick_actions_${slot.id}",
                                releaseIdleLiftLayer = true,"####,
            )?;
            replace(
                tile,
                "    val animatedPreviewOffset by animateIntOffsetAsState(",
                "    val animatedPreviewOffset = animateIntOffsetAsState(",
            )?;
            replace(
                tile,
                "    val positionedModifier = modifier.offset { animatedPreviewOffset }",
                r#"    val previewPlacement = remember(animatedPreviewOffset) {
        Modifier.layout { measurable, constraints ->
            val placeable = measurable.measure(constraints)
            layout(placeable.width, placeable.height) {
                // The target may already be zero while a tile is springing back.
                val px = animatedPreviewOffset.value
                if (px == IntOffset.Zero) {
                    placeable.placeRelative(0, 0)
                } else {
                    placeable.placeRelativeWithLayer(px.x, px.y)
                }
            }
        }
    }
    val positionedModifier = modifier.then(previewPlacement)"#,
            )
        },
    )?;
    section(
        &mut source,
        "private fun ChromeIconButton(\n",
        "private fun SlotBadge(",
        |button| {
            replace(button,
                r####"    testTag: String? = null,"####,
                r####"    testTag: String? = null,
    releaseIdleLiftLayer: Boolean = false,"####,
            )?;
            // Grid quick actions already have a press lift. Avoid computing
            // and rasterizing another shadow on every resting tile.
            replace(button,
                "    val shadow by animateDpAsState(",
                "    val shadow = if (releaseIdleLiftLayer) 0.dp else animateDpAsState(",
            )?;
            replace(button,
                "label = \"chrome-icon-button-shadow\"\n    )",
                "label = \"chrome-icon-button-shadow\"\n    ).value",
            )?;
            replace(button,
                r####"    val lift by animateFloatAsState("####,
                r####"    val lift = animateFloatAsState("####,
            )?;
            replace(button,
                r####"            .graphicsLayer { translationY = lift }"####,
                r####"            .then(if (!releaseIdleLiftLayer) Modifier.graphicsLayer { translationY = lift.value }
                else remember(lift) {
                    // The same layout and click nodes survive press, cancel and rebound.
                    // Only crossing zero invalidates placement; motion updates the layer.
                    val moving = androidx.compose.runtime.derivedStateOf(androidx.compose.runtime.structuralEqualityPolicy()) {
                        lift.value != 0f
                    }
                    Modifier.layout { measurable, constraints ->
                        val child = measurable.measure(constraints)
                        layout(child.width, child.height) {
                            if (moving.value) child.placeWithLayer(0, 0) { translationY = lift.value }
                            else child.place(0, 0)
                        }
                    }
                })"####,
            )
        },
    )?;
    replace(
        &mut source,
        "modifier = Modifier.animateItemPlacement(animationSpec = timerTilePlacementAnimation),",
        "// Placement motion belongs to an explicit reorder, not a timer state update.\n                    modifier = if (dragSession != null || pendingCommittedSlotOrder != null) {\n                        Modifier.animateItem(
                            fadeInSpec = null,
                            placementSpec = timerTilePlacementAnimation,
                            fadeOutSpec = null
                        )\n                    } else {\n                        Modifier\n                    },",
    )?;
    section(
        &mut source,
        "private fun DetailActionDock(\n",
        "@Composable\ninternal fun SectionCard(",
        |part| {
            replace(part,
                "text = if (isRunning) \"点击即可暂停并保存本次记录\" else \"点击即可开始，让这个格子进入计时\",",
                "text = if (isRunning) \"正在计时\" else if (canArchive) \"已暂停\" else \"待开始\",")?;
            replace(
                part,
                r####"            if (canArchive) {
                PhysicalButton(
                    label = "归档",
                    icon = Icons.Rounded.Archive,
                    accent = MaterialTheme.colorScheme.secondary,
                    filled = false,
                    modifier = Modifier.fillMaxWidth(),
                    onClick = onArchive
                )
            }"####,
                r####"            // Keep the dock height and primary hit target stable when pausing.
            PhysicalButton(
                label = "归档",
                icon = Icons.Rounded.Archive,
                accent = MaterialTheme.colorScheme.secondary,
                filled = false,
                modifier = Modifier.fillMaxWidth(),
                enabled = canArchive,
                onClick = onArchive
            )"####,
            )
        },
    )?;
    section(
        &mut source,
        "private fun DetailHeroCard(\n",
        "@Composable\nprivate fun DetailActionDock(",
        |part| {
            // Both responsive layouts reserve the same two-line status area.
            if part.matches("text = statusLine,").count() != 2 {
                return Err("detail status anchors changed".to_owned());
            }
            *part = part.replace("text = statusLine,", "text = statusLine,\n                        minLines = 2,\n                        maxLines = 2,\n                        overflow = TextOverflow.Ellipsis,");
            replace(
                part,
                r####"                if (canArchive) {
                    MiniChromeBadge(
                        label = "可归档",
                        accent = MaterialTheme.colorScheme.secondary
                    )
                }
"####,
                "",
            )
        },
    )?;
    // Overview expansion has its own AnimatedVisibility. Do not spring the entire
    // header while the background statistics and running state arrive separately.
    replace(
        &mut source,
        "                    .animateContentSize(animationSpec = headerResizeSpring)\n",
        "",
    )?;
    replace(
        &mut source,
        "            text = heroDescription,\n            maxLines = if (compactLayout) 2 else Int.MAX_VALUE,",
        "            text = heroDescription,\n            minLines = if (compactLayout) 2 else 1,\n            maxLines = if (compactLayout) 2 else Int.MAX_VALUE,",
    )?;
    section(
        &mut source,
        "internal fun MiniChromeBadge(",
        "@Composable\ninternal fun MiniChromeIconBadge(",
        |part| {
            replace(part,
            "                fontWeight = FontWeight.Medium\n",
            "                fontWeight = FontWeight.Medium,\n                fontFeatureSettings = \"tnum\"\n")
        },
    )?;
    // Header action badges require translation only while pressed or rebounding.
    // Keep their layout and input nodes mounted, dropping the identity layer at rest.
    section(
        &mut source,
        "internal fun MiniChromeIconBadge(\n",
        "internal fun shouldDismissTimerDetailDrag(\n",
        |badge| {
            replace(badge,
                "    val lift by animateFloatAsState(",
                "    val lift = animateFloatAsState(",
            )?;
            replace(badge,
                "            .graphicsLayer { translationY = lift }",
                r#"            .then(if (testTag != "home_header_history" && testTag != "home_header_theme")
                Modifier.graphicsLayer { translationY = lift.value }
                else remember(lift) {
                    val moving = androidx.compose.runtime.derivedStateOf(androidx.compose.runtime.structuralEqualityPolicy()) {
                        lift.value != 0f
                    }
                    Modifier.layout { measurable, constraints ->
                        val child = measurable.measure(constraints)
                        layout(child.width, child.height) {
                            if (moving.value) child.placeWithLayer(0, 0) { translationY = lift.value }
                            else child.place(0, 0)
                        }
                    }
                })"#,
            )
        },
    )?;
    Ok(source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_header_actions_preserve_press_rebound_and_input() {
        let input = crate::android_timer_latency::tests::rendered(SCREEN);
        let output = render(SCREEN, &input).unwrap();
        let badge = output.split_once("internal fun MiniChromeIconBadge(\n").unwrap().1
            .split_once("internal fun shouldDismissTimerDetailDrag(\n").unwrap().0;
        for required in [
            "val lift = animateFloatAsState(",
            "targetValue = if (pressed) 1.5f else 0f",
            "animationSpec = componentPressSpring",
            "if (testTag != \"home_header_history\" && testTag != \"home_header_theme\")",
            "val child = measurable.measure(constraints)",
            "layout(child.width, child.height)",
            "if (moving.value) child.placeWithLayer(0, 0) { translationY = lift.value }",
            "else child.place(0, 0)",
        ] { assert!(badge.contains(required), "{required}"); }
        assert_eq!(badge.matches(".clickable(").count(), 1);
    }

    #[test]
    fn idle_lift_elision_is_only_for_board_quick_actions() {
        let input = crate::android_timer_latency::tests::rendered(SCREEN);
        let output = render(SCREEN, &input).unwrap();
        let tile = output.split_once("private fun TimerTile(").unwrap().1
            .split_once("private fun TimerTileBodyText(").unwrap().0;
        assert_eq!(output.matches("releaseIdleLiftLayer = true").count(), 1);
        assert!(tile.contains("testTag = \"slot_quick_actions_${slot.id}\",\n                                releaseIdleLiftLayer = true,"));
        let button = output.split_once("private fun ChromeIconButton(").unwrap().1
            .split_once("private fun SlotBadge(").unwrap().0;
        for anchor in [
            "releaseIdleLiftLayer: Boolean = false",
            "val lift = animateFloatAsState(", "targetValue = if (pressed) 2f else 0f",
            "animationSpec = componentPressSpring", ".size(44.dp)",
            "if (!releaseIdleLiftLayer) Modifier.graphicsLayer { translationY = lift.value }",
            "else remember(lift)", "lift.value != 0f", "if (moving.value) child.placeWithLayer(0, 0) { translationY = lift.value }",
            "else child.place(0, 0)", "shadowElevation = shadow",
        ] { assert!(button.contains(anchor), "{anchor}"); }
        assert_eq!(button.matches(".clickable(").count(), 1);
        assert!(button.find("else child.place(0, 0)").unwrap() < button.find(".clickable(").unwrap());
    }

    #[test]
    fn tile_preview_keeps_relative_placement_but_skips_the_idle_layer() {
        let input = crate::android_timer_latency::tests::rendered(SCREEN);
        let output = render(SCREEN, &input).unwrap();
        assert_eq!(output.matches("import androidx.compose.ui.layout.layout\n").count(), 1);
        let tile = output.split_once("private fun TimerTile(").unwrap().1
            .split_once("private fun TimerTileBodyText(").unwrap().0;
        assert!(!tile.contains("modifier.offset {"));
        assert_eq!(tile.matches("animatedPreviewOffset.value").count(), 1);
        for required in [
            "IntOffset(previewOffset.x.roundToInt(), previewOffset.y.roundToInt())",
            "val animatedPreviewOffset = animateIntOffsetAsState(",
            "targetValue = previewOffsetTarget",
            "animationSpec = placementAnimationSpec",
            "val previewPlacement = remember(animatedPreviewOffset)",
            "val placeable = measurable.measure(constraints)",
            "layout(placeable.width, placeable.height) {",
            "val positionedModifier = modifier.then(previewPlacement)",
            "positionedModifier.then(interactiveSurfaceModifier)",
            "Box(modifier = positionedModifier)",
        ] {
            assert!(tile.contains(required), "{required}");
        }
        let placement = tile.split_once("layout(placeable.width, placeable.height) {").unwrap().1
            .split_once("val positionedModifier").unwrap().0;
        let steps: Vec<_> = placement.lines().map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with("//")).take(6).collect();
        assert_eq!(steps, [
            "val px = animatedPreviewOffset.value",
            "if (px == IntOffset.Zero) {",
            "placeable.placeRelative(0, 0)",
            "} else {",
            "placeable.placeRelativeWithLayer(px.x, px.y)",
            "}",
        ]);
    }
}
