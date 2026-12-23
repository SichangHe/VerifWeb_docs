#!/usr/bin/env python3
"""The search code of the shrunk app equals the original's after rewriting only how trie nodes are read.
Not a Verus proof: an exact text comparison. Fails on any other difference."""
import pathlib
import sys

here = pathlib.Path(__file__).resolve().parent
old = (here / "../../icons-rust/app/src/search.rs").read_text()
new = (here / "../app/src/search.rs").read_text()

# Each original read of a node, and the verified accessor that returns the same thing (see trie_core.rs).
READS = [
    ("self.nodes[0].depth + 1", "self.depth_of(0) + 1"),
    ("for &c in &self.nodes[0].candidates {", "for &c in self.candidates_of(0) {"),
    ('vec![""; self.nodes[0].depth]', 'vec![""; self.depth_of(0)]'),
    ("self.nodes[0].children.iter().map(|(g, n)| (*n, 1, g.as_str(), 0, term.len()))",
     "self.edges_of(0).iter().map(|&(g, n)| (n as usize, 1, g, 0, term.len()))"),
    ("let node = &self.nodes[node];", "let candidates = self.candidates_of(node);"),
    ("if !node.candidates.is_empty() {", "if !candidates.is_empty() {"),
    ("for &candidate in &node.candidates {", "for &candidate in candidates {"),
    ("for (g, child) in &node.children {", "for &(g, child) in self.edges_of(node) {"),
    ("self.nodes[*child].depth as isize", "self.depth_of(child as usize) as isize"),
    ("stack.push((*child, depth + 1, g.as_str(), end, best));", "stack.push((child as usize, depth + 1, g, end, best));"),
]


def part(text, start, end=None):
    i = text.index(start)
    return text[i : text.index(end, i) if end else len(text)]


def compared(text, after_match):
    return [
        part(text, "const THRESHOLD", "\n\n"),
        part(text, "#[derive(Clone, Copy)]\nstruct Match", after_match),
        part(text, "fn normalize", "impl Searcher {"),
        part(text, "    /// Indices of the matching items"),  # search, keep, distance_column, walk_back
    ]


a, b = compared(old, "pub struct Searcher"), compared(new, "fn normalize")
for was, now in READS:
    assert a[3].count(was) == 1, f"expected once in the original: {was}"
    a[3] = a[3].replace(was, now)
a, b = [x.strip() for x in a], [x.strip() for x in b]
if a != b:
    import difflib

    sys.exit("\n".join(difflib.unified_diff("\n".join(a).splitlines(), "\n".join(b).splitlines(), lineterm="")))
print(f"search code identical up to {len(READS)} node reads: {sum(x.count(chr(10)) + 1 for x in b)} lines compared")
