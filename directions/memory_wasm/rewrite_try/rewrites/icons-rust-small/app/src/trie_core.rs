//! The verified part of `search.rs`: the trie's two layouts and the move from one to the other.
//! Checked by `../../verify/verify.sh`. The app compiles this file unchanged.
use vstd::prelude::*;

verus! {

// (`global size_of usize == 4`, set once per crate in packed_core.rs, makes every `usize as u32` below lossless.)

/// Trusted: the std conversion keeps the elements and their order.
pub assume_specification<T, A: std::alloc::Allocator>[ Vec::<T, A>::into_boxed_slice ](v: Vec<T, A>) -> (b: Box<[T], A>)
    ensures
        b@ == v@,
;

/// A node while the trie is being built.
#[derive(Default)]
pub struct Builder {
    pub children: Vec<(&'static str, usize)>,
    pub candidates: Vec<Candidate>,
    pub depth: usize,
}

#[derive(Clone, Copy)]
pub struct Candidate {
    pub index: usize,
    pub key_index: usize,
}

/// A frozen node. Its edges and candidates are the ranges from its own start to the next node's start.
struct Node {
    edges: u32,
    candidates: u32,
    depth: u32,
}

/// The trie in three flat arrays, with each distinct grapheme stored once.
pub struct Searcher {
    nodes: Box<[Node]>,
    edges: Box<[(&'static str, u32)]>,
    candidates: Box<[Candidate]>,
}

/// `flat` holds the edges `list`, in order, with the same graphemes and child numbers.
pub open spec fn same_edges(flat: Seq<(&'static str, u32)>, list: Seq<(&'static str, usize)>) -> bool {
    &&& flat.len() == list.len()
    &&& forall|j: int| 0 <= j < list.len() ==> (#[trigger] flat[j]).0 == list[j].0 && flat[j].1 as int == list[j].1 as int
}

/// All nodes' edges, one after another.
pub closed spec fn all_edges(b: Seq<Builder>) -> Seq<(&'static str, usize)>
    decreases b.len(),
{
    if b.len() == 0 { seq![] } else { all_edges(b.drop_last()) + b.last().children@ }
}

pub closed spec fn all_candidates(b: Seq<Builder>) -> Seq<Candidate>
    decreases b.len(),
{
    if b.len() == 0 { seq![] } else { all_candidates(b.drop_last()) + b.last().candidates@ }
}

impl Searcher {
    #[verifier::type_invariant]
    spec fn well_formed(self) -> bool {
        &&& self.nodes@.len() >= 1
        &&& forall|i: int, j: int| 0 <= i <= j < self.nodes@.len() ==>
                (#[trigger] self.nodes@[i]).edges <= (#[trigger] self.nodes@[j]).edges
                && self.nodes@[i].candidates <= self.nodes@[j].candidates
        &&& forall|i: int| 0 <= i < self.nodes@.len() ==>
                (#[trigger] self.nodes@[i]).edges <= self.edges@.len()
                && self.nodes@[i].candidates <= self.candidates@.len()
    }

    /// Number of trie nodes (the last entry of `nodes` only marks the end).
    pub closed spec fn count(self) -> int {
        self.nodes@.len() - 1
    }

    pub closed spec fn edges_at(self, i: int) -> Seq<(&'static str, u32)> {
        self.edges@.subrange(self.nodes@[i].edges as int, self.nodes@[i + 1].edges as int)
    }

    pub closed spec fn candidates_at(self, i: int) -> Seq<Candidate> {
        self.candidates@.subrange(self.nodes@[i].candidates as int, self.nodes@[i + 1].candidates as int)
    }

    pub closed spec fn depth_at(self, i: int) -> int {
        self.nodes@[i].depth as int
    }

    /// The theorem: same number of nodes, and every node has the builder's edges, candidates and depth.
    pub open spec fn same_as(self, b: Seq<Builder>) -> bool {
        &&& self.count() == b.len()
        &&& forall|i: int| 0 <= i < b.len() ==> {
                &&& same_edges(#[trigger] self.edges_at(i), b[i].children@)
                &&& self.candidates_at(i) == b[i].candidates@
                &&& self.depth_at(i) == b[i].depth
            }
    }

    /// Moves the trie into the flat arrays, keeping the order of nodes, edges and candidates.
    pub fn freeze(builders: Vec<Builder>) -> (s: Self)
        ensures
            s.same_as(builders@),
    {
        let ghost all = builders@;
        let n_edges = total(&builders, true);
        let n_candidates = total(&builders, false);
        let mut nodes: Vec<Node> = Vec::with_capacity(builders.len().saturating_add(1));
        let mut edges: Vec<(&'static str, u32)> = Vec::with_capacity(n_edges);
        let mut candidates: Vec<Candidate> = Vec::with_capacity(n_candidates);
        for b in it: builders
            invariant
                it.seq() == all,
                nodes@.len() == it.index@,
                same_edges(edges@, all_edges(all.take(it.index@))),
                candidates@ == all_candidates(all.take(it.index@)),
                forall|i: int| 0 <= i < it.index@ ==> {
                    &&& (#[trigger] nodes@[i]).edges == all_edges(all.take(i)).len()
                    &&& nodes@[i].candidates == all_candidates(all.take(i)).len()
                    &&& nodes@[i].depth == all[i].depth
                },
        {
            let ghost k = it.index@;
            proof {
                assert(all.take(k + 1).drop_last() =~= all.take(k));
                lemma_prefix(all, k);
                lemma_prefix(all, k + 1);
            }
            nodes.push(Node { edges: edges.len() as u32, candidates: candidates.len() as u32, depth: b.depth as u32 });
            let ghost before_edges = all_edges(all.take(k));
            let ghost before_candidates = all_candidates(all.take(k));
            let mut j: usize = 0;
            while j < b.children.len()
                invariant
                    j <= b.children@.len(),
                    same_edges(edges@, before_edges + b.children@.take(j as int)),
                decreases b.children@.len() - j,
            {
                let (g, child) = b.children[j];
                // A child number is a `usize`, which has 32 bits here.
                edges.push((g, child as u32));
                assert(b.children@.take(j + 1) =~= b.children@.take(j as int).push(b.children@[j as int]));
                j += 1;
            }
            assert(b.children@.take(j as int) =~= b.children@);
            let mut j: usize = 0;
            while j < b.candidates.len()
                invariant
                    j <= b.candidates@.len(),
                    candidates@ == before_candidates + b.candidates@.take(j as int),
                decreases b.candidates@.len() - j,
            {
                candidates.push(b.candidates[j]);
                assert(b.candidates@.take(j + 1) =~= b.candidates@.take(j as int).push(b.candidates@[j as int]));
                assert(candidates@ =~= before_candidates + b.candidates@.take(j + 1));
                j += 1;
            }
            assert(b.candidates@.take(j as int) =~= b.candidates@);
        }
        assert(all.take(all.len() as int) =~= all);
        let _ = (edges.len(), candidates.len()); // their lengths fit in 32 bits
        nodes.push(Node { edges: edges.len() as u32, candidates: candidates.len() as u32, depth: 0 });
        proof {
            let n = all.len() as int;
            assert forall|i: int| 0 <= i <= n implies {
                &&& (#[trigger] nodes@[i]).edges == all_edges(all.take(i)).len()
                &&& nodes@[i].candidates == all_candidates(all.take(i)).len()
            } by {}
            assert forall|i: int, j: int| 0 <= i <= j <= n implies
                (#[trigger] nodes@[i]).edges <= (#[trigger] nodes@[j]).edges
                && nodes@[i].candidates <= nodes@[j].candidates by {
                lemma_monotone(all, i, j);
            }
            assert forall|i: int| 0 <= i <= n implies
                (#[trigger] nodes@[i]).edges <= edges@.len() && nodes@[i].candidates <= candidates@.len() by {
                lemma_monotone(all, i, n);
            }
        }
        let s = Searcher { nodes: nodes.into_boxed_slice(), edges: edges.into_boxed_slice(), candidates: candidates.into_boxed_slice() };
        proof {
            assert forall|i: int| 0 <= i < all.len() implies {
                &&& same_edges(#[trigger] s.edges_at(i), all[i].children@)
                &&& s.candidates_at(i) == all[i].candidates@
                &&& s.depth_at(i) == all[i].depth
            } by {
                assert(all.take(i + 1).drop_last() =~= all.take(i));
                lemma_prefix(all, i + 1);
                lemma_monotone(all, i, i + 1);
                let e0 = all_edges(all.take(i)).len() as int;
                let c0 = all_candidates(all.take(i)).len() as int;
                assert(s.nodes@[i] == nodes@[i]);
                assert(s.nodes@[i + 1] == nodes@[i + 1]);
                assert forall|j: int| 0 <= j < all[i].children@.len() implies
                    (#[trigger] s.edges_at(i)[j]).0 == all[i].children@[j].0
                    && s.edges_at(i)[j].1 as int == all[i].children@[j].1 as int by {
                    assert(all_edges(all.take(i + 1))[e0 + j] == all[i].children@[j]);
                    assert(all_edges(all)[e0 + j] == all[i].children@[j]);
                    assert(s.edges_at(i)[j] == edges@[e0 + j]);
                }
                assert forall|j: int| 0 <= j < all[i].candidates@.len() implies
                    #[trigger] s.candidates_at(i)[j] == all[i].candidates@[j] by {
                    assert(all_candidates(all.take(i + 1))[c0 + j] == all[i].candidates@[j]);
                    assert(all_candidates(all)[c0 + j] == all[i].candidates@[j]);
                }
                assert(s.candidates_at(i) =~= all[i].candidates@);
            }
        }
        assert(s.count() == all.len());
        assert(nodes@.len() == all.len() + 1);
        s
    }

    pub fn edges_of(&self, node: usize) -> (r: &[(&'static str, u32)])
        requires
            node < self.count(),
        ensures
            r@ == self.edges_at(node as int),
    {
        proof {
            use_type_invariant(self);
            assert(self.nodes@[node as int].edges <= self.nodes@[node + 1].edges);
        }
        &self.edges[self.nodes[node].edges as usize..self.nodes[node + 1].edges as usize]
    }

    pub fn candidates_of(&self, node: usize) -> (r: &[Candidate])
        requires
            node < self.count(),
        ensures
            r@ == self.candidates_at(node as int),
    {
        proof {
            use_type_invariant(self);
            assert(self.nodes@[node as int].candidates <= self.nodes@[node + 1].candidates);
        }
        &self.candidates[self.nodes[node].candidates as usize..self.nodes[node + 1].candidates as usize]
    }

    pub fn depth_of(&self, node: usize) -> (d: usize)
        requires
            node < self.count(),
        ensures
            d == self.depth_at(node as int),
    {
        self.nodes[node].depth as usize
    }
}

/// Sum of the edge (or candidate) list lengths. Used only as a capacity.
fn total(builders: &Vec<Builder>, edges: bool) -> usize {
    let mut sum: usize = 0;
    let mut i: usize = 0;
    while i < builders.len()
        decreases builders@.len() - i,
    {
        let b = &builders[i];
        sum = sum.saturating_add(if edges { b.children.len() } else { b.candidates.len() });
        i += 1;
    }
    sum
}

/// The first `i` nodes' lists start the whole list.
proof fn lemma_prefix(all: Seq<Builder>, i: int)
    requires
        0 <= i <= all.len(),
    ensures
        all_edges(all.take(i)).is_prefix_of(all_edges(all)),
        all_candidates(all.take(i)).is_prefix_of(all_candidates(all)),
    decreases all.len(),
{
    if i == all.len() {
        assert(all.take(i) =~= all);
    } else {
        let init = all.drop_last();
        lemma_prefix(init, i);
        assert(init.take(i) =~= all.take(i));
    }
}

proof fn lemma_monotone(all: Seq<Builder>, i: int, j: int)
    requires
        0 <= i <= j <= all.len(),
    ensures
        all_edges(all.take(i)).len() <= all_edges(all.take(j)).len() <= all_edges(all).len(),
        all_candidates(all.take(i)).len() <= all_candidates(all.take(j)).len() <= all_candidates(all).len(),
{
    lemma_prefix(all, j);
    lemma_prefix(all.take(j), i);
    assert(all.take(j).take(i) =~= all.take(i));
}

} // verus!
