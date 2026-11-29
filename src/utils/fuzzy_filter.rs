use fuzzy_matcher::{FuzzyMatcher, skim::SkimMatcherV2};

use crate::win::WindowEntry;

pub struct WindowMatch<'entries> {
    pub entry: &'entries WindowEntry,
    score: i64,
    pub matched_indices: Vec<usize>,
}

pub fn match_searched<'entries>(
    query: &str,
    entries: &'entries [WindowEntry],
) -> Vec<WindowMatch<'entries>> {
    let matcher = SkimMatcherV2::default();
    let mut matches = Vec::new();

    if query.is_empty() {
        return entries
            .iter()
            .map(|entry| WindowMatch {
                entry,
                score: 0,
                matched_indices: Vec::new(),
            })
            .collect();
    }

    for entry in entries {
        if let Some((score, matched_indices)) =
            matcher.fuzzy_indices(&entry.title.search_title, query)
        {
            matches.push(WindowMatch {
                entry,
                score,
                matched_indices,
            });
        }
    }

    matches.sort_by(|a, b| b.score.cmp(&a.score));

    return matches;
}
