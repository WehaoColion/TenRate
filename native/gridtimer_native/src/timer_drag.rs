//! Timer board hit testing, hysteresis and reordering. Coordinates are in pixels.
use std::cmp::Ordering;

mod bridge;

#[derive(Clone, Copy)]
struct NativePoint {
    x: f32,
    y: f32,
}

#[derive(Clone, Copy)]
struct NativeRect {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

#[derive(Clone, Copy)]
struct TimerSlotDropTargetCandidate {
    slot_id: i32,
    bounds: NativeRect,
}

#[derive(Clone, Copy)]
struct TimerSlotInsertCandidate {
    slot_index: i32,
    bounds: NativeRect,
}

struct TimerSlotInsertIndexStabilizationResult {
    insert_index: i32,
    pending_insert_index: Option<i32>,
    pending_insert_index_since_uptime_ms: i64,
}

fn resolve_timer_slot_insert_index(
    candidates: impl Iterator<Item = TimerSlotInsertCandidate> + Clone,
    current_insert_index: i32,
    dragged_center: NativePoint,
    auto_scrolling: bool,
    now_uptime_ms: i64,
    last_switch_uptime_ms: i64,
    minimum_hysteresis_px: f32,
) -> i32 {
    if auto_scrolling && now_uptime_ms.saturating_sub(last_switch_uptime_ms) < 60 {
        return current_insert_index;
    }

    if candidates
        .clone()
        .find(|candidate| candidate.slot_index == current_insert_index)
        .map(|candidate| timer_slot_keep_bounds(candidate, minimum_hysteresis_px, auto_scrolling))
        .is_some_and(|bounds| bounds.contains(dragged_center))
    {
        return current_insert_index;
    }

    let next_candidate = candidates
        .filter(|candidate| {
            timer_slot_activation_bounds(*candidate, minimum_hysteresis_px, auto_scrolling)
                .contains(dragged_center)
        })
        .min_by(|left, right| {
            let left_distance = left.bounds.center().distance_squared_to(dragged_center);
            let right_distance = right.bounds.center().distance_squared_to(dragged_center);
            compare_f32(left_distance, right_distance)
                .then_with(|| left.slot_index.cmp(&right.slot_index))
        });

    next_candidate
        .map(|candidate| candidate.slot_index)
        .unwrap_or(current_insert_index)
}

fn stabilize_timer_slot_insert_index(
    current_insert_index: i32,
    raw_insert_index: i32,
    pending_insert_index: Option<i32>,
    pending_insert_index_since_uptime_ms: i64,
    now_uptime_ms: i64,
    hold_millis: i64,
) -> TimerSlotInsertIndexStabilizationResult {
    if raw_insert_index == current_insert_index {
        return TimerSlotInsertIndexStabilizationResult {
            insert_index: current_insert_index,
            pending_insert_index: None,
            pending_insert_index_since_uptime_ms: 0,
        };
    }

    if pending_insert_index != Some(raw_insert_index) {
        return TimerSlotInsertIndexStabilizationResult {
            insert_index: current_insert_index,
            pending_insert_index: Some(raw_insert_index),
            pending_insert_index_since_uptime_ms: now_uptime_ms,
        };
    }

    if now_uptime_ms.saturating_sub(pending_insert_index_since_uptime_ms) < hold_millis {
        return TimerSlotInsertIndexStabilizationResult {
            insert_index: current_insert_index,
            pending_insert_index,
            pending_insert_index_since_uptime_ms,
        };
    }

    TimerSlotInsertIndexStabilizationResult {
        insert_index: raw_insert_index,
        pending_insert_index: None,
        pending_insert_index_since_uptime_ms: 0,
    }
}

fn timer_slot_keep_bounds(
    candidate: TimerSlotInsertCandidate,
    minimum_hysteresis_px: f32,
    auto_scrolling: bool,
) -> NativeRect {
    candidate.bounds.inflated_by(timer_slot_hysteresis_px(
        candidate,
        minimum_hysteresis_px,
        auto_scrolling,
    ))
}

fn timer_slot_activation_bounds(
    candidate: TimerSlotInsertCandidate,
    minimum_hysteresis_px: f32,
    auto_scrolling: bool,
) -> NativeRect {
    candidate.bounds.deflated_by(timer_slot_hysteresis_px(
        candidate,
        minimum_hysteresis_px,
        auto_scrolling,
    ))
}

fn timer_slot_hysteresis_px(
    candidate: TimerSlotInsertCandidate,
    minimum_hysteresis_px: f32,
    auto_scrolling: bool,
) -> f32 {
    let base_hysteresis =
        minimum_hysteresis_px.max(candidate.bounds.width().min(candidate.bounds.height()) * 0.12);
    if auto_scrolling {
        base_hysteresis * 1.5
    } else {
        base_hysteresis
    }
}

fn reorder_timer_slot_ids(order: &mut [i32], dragged_slot_id: i32, insert_index: i32) {
    let Ok(to) = usize::try_from(insert_index) else {
        return;
    };
    if to >= order.len() {
        return;
    }
    let Some(from) = order.iter().position(|&id| id == dragged_slot_id) else {
        return;
    };
    if from < to {
        order[from..=to].rotate_left(1);
    }
    if from > to {
        order[to..=from].rotate_right(1);
    }
}

fn timer_slot_displacement_target_pairs(
    display_slot_order: &[i32],
    preview_slot_order: &[i32],
    dragged_slot_id: i32,
) -> Vec<i32> {
    if display_slot_order.len() != preview_slot_order.len()
        || display_slot_order == preview_slot_order
    {
        return Vec::new();
    }

    // Normal board IDs fit in this stack table. Preserve first-match semantics
    // for duplicates and the original lookup for sparse or imported IDs.
    let mut positions = [None; 32];
    for (index, &id) in display_slot_order.iter().enumerate() {
        if let Some(entry) = positions.get_mut(id as usize) {
            entry.get_or_insert(index);
        }
    }
    let mut pairs = Vec::new();
    for (target_index, slot_id) in preview_slot_order.iter().enumerate() {
        if *slot_id == dragged_slot_id {
            continue;
        }
        let Some(current_index) = positions
            .get(*slot_id as usize)
            .copied()
            .unwrap_or_else(|| display_slot_order.iter().position(|value| value == slot_id))
        else {
            continue;
        };
        let Some(target_slot_id) = display_slot_order.get(target_index) else {
            continue;
        };
        if current_index != target_index {
            pairs.push(*slot_id);
            pairs.push(*target_slot_id);
        }
    }
    pairs
}

fn timer_tile_auto_scroll_step(overscroll: f32, edge_size_px: f32) -> f32 {
    if overscroll == 0.0 || edge_size_px <= 0.0 {
        return 0.0;
    }

    let direction = if overscroll < 0.0 { -1.0 } else { 1.0 };
    let normalized_strength = (overscroll.abs() / edge_size_px).clamp(0.0, 1.0);
    if normalized_strength < 0.12 {
        return 0.0;
    }
    let eased_strength = ((normalized_strength - 0.12) / 0.88).clamp(0.0, 1.0);
    direction * (4.0 + 24.0 * eased_strength * eased_strength)
}

fn resolve_timer_slot_drop_target_id(
    mut candidates: Vec<TimerSlotDropTargetCandidate>,
    dragged_bounds: NativeRect,
    pointer_position: NativePoint,
    dragged_center: NativePoint,
    excluded_slot_id: i32,
) -> Option<i32> {
    candidates.retain(|item| item.slot_id != excluded_slot_id);
    if let Some(hit) = nearest_containing(&candidates, pointer_position) {
        return Some(hit.slot_id);
    }
    let column = column_aware(&candidates, pointer_position);
    column
        .filter(|item| has_row_peer(&candidates, *item))
        .map(|item| item.slot_id)
        .or_else(|| {
            largest_overlap_with(&candidates, dragged_bounds).map(|candidate| candidate.slot_id)
        })
        .or_else(|| {
            nearest_expanded_around(&candidates, pointer_position)
                .map(|candidate| candidate.slot_id)
        })
        .or_else(|| {
            nearest_containing(&candidates, dragged_center).map(|candidate| candidate.slot_id)
        })
        .or_else(|| {
            candidates
                .iter()
                .filter(|candidate| dragged_bounds.contains(candidate.bounds.center()))
                .min_by(|left, right| {
                    compare_f32(
                        left.bounds
                            .center()
                            .distance_squared_to(dragged_bounds.center()),
                        right
                            .bounds
                            .center()
                            .distance_squared_to(dragged_bounds.center()),
                    )
                })
                .map(|candidate| candidate.slot_id)
        })
        .or_else(|| column.map(|candidate| candidate.slot_id))
        .or_else(|| {
            nearest_expanded_around(&candidates, dragged_center).map(|candidate| candidate.slot_id)
        })
}

fn has_row_peer(
    candidates: &[TimerSlotDropTargetCandidate],
    candidate: TimerSlotDropTargetCandidate,
) -> bool {
    let row_center_y = candidate.bounds.center().y;
    let row_tolerance = (candidate.bounds.height() * 0.18_f32).max(1.0);
    candidates.iter().any(|other| {
        other.slot_id != candidate.slot_id
            && (other.bounds.center().y - row_center_y).abs() <= row_tolerance
    })
}

fn column_aware(
    candidates: &[TimerSlotDropTargetCandidate],
    position: NativePoint,
) -> Option<TimerSlotDropTargetCandidate> {
    let anchor_candidate = candidates.iter().min_by(|left, right| {
        compare_f32(
            left.bounds.horizontal_distance_to(position.x),
            right.bounds.horizontal_distance_to(position.x),
        )
    })?;
    let column_center_x = anchor_candidate.bounds.center().x;
    let column_tolerance = (anchor_candidate.bounds.width() * 0.18_f32).max(1.0);

    // Match a stable sort followed by first center >= y, or the last center
    // if the pointer is below the column. Equal centers keep input order.
    let mut next: Option<TimerSlotDropTargetCandidate> = None;
    let mut last: Option<TimerSlotDropTargetCandidate> = None;
    let mut count = 0;
    for &item in candidates {
        let center = item.bounds.center();
        if (center.x - column_center_x).abs() > column_tolerance {
            continue;
        }
        count += 1;
        if center.y >= position.y && next.is_none_or(|old| center.y < old.bounds.center().y) {
            next = Some(item);
        }
        if last.is_none_or(|old| center.y >= old.bounds.center().y) {
            last = Some(item);
        }
    }
    if count < 2 {
        return None;
    }
    next.or(last)
}

fn nearest_containing(
    candidates: &[TimerSlotDropTargetCandidate],
    position: NativePoint,
) -> Option<TimerSlotDropTargetCandidate> {
    candidates
        .iter()
        .copied()
        .filter(|candidate| candidate.bounds.contains(position))
        .min_by(|left, right| {
            compare_f32(
                left.bounds.center().distance_squared_to(position),
                right.bounds.center().distance_squared_to(position),
            )
        })
}

fn nearest_expanded_around(
    candidates: &[TimerSlotDropTargetCandidate],
    position: NativePoint,
) -> Option<TimerSlotDropTargetCandidate> {
    candidates
        .iter()
        .copied()
        .filter(|candidate| candidate.bounds.expanded_contains(position))
        .min_by(|left, right| {
            compare_f32(
                left.bounds.center().distance_squared_to(position),
                right.bounds.center().distance_squared_to(position),
            )
        })
}

fn largest_overlap_with(
    candidates: &[TimerSlotDropTargetCandidate],
    dragged_bounds: NativeRect,
) -> Option<TimerSlotDropTargetCandidate> {
    let minimum_coverage = 0.14_f32;
    let mut best_candidate = None;
    let mut best_coverage = 0.0_f32;
    let mut best_distance = 0.0_f32;

    for candidate in candidates.iter().copied() {
        let overlap_area = candidate.bounds.intersection_area_with(dragged_bounds);
        if overlap_area <= 0.0 {
            continue;
        }
        let coverage = overlap_area / candidate.bounds.area().min(dragged_bounds.area());
        if coverage < minimum_coverage {
            continue;
        }
        let distance = candidate
            .bounds
            .center()
            .distance_squared_to(dragged_bounds.center());
        let better_candidate = match best_candidate {
            None => true,
            Some(_) => {
                coverage > best_coverage || (coverage == best_coverage && distance < best_distance)
            }
        };
        if better_candidate {
            best_candidate = Some(candidate);
            best_coverage = coverage;
            best_distance = distance;
        }
    }

    best_candidate
}

fn compare_f32(left: f32, right: f32) -> Ordering {
    left.partial_cmp(&right).unwrap_or(Ordering::Equal)
}

impl NativePoint {
    fn from_slice(values: &[f32]) -> Option<Self> {
        if values.len() != 2 {
            return None;
        }
        Some(Self {
            x: values[0],
            y: values[1],
        })
    }

    fn distance_squared_to(self, other: Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }
}

impl NativeRect {
    fn from_slice(values: &[f32]) -> Option<Self> {
        if values.len() != 4 {
            return None;
        }
        Some(Self {
            left: values[0],
            top: values[1],
            right: values[2],
            bottom: values[3],
        })
    }

    fn width(self) -> f32 {
        self.right - self.left
    }

    fn height(self) -> f32 {
        self.bottom - self.top
    }

    fn center(self) -> NativePoint {
        NativePoint {
            x: self.left + (self.width() / 2.0),
            y: self.top + (self.height() / 2.0),
        }
    }

    fn area(self) -> f32 {
        self.width() * self.height()
    }

    fn contains(self, position: NativePoint) -> bool {
        position.x >= self.left
            && position.x <= self.right
            && position.y >= self.top
            && position.y <= self.bottom
    }

    fn inflated_by(self, distance: f32) -> Self {
        Self {
            left: self.left - distance,
            top: self.top - distance,
            right: self.right + distance,
            bottom: self.bottom + distance,
        }
    }

    fn deflated_by(self, distance: f32) -> Self {
        let safe_distance = distance.min(self.width().min(self.height()) * 0.45);
        Self {
            left: self.left + safe_distance,
            top: self.top + safe_distance,
            right: self.right - safe_distance,
            bottom: self.bottom - safe_distance,
        }
    }

    fn expanded_contains(self, position: NativePoint) -> bool {
        let horizontal_expansion = self.width() * 0.18_f32;
        let vertical_expansion = self.height() * 0.18_f32;
        let left = self.left - horizontal_expansion;
        let top = self.top - vertical_expansion;
        let right = self.right + horizontal_expansion;
        let bottom = self.bottom + vertical_expansion;
        position.x >= left && position.x <= right && position.y >= top && position.y <= bottom
    }

    fn horizontal_distance_to(self, x: f32) -> f32 {
        if x < self.left {
            self.left - x
        } else if x > self.right {
            x - self.right
        } else {
            0.0
        }
    }

    fn intersection_area_with(self, other: Self) -> f32 {
        let left = self.left.max(other.left);
        let top = self.top.max(other.top);
        let right = self.right.min(other.right);
        let bottom = self.bottom.min(other.bottom);
        let width = (right - left).max(0.0);
        let height = (bottom - top).max(0.0);
        width * height
    }

    fn translated_by(self, translation: NativePoint) -> Self {
        Self {
            left: self.left + translation.x,
            top: self.top + translation.y,
            right: self.right + translation.x,
            bottom: self.bottom + translation.y,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timer_slot_reorder_helpers_match_kotlin_logic() {
        let mut order = [1, 5, 3, 2, 6];
        reorder_timer_slot_ids(&mut order, 5, 2);
        assert_eq!(order, [1, 3, 5, 2, 6]);
        reorder_timer_slot_ids(&mut order, 5, 1);
        reorder_timer_slot_ids(&mut order, 5, -1);
        reorder_timer_slot_ids(&mut order, 7, 1);
        assert_eq!(order, [1, 5, 3, 2, 6]);
        assert_eq!(
            vec![2, 1, 3, 2],
            timer_slot_displacement_target_pairs(&[1, 2, 3, 4], &[2, 3, 1, 4], 1)
        );
        assert_eq!(0.0, timer_tile_auto_scroll_step(10.0, 104.0));
        assert!(
            timer_tile_auto_scroll_step(80.0, 104.0) > timer_tile_auto_scroll_step(20.0, 104.0)
        );
    }

    #[test]
    fn timer_insert_stabilization_matches_hold_policy() {
        let first = stabilize_timer_slot_insert_index(0, 1, None, 0, 1_000, 80);
        let second = stabilize_timer_slot_insert_index(
            first.insert_index,
            1,
            first.pending_insert_index,
            first.pending_insert_index_since_uptime_ms,
            1_079,
            80,
        );
        let committed = stabilize_timer_slot_insert_index(
            second.insert_index,
            1,
            second.pending_insert_index,
            second.pending_insert_index_since_uptime_ms,
            1_080,
            80,
        );

        assert_eq!(0, first.insert_index);
        assert_eq!(Some(1), first.pending_insert_index);
        assert_eq!(0, second.insert_index);
        assert_eq!(1, committed.insert_index);
        assert_eq!(None, committed.pending_insert_index);
    }

    #[test]
    fn timer_insert_index_uses_activation_bounds() {
        let candidates = [
            TimerSlotInsertCandidate {
                slot_index: 0,
                bounds: rect(0.0, 0.0, 100.0, 100.0),
            },
            TimerSlotInsertCandidate {
                slot_index: 1,
                bounds: rect(120.0, 0.0, 220.0, 100.0),
            },
        ];

        assert_eq!(
            0,
            super::resolve_timer_slot_insert_index(
                candidates.iter().copied(),
                0,
                point(126.0, 50.0),
                false,
                10_000,
                0,
                12.0,
            )
        );
        assert_eq!(
            1,
            super::resolve_timer_slot_insert_index(
                candidates.iter().copied(),
                0,
                point(136.0, 50.0),
                false,
                10_080,
                0,
                12.0,
            )
        );
    }

    #[test]
    fn timer_drop_target_uses_preview_translated_bounds() {
        let result = resolve_timer_slot_drop_target_id(
            vec![
                TimerSlotDropTargetCandidate {
                    slot_id: 1,
                    bounds: rect(0.0, 0.0, 100.0, 100.0),
                },
                TimerSlotDropTargetCandidate {
                    slot_id: 2,
                    bounds: rect(0.0, 0.0, 100.0, 100.0)
                        .translated_by(point(120.0, 0.0))
                        .translated_by(point(-120.0, 0.0)),
                },
                TimerSlotDropTargetCandidate {
                    slot_id: 3,
                    bounds: rect(240.0, 0.0, 340.0, 100.0),
                },
            ],
            rect(10.0, 0.0, 110.0, 100.0),
            point(56.0, 50.0),
            point(60.0, 50.0),
            1,
        );

        assert_eq!(Some(2), result);
    }

    #[test]
    fn timer_drop_target_prefers_next_tile_in_same_column() {
        let result = resolve_timer_slot_drop_target_id(
            vec![
                TimerSlotDropTargetCandidate {
                    slot_id: 1,
                    bounds: rect(0.0, 0.0, 100.0, 100.0),
                },
                TimerSlotDropTargetCandidate {
                    slot_id: 3,
                    bounds: rect(120.0, 0.0, 220.0, 100.0),
                },
                TimerSlotDropTargetCandidate {
                    slot_id: 4,
                    bounds: rect(120.0, 120.0, 220.0, 220.0),
                },
                TimerSlotDropTargetCandidate {
                    slot_id: 5,
                    bounds: rect(0.0, 120.0, 100.0, 220.0),
                },
            ],
            rect(126.0, 14.0, 226.0, 114.0),
            point(170.0, 112.0),
            point(176.0, 64.0),
            9,
        );

        assert_eq!(Some(4), result);
    }

    #[test]
    fn timer_drop_target_prefers_overlap_before_column_heuristic() {
        let result = resolve_timer_slot_drop_target_id(
            vec![
                TimerSlotDropTargetCandidate {
                    slot_id: 1,
                    bounds: rect(0.0, 0.0, 100.0, 100.0),
                },
                TimerSlotDropTargetCandidate {
                    slot_id: 3,
                    bounds: rect(120.0, 0.0, 220.0, 100.0),
                },
                TimerSlotDropTargetCandidate {
                    slot_id: 4,
                    bounds: rect(120.0, 120.0, 220.0, 220.0),
                },
            ],
            rect(126.0, 20.0, 226.0, 120.0),
            point(170.0, 112.0),
            point(176.0, 70.0),
            9,
        );

        assert_eq!(Some(3), result);
    }

    #[test]
    fn scrolling_keeps_the_slot_until_sixty_milliseconds() {
        let candidate = TimerSlotInsertCandidate {
            slot_index: 1,
            bounds: rect(0., 0., 100., 100.),
        };
        let at = |ms| {
            resolve_timer_slot_insert_index(
                std::iter::once(candidate),
                0,
                point(50., 50.),
                true,
                ms,
                100,
                12.,
            )
        };
        assert_eq!(at(159), 0);
        assert_eq!(at(160), 1);
    }

    #[test]
    fn column_ties_select_first_at_center_and_last_below() {
        let items = [4, 2, 7].map(|slot_id| TimerSlotDropTargetCandidate {
            slot_id,
            bounds: rect(0., 0., 100., 100.),
        });
        assert_eq!(column_aware(&items, point(50., 50.)).unwrap().slot_id, 4);
        assert_eq!(column_aware(&items, point(50., 51.)).unwrap().slot_id, 7);
    }
    fn point(x: f32, y: f32) -> NativePoint {
        NativePoint { x, y }
    }

    fn rect(left: f32, top: f32, right: f32, bottom: f32) -> NativeRect {
        NativeRect {
            left,
            top,
            right,
            bottom,
        }
    }
}
