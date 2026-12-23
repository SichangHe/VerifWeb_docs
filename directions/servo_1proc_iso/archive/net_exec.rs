//! Verified exec port of Servo's net partition routing (components/net/partition.rs):
//! `PartitionKey::from_grant`, `PartitionGroup::grant`, `script_may_send`, `route`, and the
//! per-partition state effects. Same shape as storage_exec.rs / lifecycle.rs: the partition key is
//! derived from the grant (the model's `threads[th]`), never from the message.
//! Abstracted: ids/hosts/origins are u64; `registered_domain` is trusted; each partition's
//! `HttpState` is a `PState` of six i64 cells (cookie jar, HTTP cache, auth cache, CORS cache,
//! HSTS list, connection pool) plus `hist` (history states; only meaningful in the base state);
//! payloads, channels, disk, Arc sharing are dropped. Only the script path (`FromScript`) and the
//! grant are modeled; the unscoped (trusted) sender's other effects (clear/list all) are out of scope.
use vstd::prelude::*;
use vstd::hash_map::HashMapWithView;
use vstd::std_specs::hash::*;

verus! {

broadcast use vstd::std_specs::hash::group_hash_axioms;

pub type LoopId = u64;   // ScriptEventLoopId
pub type Site = u64;     // Host (registered domain)
pub type Origin = u64;   // ImmutableOrigin

#[verifier::external_body]
pub uninterp spec fn spec_rd(o: Origin) -> Option<Site>;

#[verifier::external_body]
pub fn registered_domain(o: Origin) -> (r: Option<Site>)
    ensures r == spec_rd(o),
{
    unimplemented!() // in Servo: origin_registered_domain_name(&o)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Key { Site(Site), Opaque(LoopId) }

/// `PartitionKey::from_grant`
pub open spec fn from_grant_spec(el: LoopId, site: Option<Site>) -> Key {
    match site { Some(s) => Key::Site(s), None => Key::Opaque(el) }
}

pub fn from_grant(el: LoopId, site: Option<Site>) -> (k: Key)
    ensures k == from_grant_spec(el, site),
{
    match site { Some(s) => Key::Site(s), None => Key::Opaque(el) }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Field { Cookie, Cache, Auth, Cors, Hsts, Pool }

/// Abstract `HttpState`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PState { pub cookie: i64, pub cache: i64, pub auth: i64, pub cors: i64, pub hsts: i64, pub pool: i64, pub hist: i64 }

pub const EMPTY: PState = PState { cookie: 0, cache: 0, auth: 0, cors: 0, hsts: 0, pool: 0, hist: 0 };

pub open spec fn get_f(p: PState, f: Field) -> i64 {
    match f { Field::Cookie => p.cookie, Field::Cache => p.cache, Field::Auth => p.auth,
              Field::Cors => p.cors, Field::Hsts => p.hsts, Field::Pool => p.pool }
}
pub open spec fn set_f(p: PState, f: Field, v: i64) -> PState {
    match f {
        Field::Cookie => PState { cookie: v, ..p }, Field::Cache => PState { cache: v, ..p },
        Field::Auth => PState { auth: v, ..p }, Field::Cors => PState { cors: v, ..p },
        Field::Hsts => PState { hsts: v, ..p }, Field::Pool => PState { pool: v, ..p },
    }
}

/// CoreResourceMsg classes. `Store`/`Load` stand for the allowed messages that read/write a
/// per-partition store (Fetch, cookie get/set/delete, ...). Denied variants are the global ones.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    Store { f: Field, v: i64 },
    Load { f: Field },
    History { v: i64 },            // Get/Set/RemoveHistoryState: base state
    Mediator { origin: Origin },   // NetworkMediator(_, origin)
    Exit, ListCookies, GetCacheEntries, ClearCache, DeleteCookiesForSites, DeleteSessionCookies,
    Embedder, StoreCacheToDisk, CollectMemoryReport, TokenFile, GrantEventLoop, FromScript,
}

pub open spec fn may_send_kind(m: Msg) -> bool {
    match m {
        Msg::Store { .. } | Msg::Load { .. } | Msg::History { .. } | Msg::Mediator { .. } => true,
        _ => false,
    }
}

/// `script_may_send`
pub fn script_may_send(m: &Msg) -> (r: bool)
    ensures r == may_send_kind(*m),
{
    match m {
        Msg::Store { .. } | Msg::Load { .. } | Msg::History { .. } | Msg::Mediator { .. } => true,
        Msg::Exit | Msg::ListCookies | Msg::GetCacheEntries | Msg::ClearCache
        | Msg::DeleteCookiesForSites | Msg::DeleteSessionCookies | Msg::Embedder
        | Msg::StoreCacheToDisk | Msg::CollectMemoryReport | Msg::TokenFile
        | Msg::GrantEventLoop | Msg::FromScript => false,
    }
}

/// Effect of an accepted message on a state.
pub open spec fn apply(p: PState, m: Msg) -> PState {
    match m {
        Msg::Store { f, v } => set_f(p, f, v),
        Msg::History { v } => PState { hist: v, ..p },
        Msg::Mediator { .. } => set_f(p, Field::Cors, 1),
        _ => p,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Target { Base, Part(Key) }

pub struct Group {
    pub grants: HashMapWithView<LoopId, Key>,
    pub sites: HashMapWithView<Site, PState>,       // states[Key::Site(_)]
    pub opaques: HashMapWithView<LoopId, PState>,   // states[Key::Opaque(_)]
    pub base: PState,
}

impl Group {
    pub open spec fn wf(self) -> bool {
        &&& self.grants.well_formed() && self.sites.well_formed() && self.opaques.well_formed()
        // an opaque partition belongs to exactly the loop it is named after
        &&& forall|l: LoopId| #[trigger] self.grants@.contains_key(l) ==>
                (self.grants@[l] is Opaque ==> self.grants@[l] == Key::Opaque(l))
    }

    pub open spec fn grant_of(self, el: LoopId) -> Option<Key> {
        if self.grants@.contains_key(el) { Some(self.grants@[el]) } else { None }
    }

    /// `states.get(key)`
    pub open spec fn state_of(self, k: Key) -> Option<PState> {
        match k {
            Key::Site(s) => if self.sites@.contains_key(s) { Some(self.sites@[s]) } else { None },
            Key::Opaque(l) => if self.opaques@.contains_key(l) { Some(self.opaques@[l]) } else { None },
        }
    }
    /// state, or a fresh one (`state_for` creates lazily)
    pub open spec fn cur(self, k: Key) -> PState {
        match self.state_of(k) { Some(p) => p, None => EMPTY }
    }

    /// Spec of `route`.
    pub open spec fn route_spec(self, el: LoopId, m: Msg) -> Option<Target> {
        if !may_send_kind(m) { None } else {
            match self.grant_of(el) {
                None => None,
                Some(key) => match m {
                    Msg::History { .. } => Some(Target::Base),
                    Msg::Mediator { origin } =>
                        if key is Site && spec_rd(origin) == Some(key->Site_0) { Some(Target::Part(key)) } else { None },
                    _ => Some(Target::Part(key)),
                },
            }
        }
    }

    /// `PartitionGroup::grant`: first grant fixes the partition.
    pub fn grant(&mut self, el: LoopId, site: Option<Site>)
        requires old(self).wf(),
        ensures
            final(self).wf(),
            final(self).grant_of(el) == (if old(self).grant_of(el) is Some { old(self).grant_of(el) }
                else { Some(from_grant_spec(el, site)) }),
            forall|o: LoopId| o != el ==> final(self).grant_of(o) == old(self).grant_of(o),
            final(self).sites@ == old(self).sites@, final(self).opaques@ == old(self).opaques@,
            final(self).base == old(self).base,
    {
        if !self.grants.contains_key(&el) {
            self.grants.insert(el, from_grant(el, site));
        }
    }

    fn get_state(&self, k: Key) -> (p: PState)
        requires self.wf(),
        ensures p == self.cur(k),
    {
        match k {
            Key::Site(s) => match self.sites.get(&s) { Some(p) => *p, None => EMPTY },
            Key::Opaque(l) => match self.opaques.get(&l) { Some(p) => *p, None => EMPTY },
        }
    }

    fn put_state(&mut self, k: Key, p: PState)
        requires old(self).wf(),
        ensures
            final(self).wf(), final(self).grants@ == old(self).grants@, final(self).base == old(self).base,
            final(self).state_of(k) == Some(p),
            forall|j: Key| j != k ==> final(self).state_of(j) == old(self).state_of(j),
    {
        match k {
            Key::Site(s) => { self.sites.insert(s, p); },
            Key::Opaque(l) => { self.opaques.insert(l, p); },
        }
    }

    /// `route`
    pub fn route(&self, el: LoopId, m: &Msg) -> (t: Option<Target>)
        requires self.wf(),
        ensures t == self.route_spec(el, *m),
    {
        if !script_may_send(m) { return None; }
        let key = match self.grants.get(&el) { None => return None, Some(k) => *k };
        match m {
            Msg::History { .. } => Some(Target::Base),
            Msg::Mediator { origin } => {
                let allowed = match key {
                    Key::Site(s) => match registered_domain(*origin) { Some(h) => h == s, None => false },
                    Key::Opaque(_) => false,
                };
                if allowed { Some(Target::Part(key)) } else { None }
            },
            _ => Some(Target::Part(key)),
        }
    }

    /// Process a routed message on the chosen state.
    pub fn serve(&mut self, t: Target, m: &Msg) -> (out: Option<i64>)
        requires old(self).wf(),
        ensures
            final(self).wf(), final(self).grants@ == old(self).grants@,
            out == (match *m { Msg::Load { f } => Some(get_f(match t { Target::Base => old(self).base,
                        Target::Part(k) => old(self).cur(k) }, f)), _ => None }),
            match t {
                Target::Base => final(self).base == apply(old(self).base, *m)
                    && (forall|j: Key| final(self).state_of(j) == old(self).state_of(j)),
                Target::Part(k) => final(self).base == old(self).base
                    && final(self).state_of(k) == Some(apply(old(self).cur(k), *m))
                    && (forall|j: Key| j != k ==> final(self).state_of(j) == old(self).state_of(j)),
            },
    {
        match t {
            Target::Base => {
                let out = match m { Msg::Load { f } => Some(match f {
                    Field::Cookie => self.base.cookie, Field::Cache => self.base.cache, Field::Auth => self.base.auth,
                    Field::Cors => self.base.cors, Field::Hsts => self.base.hsts, Field::Pool => self.base.pool }), _ => None };
                self.base = apply_exec(self.base, m);
                out
            },
            Target::Part(k) => {
                let p = self.get_state(k);
                let out = match m { Msg::Load { f } => Some(match f {
                    Field::Cookie => p.cookie, Field::Cache => p.cache, Field::Auth => p.auth,
                    Field::Cors => p.cors, Field::Hsts => p.hsts, Field::Pool => p.pool }), _ => None };
                self.put_state(k, apply_exec(p, m));
                out
            },
        }
    }

    /// Whole script-message path: route, then serve or drop.
    pub fn from_script(&mut self, el: LoopId, m: &Msg) -> (out: Option<i64>)
        requires old(self).wf(),
        ensures
            final(self).wf(), final(self).grants@ == old(self).grants@,
            // dropped: nothing changes, nothing is returned
            old(self).route_spec(el, *m) is None ==> final(self).base == old(self).base
                && final(self).sites@ == old(self).sites@ && final(self).opaques@ == old(self).opaques@
                && out is None,
            // global/denied message kinds are dropped
            !may_send_kind(*m) ==> old(self).route_spec(el, *m) is None,
            // no grant => dropped
            old(self).grant_of(el) is None ==> old(self).route_spec(el, *m) is None,
            // ISOLATION: every partition other than the loop's own granted one is untouched
            forall|j: Key| (old(self).grant_of(el) is None || Some(j) != old(self).grant_of(el))
                ==> final(self).state_of(j) == old(self).state_of(j),
            // the base state (shared with trusted sender) only changes by history messages
            !(*m is History) ==> final(self).base == old(self).base,
            // accepted non-history message: effect is exactly apply() on the granted partition
            (old(self).route_spec(el, *m) is Some && !(*m is History)) ==>
                final(self).state_of(old(self).grant_of(el).unwrap())
                    == Some(apply(old(self).cur(old(self).grant_of(el).unwrap()), *m)),
            // reads return the loop's own partition cell only
            (out is Some) ==> (*m is Load && old(self).grant_of(el) is Some
                && out == Some(get_f(old(self).cur(old(self).grant_of(el).unwrap()), (*m)->Load_f))),
            // NetworkMediator accepted only for the granted site's origins
            (*m is Mediator && old(self).route_spec(el, *m) is Some) ==>
                old(self).grant_of(el) == Some(Key::Site(spec_rd((*m)->Mediator_origin).unwrap())),
    {
        match self.route(el, m) {
            None => None,
            Some(t) => self.serve(t, m),
        }
    }
}

pub fn apply_exec(p: PState, m: &Msg) -> (r: PState)
    ensures r == apply(p, *m),
{
    match m {
        Msg::Store { f, v } => match f {
            Field::Cookie => PState { cookie: *v, ..p }, Field::Cache => PState { cache: *v, ..p },
            Field::Auth => PState { auth: *v, ..p }, Field::Cors => PState { cors: *v, ..p },
            Field::Hsts => PState { hsts: *v, ..p }, Field::Pool => PState { pool: *v, ..p },
        },
        Msg::History { v } => PState { hist: *v, ..p },
        Msg::Mediator { .. } => PState { cors: 1, ..p },
        _ => p,
    }
}

/// Distinct loops with distinct granted keys never share a state: a loop's key is `Site(rd)`
/// only via a grant, and `Opaque(l)` only for loop `l` itself (wf).
proof fn lemma_opaque_unshared(g: Group, a: LoopId, b: LoopId)
    requires g.wf(), g.grant_of(a) is Some, g.grant_of(a) == g.grant_of(b), g.grant_of(a).unwrap() is Opaque,
    ensures a == b,
{
    assert(g.grants@.contains_key(a) && g.grants@.contains_key(b));
}

/// Two loops granted different sites reach disjoint states, and a message from `a` leaves `b`'s
/// partition unchanged (instance of the from_script isolation clause).
proof fn lemma_cross_loop(m0: Group, m1: Group, a: LoopId, b: LoopId)
    requires
        m0.grant_of(a) is Some, m0.grant_of(b) is Some, m0.grant_of(a) != m0.grant_of(b),
        forall|j: Key| (m0.grant_of(a) is None || Some(j) != m0.grant_of(a)) ==> m1.state_of(j) == m0.state_of(j),
    ensures m1.state_of(m0.grant_of(b).unwrap()) == m0.state_of(m0.grant_of(b).unwrap()),
{}

fn main() {}

} // verus!
