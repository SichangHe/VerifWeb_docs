//! Verified exec port of Servo's web storage grant registry (components/storage/webstorage/mod.rs):
//! `Grant`, `Grant::allows`, `script_may_send`, grant handling, and the data/Clone effects.
//! Connects to lifecycle.rs: Key = registered domain (site); a loop's grant plays the role of
//! `threads[th]`; "first grant fixes the site" is the model's "Spawn once per key".
//! Abstracted: ids are u64, Host/ImmutableOrigin are u64, `registered_domain` is trusted,
//! the store is one i64 per site (as in lifecycle.rs), message payloads are dropped.
use vstd::prelude::*;
use vstd::hash_map::HashMapWithView;
use vstd::hash_set::HashSetWithView;
use vstd::std_specs::hash::*;

verus! {

broadcast use vstd::std_specs::hash::group_hash_axioms;

pub type LoopId = u64;   // ScriptEventLoopId
pub type ViewId = u64;   // WebViewId
pub type Site = u64;     // Host (registered domain)
pub type Origin = u64;   // ImmutableOrigin

/// Trusted: Servo's `origin_registered_domain_name`, deterministic and pure.
pub uninterp spec fn spec_rd(o: Origin) -> Option<Site>;

#[verifier::external_body]
pub fn registered_domain(o: Origin) -> (r: Option<Site>)
    ensures r == spec_rd(o),
{
    unimplemented!() // in Servo: origin_registered_domain_name(&o)
}

/// Script-sendable messages (WebStorageThreadMsg minus payloads). `Other` stands for
/// ListOrigins, ClearDataForSites, Exit, CollectMemoryReport, Grant, nested FromScript.
pub enum Msg {
    Read { webview: ViewId, origin: Origin },
    Write { webview: ViewId, origin: Origin, val: i64 },
    Clone { src: ViewId, dest: ViewId },
    Other,
}

pub struct Grant {
    pub site: Option<Site>,
    pub webviews: HashSetWithView<ViewId>,
}

impl Grant {
    pub open spec fn allows_spec(self, webview: ViewId, o: Origin) -> bool {
        self.webviews@.contains(webview) && self.site is Some && spec_rd(o) == self.site
    }

    pub fn allows(&self, webview: ViewId, o: Origin) -> (r: bool)
        requires self.webviews.well_formed(),
        ensures r == self.allows_spec(webview, o),
    {
        if !self.webviews.contains(&webview) { return false; }
        match self.site {
            None => false,
            Some(s) => match registered_domain(o) { Some(d) => d == s, None => false },
        }
    }
}

pub struct Manager {
    pub grants: HashMapWithView<LoopId, Grant>,
    /// webviews that have session data (Servo: `session_data.contains_key`)
    pub session: HashSetWithView<ViewId>,
    /// per-site data (lifecycle.rs `store`)
    pub store: HashMapWithView<Site, i64>,
}

impl Manager {
    pub open spec fn wf(self) -> bool {
        &&& self.grants.well_formed() && self.session.well_formed() && self.store.well_formed()
        &&& forall|el: LoopId| #[trigger] self.grants@.contains_key(el) ==> self.grants@[el].webviews.well_formed()
    }

    pub open spec fn grant_of(self, el: LoopId) -> Option<Grant> {
        if self.grants@.contains_key(el) { Some(self.grants@[el]) } else { None }
    }

    /// Spec of `script_may_send`.
    pub open spec fn may_send_spec(self, el: LoopId, m: Msg) -> bool {
        match self.grant_of(el) {
            None => false,
            Some(g) => match m {
                Msg::Read { webview, origin } => g.allows_spec(webview, origin),
                Msg::Write { webview, origin, .. } => g.allows_spec(webview, origin),
                Msg::Clone { src, dest } =>
                    g.webviews@.contains(src) && g.webviews@.contains(dest) && !self.session@.contains(dest),
                Msg::Other => false,
            },
        }
    }

    pub fn script_may_send(&self, el: LoopId, m: &Msg) -> (r: bool)
        requires self.wf(),
        ensures r == self.may_send_spec(el, *m),
    {
        match self.grants.get(&el) {
            None => false,
            Some(g) => match m {
                Msg::Read { webview, origin } => g.allows(*webview, *origin),
                Msg::Write { webview, origin, .. } => g.allows(*webview, *origin),
                Msg::Clone { src, dest } =>
                    g.webviews.contains(src) && g.webviews.contains(dest) && !self.session.contains(dest),
                Msg::Other => false,
            },
        }
    }

    /// Constellation's `Grant { event_loop, webview, site }`: first site wins, webviews accumulate.
    pub fn handle_grant(&mut self, el: LoopId, webview: ViewId, site: Option<Site>)
        requires old(self).wf(),
        ensures
            final(self).wf(),
            // first grant fixes the site; later grants never change a set site
            old(self).grant_of(el) is Some && old(self).grant_of(el).unwrap().site is Some ==>
                final(self).grant_of(el).unwrap().site == old(self).grant_of(el).unwrap().site,
            // site: old if set, else the offered one
            final(self).grant_of(el) is Some,
            final(self).grant_of(el).unwrap().site ==
                (if old(self).grant_of(el) is Some && old(self).grant_of(el).unwrap().site is Some
                    { old(self).grant_of(el).unwrap().site } else { site }),
            final(self).grant_of(el).unwrap().webviews@.contains(webview),
            // other loops untouched; store/session untouched
            forall|o: LoopId| o != el ==> final(self).grant_of(o) == old(self).grant_of(o)
                || (final(self).grant_of(o) is Some && old(self).grant_of(o) is Some
                    && final(self).grant_of(o).unwrap().site == old(self).grant_of(o).unwrap().site
                    && final(self).grant_of(o).unwrap().webviews@ == old(self).grant_of(o).unwrap().webviews@),
            final(self).store@ == old(self).store@,
            final(self).session@ == old(self).session@,
    {
        let (new_site, mut views) = match self.grants.remove(&el) {
            Some(g) => (match g.site { Some(s) => Some(s), None => site }, g.webviews),
            None => (site, HashSetWithView::new()),
        };
        views.insert(webview);
        self.grants.insert(el, Grant { site: new_site, webviews: views });
    }

    /// Serve an accepted request. Writes go to the key computed from the *grant*
    /// (and equal to the origin's registered domain by acceptance), nowhere else.
    pub fn serve(&mut self, el: LoopId, m: &Msg) -> (out: Option<i64>)
        requires old(self).wf(), old(self).may_send_spec(el, *m),
        ensures
            final(self).wf(),
            final(self).grants@ == old(self).grants@,
            // every touched key is the loop's own site; other sites' entries are unchanged
            forall|k: Site| Some(k) != old(self).grant_of(el).unwrap().site ==>
                final(self).store@.contains_key(k) == old(self).store@.contains_key(k)
                && (final(self).store@.contains_key(k) ==> final(self).store@[k] == old(self).store@[k]),
            // reads return only own-site data
            !(m is Read) ==> out is None,
            match *m {
                Msg::Read { origin, .. } =>
                    final(self).store@ == old(self).store@
                    && final(self).session@ == old(self).session@
                    && old(self).grant_of(el).unwrap().site == spec_rd(origin)
                    && out == Some(if old(self).store@.contains_key(spec_rd(origin).unwrap())
                        { old(self).store@[spec_rd(origin).unwrap()] } else { 0i64 }),
                Msg::Write { origin, val, .. } =>
                    final(self).session@ == old(self).session@
                    && old(self).grant_of(el).unwrap().site == spec_rd(origin)
                    && final(self).store@ == old(self).store@.insert(spec_rd(origin).unwrap(), val)
                    && out is None,
                _ => true,
            },
            // Clone: adds only `dest` (a webview of this loop's grant) that had no data
            match *m {
                Msg::Clone { src, dest } =>
                    final(self).store@ == old(self).store@
                    && !old(self).session@.contains(dest)
                    && old(self).grant_of(el).unwrap().webviews@.contains(dest)
                    && old(self).grant_of(el).unwrap().webviews@.contains(src)
                    && final(self).session@ == old(self).session@.insert(dest),
                _ => true,
            },
    {
        let site = match self.grants.get(&el) { Some(g) => g.site, None => None };
        match m {
            Msg::Read { origin, .. } => {
                // acceptance gives rd(origin) == grant site
                let k = site.unwrap();
                match self.store.get(&k) { Some(v) => Some(*v), None => Some(0) }
            },
            Msg::Write { val, .. } => {
                let k = site.unwrap();
                self.store.insert(k, *val);
                None
            },
            Msg::Clone { dest, .. } => {
                self.session.insert(*dest);
                None
            },
            Msg::Other => None, // unreachable: not accepted
        }
    }

    /// Whole script-message path (`FromScript` arm of `start`): drop or serve.
    pub fn from_script(&mut self, el: LoopId, m: &Msg) -> (out: Option<i64>)
        requires old(self).wf(),
        ensures
            final(self).wf(),
            final(self).grants@ == old(self).grants@,
            !old(self).may_send_spec(el, *m) ==> final(self).store@ == old(self).store@
                && final(self).session@ == old(self).session@ && out is None,
            // always: only the loop's own site key may change (none if it has no grant site)
            forall|k: Site| (old(self).grant_of(el) is None || Some(k) != old(self).grant_of(el).unwrap().site) ==>
                final(self).store@.contains_key(k) == old(self).store@.contains_key(k)
                && (final(self).store@.contains_key(k) ==> final(self).store@[k] == old(self).store@[k]),
            // lifecycle.rs `step`/`output` for Send: an accepted write is `store.insert(key, val)`
            // and an accepted read is `get(store, key)`, with key = the loop's grant site
            // (lifecycle's pipes[p] == threads[th]), never the request's claim.
            match *m {
                Msg::Write { val, .. } => old(self).may_send_spec(el, *m) ==>
                    final(self).store@ == old(self).store@.insert(thread_key(*old(self), el).unwrap(), val),
                Msg::Read { .. } => old(self).may_send_spec(el, *m) ==>
                    out == Some(lc_get(old(self).store@, thread_key(*old(self), el).unwrap())),
                _ => true,
            },
            // a read result is the loop's own site's value
            (out is Some) ==> (m is Read && old(self).grant_of(el) is Some
                && old(self).grant_of(el).unwrap().site is Some
                && out.unwrap() == (if old(self).store@.contains_key(old(self).grant_of(el).unwrap().site.unwrap())
                    { old(self).store@[old(self).grant_of(el).unwrap().site.unwrap()] } else { 0i64 })),
    {
        if self.script_may_send(el, m) {
            let out = self.serve(el, m);
            proof {
                if let Msg::Read { origin, .. } = *m {
                    assert(old(self).grant_of(el).unwrap().site == spec_rd(origin));
                }
            }
            out
        } else { None }
    }
}

pub open spec fn lc_get(store: Map<Site, i64>, k: Site) -> i64 {
    if store.contains_key(k) { store[k] } else { 0 }
}

/// lifecycle.rs link. View a manager as the model's partition table: loop -> key (grant site).
/// `thread_key` is lifecycle's `threads[th]`; `from_script` ensures above are exactly its
/// `Send` step: store changes only at `threads[th]`, replies read `get(store, threads[th])`,
/// rejected sends change nothing; `handle_grant` ensures are `Spawn`'s "key fixed once set".
pub open spec fn thread_key(m: Manager, el: LoopId) -> Option<Site> {
    match m.grant_of(el) { Some(g) => g.site, None => None }
}

/// Trace-level consequence (inductive step shape of lifecycle's noninterference): for any loop
/// whose key is k, a from_script step leaves every other partition's entry unchanged.
proof fn lemma_step_frame(m0: Manager, m1: Manager, el: LoopId, k: Site)
    requires
        thread_key(m0, el) == Some(k),
        forall|j: Site| Some(j) != thread_key(m0, el) ==>
            #[trigger] m1.store@.contains_key(j) == m0.store@.contains_key(j)
            && (m1.store@.contains_key(j) ==> m1.store@[j] == m0.store@[j]),
    ensures
        forall|j: Site| j != k ==> (m1.store@.contains_key(j) == m0.store@.contains_key(j)
            && (m1.store@.contains_key(j) ==> m1.store@[j] == m0.store@[j])),
{
    assert forall|j: Site| j != k implies (m1.store@.contains_key(j) == m0.store@.contains_key(j)
        && (m1.store@.contains_key(j) ==> m1.store@[j] == m0.store@[j])) by {
        assert(Some(j) != thread_key(m0, el));
    }
}

fn main() {}

} // verus!
