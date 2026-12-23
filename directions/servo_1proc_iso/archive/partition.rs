//! Single-process Servo: per-partition isolation of shared services (net/storage).
//! Threat model: any script thread may be compromised and send arbitrary requests,
//! including forged origins. Trusted: constellation registry, the service, Rust channels.
use vstd::prelude::*;

verus! {

pub type PipelineId = nat;

/// Partition key: what a storage or cookie entry is keyed by
/// (e.g. top-level site + origin + private flag). Kept abstract.
pub type Key = int;

/// Request as sent by a (possibly compromised) script thread.
/// `claimed_key` is attacker-controlled; the service must ignore it.
pub enum Req {
    Write { claimed_key: Key, val: int },
    Read { claimed_key: Key },
}

pub struct Event {
    /// Identity of the channel the request arrived on, bound by the constellation.
    pub sender: PipelineId,
    pub req: Req,
}

pub struct State {
    /// Constellation registry: pipeline -> partition key. Fixed for this proof.
    pub registry: Map<PipelineId, Key>,
    pub store: Map<Key, int>,
}

pub open spec fn key_of(s: State, p: PipelineId) -> Option<Key> {
    if s.registry.contains_key(p) { Some(s.registry[p]) } else { None }
}

pub open spec fn get(s: State, k: Key) -> int {
    if s.store.contains_key(k) { s.store[k] } else { 0 }
}

/// Service step: key derived from the channel, never from `claimed_key`.
pub open spec fn step(s: State, e: Event) -> State {
    match (key_of(s, e.sender), e.req) {
        (Some(k), Req::Write { val, .. }) => State { store: s.store.insert(k, val), ..s },
        _ => s,
    }
}

/// Reply seen by the sender.
pub open spec fn output(s: State, e: Event) -> Option<int> {
    match (key_of(s, e.sender), e.req) {
        (Some(k), Req::Read { .. }) => Some(get(s, k)),
        _ => None,
    }
}

pub open spec fn run(s: State, t: Seq<Event>) -> State
    decreases t.len(),
{
    if t.len() == 0 { s } else { step(run(s, t.drop_last()), t.last()) }
}

/// Is event `e` sent from partition `k`?
pub open spec fn from(s: State, e: Event, k: Key) -> bool {
    key_of(s, e.sender) == Some(k)
}

/// Drop every event not from partition `k`.
pub open spec fn purge(s: State, t: Seq<Event>, k: Key) -> Seq<Event>
    decreases t.len(),
{
    if t.len() == 0 { t } else {
        let p = purge(s, t.drop_last(), k);
        if from(s, t.last(), k) { p.push(t.last()) } else { p }
    }
}

proof fn lemma_registry_fixed(s: State, t: Seq<Event>)
    ensures run(s, t).registry == s.registry,
    decreases t.len(),
{
    if t.len() > 0 { lemma_registry_fixed(s, t.drop_last()); }
}

/// Unwinding 1: a step from another partition leaves `k` unchanged.
proof fn lemma_other_step(s: State, e: Event, k: Key)
    requires !from(s, e, k),
    ensures get(step(s, e), k) == get(s, k), step(s, e).registry == s.registry,
{}

/// Unwinding 2: a step from `k` depends only on `k`'s entry.
proof fn lemma_own_step(s1: State, s2: State, e: Event, k: Key)
    requires
        s1.registry == s2.registry, from(s1, e, k), get(s1, k) == get(s2, k),
    ensures
        get(step(s1, e), k) == get(step(s2, e), k),
        output(s1, e) == output(s2, e),
{}

/// Noninterference: partition `k`'s state after any interleaving equals its state
/// after the run with every other partition's events (forged or not) removed.
proof fn theorem_noninterference(s: State, t: Seq<Event>, k: Key)
    ensures get(run(s, t), k) == get(run(s, purge(s, t, k)), k),
    decreases t.len(),
{
    if t.len() > 0 {
        let t0 = t.drop_last();
        let e = t.last();
        theorem_noninterference(s, t0, k);
        lemma_registry_fixed(s, t0);
        let p0 = purge(s, t0, k);
        lemma_registry_fixed(s, p0);
        if from(s, e, k) {
            assert(purge(s, t, k).drop_last() =~= p0);
            lemma_own_step(run(s, t0), run(s, p0), e, k);
        } else {
            lemma_other_step(run(s, t0), e, k);
        }
    }
}

/// Every reply to partition `k` is the same with or without other partitions' events.
proof fn theorem_outputs(s: State, t: Seq<Event>, e: Event, k: Key)
    requires from(s, e, k),
    ensures output(run(s, t), e) == output(run(s, purge(s, t, k)), e),
{
    theorem_noninterference(s, t, k);
    lemma_registry_fixed(s, t);
    lemma_registry_fixed(s, purge(s, t, k));
    lemma_own_step(run(s, t), run(s, purge(s, t, k)), e, k);
}

fn main() {}

} // verus!
