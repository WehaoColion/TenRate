//! One read-only projection for the timer dashboard, tile menu and details.
//! Indices are relative to the immutable input snapshot. Never store them on disk.
use std::collections::{BTreeMap, VecDeque};
use std::ops::Range;

const RECENT_LIMIT: usize = 20;

#[derive(Default)]
struct Slot {
    count: usize,
    archived: usize,
    peak: Option<usize>,
    today_millis: i64,
    today_count: usize,
    first_today: Option<usize>,
    recent: VecDeque<usize>,
    // Inclusive, valid only while recent is full. This avoids dereferencing
    // a per-slot buffer and the history array for every older record.
    cutoff: i64,
}

impl Slot {
    #[inline]
    fn record<const REVERSE: bool>(&mut self, index: usize, ended: &[i64], durations: &[i64]) {
        self.count += 1;
        // The first input row wins equal durations, regardless of scan order.
        if self.peak.is_none_or(|old| {
            if REVERSE { durations[index] >= durations[old] } else { durations[index] > durations[old] }
        }) {
            self.peak = Some(index);
        }
        if REVERSE {
            // Strictly increasing timestamps were verified before reversing.
            if self.recent.len() < RECENT_LIMIT {
                self.recent.push_back(index);
            }
            return;
        }
        // Ties must keep input order, including at the cutoff. Histories are
        // usually newest first, so most rows take just the tail comparison.
        if self.recent.len() == RECENT_LIMIT {
            if self.cutoff >= ended[index] {
                return;
            }
            self.recent.pop_back();
        }
        // Oldest-first imports would shift the whole top 20 on every row.
        // Push strictly newer rows at the front without moving other entries.
        if self
            .recent
            .front()
            .is_none_or(|&first| ended[index] > ended[first])
        {
            self.recent.push_front(index);
        } else {
            let at = self.recent.partition_point(|&old| ended[old] >= ended[index]);
            self.recent.insert(at, index);
        }
        if self.recent.len() == RECENT_LIMIT {
            self.cutoff = ended[self.recent[RECENT_LIMIT - 1]];
        }
    }
}

#[derive(Default)]
pub(crate) struct TimerProjection {
    latest: Option<usize>,
    peak: Option<usize>,
    today_millis: i64,
    today_count: usize,
    slots: BTreeMap<i32, Slot>,
}

impl TimerProjection {
    pub(crate) fn build(
        ids: &[i32],
        ended: &[i64],
        durations: &[i64],
        archived: &[i32],
        day: Range<i64>,
    ) -> Option<Self> {
        if ids.len() != ended.len() || ids.len() != durations.len() || day.start > day.end {
            return None;
        }
        // Reversed traversal is stable only in the absence of timestamp ties.
        // A single inversion or tie uses the normal stable selection instead.
        if ended.len() > RECENT_LIMIT && ended.is_sorted_by(|a, b| a < b) {
            Some(Self::project::<true>(ids, ended, durations, archived, day))
        } else {
            Some(Self::project::<false>(ids, ended, durations, archived, day))
        }
    }

    fn project<const REVERSE: bool>(
        ids: &[i32],
        ended: &[i64],
        durations: &[i64],
        archived: &[i32],
        day: Range<i64>,
    ) -> Self {
        // Current workspaces use ids 1..=14. Sparse ids in imported archives
        // remain valid, but must never size an allocation by an external id.
        let mut board: [Slot; 14] = std::array::from_fn(|_| Slot::default());
        let mut result = Self::default();
        for offset in 0..ids.len() {
            let i = if REVERSE { ids.len() - 1 - offset } else { offset };
            let id = ids[i];
            let slot = match board.get_mut(id.wrapping_sub(1) as usize) {
                Some(slot) => slot,
                None => result.slots.entry(id).or_default(),
            };
            slot.record::<REVERSE>(i, ended, durations);
            if day.contains(&ended[i]) {
                let elapsed = durations[i].clamp(0, crate::MAX_TRACKED_DURATION_MILLIS);
                if REVERSE || slot.first_today.is_none() {
                    slot.first_today = Some(i);
                }
                slot.today_millis = slot.today_millis.saturating_add(elapsed);
                slot.today_count += 1;
            }
        }
        for (i, slot) in board.into_iter().enumerate() {
            if slot.count != 0 {
                result.slots.insert(i as i32 + 1, slot);
            }
        }
        for &id in archived {
            result.slots.entry(id).or_default().archived += 1;
        }
        // The board is a reduction of the same slots that feed details.
        let slots = result.slots.values();
        result.latest = slots.clone().filter_map(|s| s.recent.front().copied())
            .max_by_key(|&i| (ended[i], std::cmp::Reverse(i)));
        result.peak = slots.clone().filter_map(|s| s.peak)
            .max_by_key(|&i| (durations[i], std::cmp::Reverse(i)));
        for slot in slots {
            result.today_millis = result.today_millis.saturating_add(slot.today_millis);
            result.today_count += slot.today_count;
        }
        result
    }

    fn busiest(&self) -> Option<(i32, i64)> {
        self.slots.iter()
            .filter_map(|(&id, s)| Some((id, s.today_millis, s.first_today?)))
            .max_by_key(|&(_, total, first)| (total, std::cmp::Reverse(first)))
            .map(|(id, total, _)| (id, total))
    }

    // JNI never receives a complete session list back. Each slot contributes
    // seven scalar fields followed by at most RECENT_LIMIT original indices.
    pub(crate) fn encode(&self) -> Vec<i64> {
        let index = |value: Option<usize>| value.map_or(-1, |v| v as i64);
        let (busiest, amount) = self.busiest().unwrap_or((-1, 0));
        let mut words = Vec::with_capacity(6 + (7 + RECENT_LIMIT) * self.slots.len());
        words.extend([
            index(self.latest), index(self.peak), self.today_millis,
            self.today_count as i64, i64::from(busiest), amount,
        ]);
        for (&id, slot) in &self.slots {
            words.extend([
                i64::from(id), slot.count as i64, slot.archived as i64, index(slot.peak),
                slot.today_millis, slot.today_count as i64, slot.recent.len() as i64,
            ]);
            words.extend(slot.recent.iter().map(|&i| i as i64));
        }
        words
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_end_times_and_peaks_keep_the_first_record() {
        let p = TimerProjection::build(
            &[2, 1, 2, 1], &[100, 300, 300, 50], &[10, 80, 120, 200],
            &[1, 2, 2], 100..301,
        ).unwrap();
        assert_eq!((p.latest, p.peak), (Some(1), Some(3)));
        assert_eq!((p.slots[&1].count, p.slots[&2].count), (2, 2));
        assert_eq!((p.slots[&1].archived, p.slots[&2].archived), (1, 2));
        assert_eq!(p.slots[&1].recent, [1, 3]);
        assert_eq!(p.slots[&2].recent, [2, 0]);
        let tie = TimerProjection::build(&[5, 1, 5], &[10; 3], &[7; 3], &[], 10..11).unwrap();
        assert_eq!((tie.latest, tie.peak, tie.slots[&5].peak), (Some(0), Some(0), Some(0)));
        assert_eq!(tie.slots[&5].recent, [0, 2]);
    }

    #[test]
    fn local_day_boundaries_and_first_seen_tie_are_shared_by_board_and_detail() {
        let p = TimerProjection::build(
            &[1, 4, 1, 4, 1], &[99, 100, 130, 199, 200], &[900, 10, 30, 20, 500],
            &[8, 8], 100..200,
        ).unwrap();
        assert_eq!((p.today_millis, p.today_count, p.busiest()), (60, 3, Some((4, 30))));
        assert_eq!((p.slots[&4].today_millis, p.slots[&4].today_count), (30, 2));
        assert_eq!((p.slots[&8].archived, p.slots[&8].count), (2, 0));
        assert_eq!(p.slots.values().map(|s| s.today_millis).sum::<i64>(), p.today_millis);
        let next = TimerProjection::build(&[1], &[200], &[500], &[], 200..301).unwrap();
        assert_eq!((next.today_millis, next.busiest()), (500, Some((1, 500))));
    }

    #[test]
    fn empty_malformed_and_out_of_range_history() {
        assert!(TimerProjection::build(&[1], &[], &[9], &[], 0..9).is_none());
        assert!(TimerProjection::build(&[1], &[4], &[], &[], 0..9).is_none());
        assert!(TimerProjection::build(&[], &[], &[], &[], Range { start: 9, end: 3 }).is_none());
        let empty = TimerProjection::build(&[], &[], &[], &[], 0..0).unwrap();
        assert_eq!((empty.latest, empty.peak, empty.busiest()), (None, None, None));
        let p = TimerProjection::build(&[3, 3], &[1, 2], &[-1, i64::MAX], &[], 0..3).unwrap();
        assert_eq!(p.slots[&3].today_millis, crate::MAX_TRACKED_DURATION_MILLIS);
        assert_eq!(p.today_millis, p.slots[&3].today_millis);
    }

    #[test]
    fn recent_history_matches_stable_sort_even_when_the_longest_is_older() {
        let times: Vec<_> = (0..2048).map(|i| i * 101 % 43).collect();
        let mut reference: Vec<_> = (0..times.len()).collect();
        reference.sort_by_key(|&i| std::cmp::Reverse(times[i]));
        let mut durations = vec![1; times.len()];
        durations[0] = 999;
        let p = TimerProjection::build(
            &vec![14; times.len()], &times, &durations, &[], 0..43,
        ).unwrap();
        let slot = &p.slots[&14];
        assert_eq!(slot.recent, &reference[..20]);
        assert_eq!(slot.peak, Some(0));
        assert_eq!((slot.count, slot.today_count), (2048, 2048));
        let words = p.encode();
        assert_eq!(&words[6..13], &[14, 2048, 0, 0, 3046, 2048, 20]);
        assert!(words[13..].iter().copied().eq(reference[..20].iter().map(|&i| i as i64)));
    }

    #[test]
    fn oldest_first_import_evicts_the_oldest_without_reordering_ties() {
        // Force multiple wraps, then hit the cutoff and insert in the middle.
        let mut times: Vec<i64> = (0..128).map(|i| i * 2).collect();
        times.extend([254, 218, 248, 225, 230]);
        let rows = times.len();
        let mut expected: Vec<_> = (0..rows).collect();
        expected.sort_by_key(|&i| std::cmp::Reverse(times[i]));
        let p = TimerProjection::build(&vec![1; rows], &times, &vec![1; rows], &[], 0..255).unwrap();
        assert_eq!(p.slots[&1].recent, &expected[..20]);
        assert_eq!(p.latest, Some(127));
        assert_eq!(p.peak, Some(0));
        assert_eq!(p.today_count, rows);
    }

    #[test]
    fn chronological_import_preserves_first_winners_and_excludes_the_day_end() {
        let mut ids: Vec<_> = [14, 1].into_iter().cycle().take(64).collect();
        // Slot 14 owns both edges of the day. Last appearances would break
        // the tie in favour of slot 1 even though slot 14 appeared first.
        ids.swap(58, 59);
        let mut times: Vec<_> = (0..64).collect();
        let build = |times: &[i64]| {
            TimerProjection::build(&ids, times, &[7; 64], &[14], 10..60).unwrap()
        };
        let p = build(&times);
        assert_eq!(p.busiest(), Some((14, 175)));
        assert_eq!((p.peak, p.latest, p.today_count), (Some(0), Some(63), 50));
        assert_eq!(p.slots[&1].peak, Some(1));
        let newest = (0..ids.len()).rev().filter(|&i| ids[i] == 14).take(20);
        assert!(p.slots[&14].recent.iter().copied().eq(newest));
        // A late tie in the same slot must not reverse the winner.
        times[61..].fill(63);
        let tied = build(&times);
        assert_eq!(tied.latest, Some(61));
        assert_eq!(tied.slots[&1].recent.front(), Some(&61));
    }

    #[test]
    fn replacing_equal_sized_history_and_sparse_imports_do_not_leak_old_rows() {
        let first = TimerProjection::build(&[1], &[10], &[42], &[], 5..15).unwrap();
        let second = TimerProjection::build(&[i32::MAX], &[16], &[88], &[14], 5..15).unwrap();
        assert_eq!(first.today_millis, 42);
        assert_eq!(second.today_millis, 0);
        assert!(second.busiest().is_none());
        assert!(!second.slots.contains_key(&1));
        assert_eq!(second.slots[&i32::MAX].recent, [0]);
        assert_eq!(second.slots[&14].archived, 1);
    }
}
