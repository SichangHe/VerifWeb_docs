//! Single-process Servo: partitioned shared service with pipeline create/close.
//! Threat model: any script thread may be compromised. It may send any request on any
//! channel it ever held, including channels of pipelines that were since closed.
//! Trusted: constellation, the service, Rust channels (a thread cannot forge a channel).
use vstd::prelude::*;

verus! {

pub type PipelineId = nat;
pub type ThreadId = nat;
/// Partition key, e.g. (top-level site, origin, private flag). Kept abstract.
pub type Key = int;

pub enum Req {
    Write { claimed_key: Key, val: int },
    Read { claimed_key: Key },
}

pub enum Event {
    /// Constellation spawns a script thread for partition `key`.
    Spawn { th: ThreadId, key: Key },
    /// Constellation creates pipeline `p` on thread `th` and hands `th` its channel.
    Create { p: PipelineId, th: ThreadId },
    /// Constellation closes `p`; `th` may still hold the channel.
    Close { p: PipelineId },
    /// Thread `th` sends `req` on the channel of pipeline `p`.
    Send { th: ThreadId, p: PipelineId, req: Req },
}

pub struct State {
    pub threads: Map<ThreadId, Key>,
    /// Live pipeline -> partition key, as the service looks it up.
    pub pipes: Map<PipelineId, Key>,
    /// Ids ever created; never reused.
    pub used: Set<PipelineId>,
    /// Channels each thread ever received; never revoked.
    pub held: Set<(ThreadId, PipelineId)>,
    pub store: Map<Key, int>,
}

pub open spec fn get(s: State, k: Key) -> int {
    if s.store.contains_key(k) { s.store[k] } else { 0 }
}

/// Key the service uses for a request on `p`'s channel: from the registry, never the request.
pub open spec fn svc_key(s: State, p: PipelineId) -> Option<Key> {
    if s.pipes.contains_key(p) { Some(s.pipes[p]) } else { None }
}

pub open spec fn step(s: State, e: Event) -> State {
    match e {
        Event::Spawn { th, key } =>
            if s.threads.contains_key(th) { s } else { State { threads: s.threads.insert(th, key), ..s } },
        Event::Create { p, th } =>
            if s.used.contains(p) || !s.threads.contains_key(th) { s } else {
                State {
                    pipes: s.pipes.insert(p, s.threads[th]),
                    used: s.used.insert(p),
                    held: s.held.insert((th, p)),
                    ..s
                }
            },
        Event::Close { p } => State { pipes: s.pipes.remove(p), ..s },
        Event::Send { th, p, req } =>
            if !s.held.contains((th, p)) { s } else {
                match (svc_key(s, p), req) {
                    (Some(k), Req::Write { val, .. }) => State { store: s.store.insert(k, val), ..s },
                    _ => s,
                }
            },
    }
}

pub open spec fn output(s: State, e: Event) -> Option<int> {
    match e {
        Event::Send { th, p, req } =>
            if !s.held.contains((th, p)) { None } else {
                match (svc_key(s, p), req) {
                    (Some(k), Req::Read { .. }) => Some(get(s, k)),
                    _ => None,
                }
            },
        _ => None,
    }
}

pub open spec fn run(s: State, t: Seq<Event>) -> State
    decreases t.len(),
{
    if t.len() == 0 { s } else { step(run(s, t.drop_last()), t.last()) }
}

/// Partition of the thread that sent `e`; `None` for constellation events.
pub open spec fn sender_key(s: State, e: Event) -> Option<Key> {
    match e {
        Event::Send { th, .. } => if s.threads.contains_key(th) { Some(s.threads[th]) } else { None },
        _ => None,
    }
}

/// Keep constellation events and sends from partition `k`; drop all other threads' sends.
pub open spec fn purge(t: Seq<Event>, k: Key) -> Seq<Event>
    decreases t.len(),
{
    if t.len() == 0 { t } else {
        let p = purge(t.drop_last(), k);
        match t.last() {
            Event::Send { .. } => if keep(t, k) { p.push(t.last()) } else { p },
            _ => p.push(t.last()),
        }
    }
}

/// A send is kept if its thread belongs to `k` in the full run's thread table.
/// Thread keys never change, so this equals its key at send time.
pub open spec fn keep(t: Seq<Event>, k: Key) -> bool
    recommends t.len() > 0,
{
    match t.last() {
        Event::Send { th, .. } => !threads_of(t).contains_key(th) || threads_of(t)[th] == k,
        _ => true,
    }
}

pub open spec fn init() -> State {
    State { threads: Map::empty(), pipes: Map::empty(), used: Set::empty(), held: Set::empty(), store: Map::empty() }
}

pub open spec fn threads_of(t: Seq<Event>) -> Map<ThreadId, Key> {
    run(init(), t.drop_last()).threads
}

/// Every channel a thread holds names a pipeline that is closed or has the thread's key.
pub open spec fn inv(s: State) -> bool {
    &&& forall|th: ThreadId, p: PipelineId| #[trigger] s.held.contains((th, p)) ==>
        s.threads.contains_key(th) && s.used.contains(p)
        && (s.pipes.contains_key(p) ==> s.pipes[p] == s.threads[th])
    &&& forall|p: PipelineId| #[trigger] s.pipes.contains_key(p) ==> s.used.contains(p)
}

proof fn lemma_inv_step(s: State, e: Event)
    requires inv(s),
    ensures inv(step(s, e)),
{
    let s2 = step(s, e);
    assert forall|th: ThreadId, p: PipelineId| #[trigger] s2.held.contains((th, p)) implies
        s2.threads.contains_key(th) && s2.used.contains(p)
        && (s2.pipes.contains_key(p) ==> s2.pipes[p] == s2.threads[th]) by {
        if let Event::Create { p: q, th: t } = e {
            if !s.used.contains(q) && s.threads.contains_key(t) && p == q {
                if th != t { assert(s.held.contains((th, p))); }
            }
        }
    }
}

proof fn lemma_inv_run(t: Seq<Event>)
    ensures inv(run(init(), t)),
    decreases t.len(),
{
    if t.len() > 0 { lemma_inv_run(t.drop_last()); lemma_inv_step(run(init(), t.drop_last()), t.last()); }
}

/// Everything but the store is decided by constellation events plus which sends are
/// accepted; sends only change the store.
pub open spec fn same_ctl(a: State, b: State) -> bool {
    a.threads == b.threads && a.pipes == b.pipes && a.used == b.used && a.held == b.held
}

proof fn lemma_ctl(s: State, e: Event)
    ensures (e is Send) ==> same_ctl(step(s, e), s),
{}

/// Main theorem: partition `k`'s store entry and the control state are the same whether
/// or not other partitions' (possibly compromised) threads sent anything.
proof fn theorem_noninterference(t: Seq<Event>, k: Key)
    ensures
        same_ctl(run(init(), t), run(init(), purge(t, k))),
        get(run(init(), t), k) == get(run(init(), purge(t, k)), k),
    decreases t.len(),
{
    if t.len() > 0 {
        let t0 = t.drop_last();
        let e = t.last();
        let a = run(init(), t0);
        let b = run(init(), purge(t0, k));
        theorem_noninterference(t0, k);
        lemma_inv_run(t0);
        lemma_ctl(a, e);
        let kept = match e { Event::Send { .. } => keep(t, k), _ => true };
        if kept {
            assert(purge(t, k).drop_last() =~= purge(t0, k));
            assert(purge(t, k).last() == e);
            if let Event::Send { th, p, req } = e {
                if a.held.contains((th, p)) && a.pipes.contains_key(p) {
                    assert(a.pipes[p] == a.threads[th]);
                    assert(threads_of(t) == a.threads);
                }
            }
        } else {
            assert(purge(t, k) =~= purge(t0, k));
            if let Event::Send { th, p, req } = e {
                if a.held.contains((th, p)) && a.pipes.contains_key(p) {
                    assert(threads_of(t) == a.threads);
                    assert(a.pipes[p] == a.threads[th]);
                    assert(a.pipes[p] != k);
                }
            }
        }
    }
}

fn main() {}

} // verus!
