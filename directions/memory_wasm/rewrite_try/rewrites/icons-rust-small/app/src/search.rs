//! Fuzzy search like the original's (fast-fuzzy): a trie of normalised terms walked with
//! Sellers' algorithm and Damerau distance.
use crate::arena;
use crate::trie_core::{Builder, Candidate};
pub use crate::trie_core::Searcher;
use std::collections::{HashMap, HashSet};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

const THRESHOLD: f64 = 0.6;

#[derive(Clone, Copy)]
struct Match {
    score: f64,
    start: usize,
    length_diff: usize,
    candidate: Candidate,
}

impl Match {
    fn better_than(&self, other: &Match) -> std::cmp::Ordering {
        other
            .score
            .total_cmp(&self.score)
            .then(self.start.cmp(&other.start))
            .then(self.candidate.key_index.cmp(&other.candidate.key_index))
            .then(self.length_diff.cmp(&other.length_diff))
            .then(self.candidate.index.cmp(&other.candidate.index))
    }
}

fn normalize(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let mut out: Vec<String> = Vec::new();
    let mut after_space = true;
    for grapheme in lower.graphemes(true) {
        if grapheme.chars().all(char::is_whitespace) {
            if !after_space {
                out.push(" ".to_string());
                after_space = true;
            }
        } else if !grapheme.chars().all(|c| c.is_ascii_punctuation()) {
            out.push(grapheme.nfc().collect());
            after_space = false;
        }
    }
    while out.last().is_some_and(|g| g == " ") {
        out.pop();
    }
    out
}

impl Searcher {
    pub fn new(items: impl Iterator<Item = Vec<String>>) -> Self {
        let mut nodes = vec![Builder::default()];
        let mut graphemes: HashSet<&'static str> = HashSet::new();
        for (index, terms) in items.enumerate() {
            for (key_index, term) in terms.iter().enumerate() {
                let normalized = normalize(term);
                let length = normalized.len();
                let mut at = 0;
                for (i, grapheme) in normalized.into_iter().enumerate() {
                    nodes[at].depth = nodes[at].depth.max(length - i);
                    at = match nodes[at].children.iter().find(|(g, _)| *g == grapheme.as_str()) {
                        Some(&(_, next)) => next,
                        None => {
                            let next = nodes.len();
                            nodes.push(Builder::default());
                            let shared = match graphemes.get(grapheme.as_str()) {
                                Some(&shared) => shared,
                                None => {
                                    let shared = arena::alloc(&grapheme);
                                    graphemes.insert(shared);
                                    shared
                                }
                            };
                            nodes[at].children.reserve_exact(1);
                            nodes[at].children.push((shared, next));
                            next
                        }
                    };
                }
                nodes[at].candidates.reserve_exact(1);
                nodes[at].candidates.push(Candidate { index, key_index });
            }
        }
        Self::freeze(nodes)
    }

    /// Indices of the matching items, best first.
    pub fn search(&self, query: &str) -> Vec<usize> {
        let term = normalize(query);
        let mut matches = HashMap::new();
        let rows = term.len() + 1;
        let columns = self.depth_of(0) + 1;
        let mut matrix = vec![vec![0usize; columns]; rows];
        for (r, row) in matrix.iter_mut().enumerate() {
            row[0] = r;
        }
        if term.is_empty() {
            for &c in self.candidates_of(0) {
                keep(&mut matches, Match { score: 0.0, start: 0, length_diff: 0, candidate: c });
            }
        }
        let mut path: Vec<&str> = vec![""; self.depth_of(0)];
        // (node, depth, grapheme, best end column, best distance)
        let mut stack: Vec<(usize, usize, &str, usize, usize)> =
            self.edges_of(0).iter().map(|&(g, n)| (n as usize, 1, g, 0, term.len())).collect();
        while let Some((node, depth, grapheme, mut end, mut best)) = stack.pop() {
            path[depth - 1] = grapheme;
            distance_column(&term, &path, &mut matrix, depth - 1);
            let last = matrix[rows - 1][depth];
            if last < best {
                end = depth;
                best = last;
            }
            let candidates = self.candidates_of(node);
            if !candidates.is_empty() {
                let score = 1.0 - best as f64 / term.len() as f64;
                if score >= THRESHOLD {
                    let start = walk_back(&matrix, end);
                    let length_diff = depth.abs_diff(term.len());
                    for &candidate in candidates {
                        keep(&mut matches, Match { score, start, length_diff, candidate });
                    }
                }
            }
            for &(g, child) in self.edges_of(node) {
                let reachable = last as isize - (self.depth_of(child as usize) as isize + 1);
                let lowest = (best as isize).min(reachable);
                if 1.0 - lowest as f64 / term.len() as f64 >= THRESHOLD {
                    stack.push((child as usize, depth + 1, g, end, best));
                }
            }
        }
        let mut found: Vec<Match> = matches.into_values().collect();
        found.sort_by(Match::better_than);
        found.iter().map(|m| m.candidate.index).collect()
    }
}

fn keep(matches: &mut HashMap<usize, Match>, new: Match) {
    let old = matches.entry(new.candidate.index).or_insert(new);
    if new.better_than(old).is_lt() {
        *old = new;
    }
}

fn distance_column(term: &[String], path: &[&str], m: &mut [Vec<usize>], column: usize) {
    for i in 0..term.len() {
        let cost = usize::from(term[i] != path[column]);
        let mut value = (m[i][column + 1] + 1).min(m[i + 1][column] + 1).min(m[i][column] + cost);
        if i > 0 && column > 0 && term[i] == path[column - 1] && term[i - 1] == path[column] {
            value = value.min(m[i - 1][column - 1] + cost);
        }
        m[i + 1][column + 1] = value;
    }
}

fn walk_back(m: &[Vec<usize>], end: usize) -> usize {
    if end == 0 {
        return 0;
    }
    let mut column = end;
    let mut row = m.len().saturating_sub(2);
    while row > 0 && column > 1 {
        if m[row][column] >= m[row][column - 1] {
            column -= 1;
        }
        row -= 1;
    }
    column - 1
}
