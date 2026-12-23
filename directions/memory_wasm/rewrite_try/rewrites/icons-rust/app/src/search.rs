//! Fuzzy search like the original's (fast-fuzzy): a trie of normalised terms walked with
//! Sellers' algorithm and Damerau distance.
use std::collections::HashMap;
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

const THRESHOLD: f64 = 0.6;

#[derive(Default)]
struct Node {
    children: Vec<(String, usize)>,
    candidates: Vec<Candidate>,
    depth: usize,
}

#[derive(Clone, Copy)]
struct Candidate {
    index: usize,
    key_index: usize,
}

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

pub struct Searcher {
    nodes: Vec<Node>,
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
        let mut nodes = vec![Node::default()];
        for (index, terms) in items.enumerate() {
            for (key_index, term) in terms.iter().enumerate() {
                let graphemes = normalize(term);
                let length = graphemes.len();
                let mut at = 0;
                for (i, grapheme) in graphemes.into_iter().enumerate() {
                    nodes[at].depth = nodes[at].depth.max(length - i);
                    at = match nodes[at].children.iter().find(|(g, _)| *g == grapheme) {
                        Some(&(_, next)) => next,
                        None => {
                            let next = nodes.len();
                            nodes.push(Node::default());
                            nodes[at].children.push((grapheme, next));
                            next
                        }
                    };
                }
                nodes[at].candidates.push(Candidate { index, key_index });
            }
        }
        Searcher { nodes }
    }

    /// Indices of the matching items, best first.
    pub fn search(&self, query: &str) -> Vec<usize> {
        let term = normalize(query);
        let mut matches = HashMap::new();
        let rows = term.len() + 1;
        let columns = self.nodes[0].depth + 1;
        let mut matrix = vec![vec![0usize; columns]; rows];
        for (r, row) in matrix.iter_mut().enumerate() {
            row[0] = r;
        }
        if term.is_empty() {
            for &c in &self.nodes[0].candidates {
                keep(&mut matches, Match { score: 0.0, start: 0, length_diff: 0, candidate: c });
            }
        }
        let mut path: Vec<&str> = vec![""; self.nodes[0].depth];
        // (node, depth, grapheme, best end column, best distance)
        let mut stack: Vec<(usize, usize, &str, usize, usize)> =
            self.nodes[0].children.iter().map(|(g, n)| (*n, 1, g.as_str(), 0, term.len())).collect();
        while let Some((node, depth, grapheme, mut end, mut best)) = stack.pop() {
            path[depth - 1] = grapheme;
            distance_column(&term, &path, &mut matrix, depth - 1);
            let last = matrix[rows - 1][depth];
            if last < best {
                end = depth;
                best = last;
            }
            let node = &self.nodes[node];
            if !node.candidates.is_empty() {
                let score = 1.0 - best as f64 / term.len() as f64;
                if score >= THRESHOLD {
                    let start = walk_back(&matrix, end);
                    let length_diff = depth.abs_diff(term.len());
                    for &candidate in &node.candidates {
                        keep(&mut matches, Match { score, start, length_diff, candidate });
                    }
                }
            }
            for (g, child) in &node.children {
                let reachable = last as isize - (self.nodes[*child].depth as isize + 1);
                let lowest = (best as isize).min(reachable);
                if 1.0 - lowest as f64 / term.len() as f64 >= THRESHOLD {
                    stack.push((*child, depth + 1, g.as_str(), end, best));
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
