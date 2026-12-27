//! Filtering shared by archive rows and completed sessions. A row index always
//! refers to the original snapshot, even when earlier rows were rejected.
use std::ops::Range;

pub(crate) fn normalize_query(query: &str) -> Vec<String> {
    query
        .trim()
        .to_lowercase()
        .split_whitespace()
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect()
}

pub(crate) fn history_query_matches(haystack: &str, keywords: &[String]) -> bool {
    if keywords.is_empty() {
        return true;
    }
    let normalized_haystack = haystack.to_lowercase();
    keywords
        .iter()
        .all(|keyword| normalized_haystack.contains(keyword))
}

pub(crate) enum Field {
    Category,
    Text,
}

pub(crate) struct Filter {
    pub slot: i32,
    pub category: String,
    pub keywords: Vec<String>,
}

impl Filter {
    // Check inexpensive columns first. Only fetch text for surviving rows.
    pub fn indices<'a>(
        &'a self,
        slots: &'a [i32],
        mut read: impl FnMut(usize, Field) -> String + 'a,
    ) -> impl Iterator<Item = usize> + 'a {
        slots.iter().enumerate().filter_map(move |(index, &slot)| {
            if self.slot >= 0 && slot != self.slot {
                return None;
            }
            if !self.category.is_empty() && read(index, Field::Category) != self.category {
                return None;
            }
            if !self.keywords.is_empty()
                && !history_query_matches(&read(index, Field::Text), &self.keywords)
            {
                return None;
            }
            Some(index)
        })
    }
}

// The two leading totals and the following row indices are the existing wire format.
pub(crate) fn session_summary(
    indices: impl Iterator<Item = usize>,
    ended: &[i64],
    durations: &[i64],
    day: Range<i64>,
    week_start: i64,
) -> Option<Vec<i64>> {
    if ended.len() != durations.len() {
        return None;
    }
    let mut result = vec![0_i64, 0];
    for index in indices {
        let end = *ended.get(index)?;
        let duration = durations[index].max(0);
        if day.contains(&end) {
            result[0] = result[0].saturating_add(duration);
        }
        if end >= week_start {
            result[1] = result[1].saturating_add(duration);
        }
        result.push(index as i64);
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn history_query_matching_is_case_insensitive() {
        let keywords = normalize_query("FOCUS plan");

        assert!(history_query_matches("Focus PLAN archive", &keywords));
        assert!(!history_query_matches("Focus archive", &keywords));
    }

    #[test]
    fn only_matching_rows_contribute_to_totals_and_keep_original_positions() {
        let filter = Filter {
            slot: 2,
            category: "读书".into(),
            keywords: normalize_query("Rust 入门"),
        };
        let slots = [1, 2, 2, 2, 2, 2, 2];
        let rows = filter.indices(&slots, |i, field| {
            match field {
                Field::Category if i == 1 => "运动",
                Field::Category => "读书",
                Field::Text if i == 2 => "Rust",
                Field::Text => "入门 RUST",
            }
            .into()
        });
        assert_eq!(
            session_summary(
                rows,
                &[10, 10, 10, 9, 10, 20, 11],
                &[50, 50, 50, 3, 4, 5, -6],
                10..20,
                9
            ),
            Some(vec![4, 12, 3, 4, 5, 6])
        );
    }

    #[test]
    fn empty_filters_preserve_all_rows_and_reject_incomplete_sessions() {
        let filter = Filter {
            slot: -1,
            category: String::new(),
            keywords: vec![],
        };
        let rows = filter.indices(&[1, 2], |_, _| String::new());
        assert_eq!(
            session_summary(rows, &[1, 1], &[i64::MAX, 1], 1..2, 1),
            Some(vec![i64::MAX, i64::MAX, 0, 1])
        );
        assert_eq!(session_summary(0..2, &[1], &[5, 6], 1..2, 1), None);
        assert_eq!(session_summary(0..0, &[], &[], 1..2, 1), Some(vec![0, 0]));
    }
}
