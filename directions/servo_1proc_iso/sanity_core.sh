#!/bin/bash
# Each weakened copy of isolation_core/lib.rs must fail Verus.
F=${1:-components/shared/isolation_core/lib.rs}  # run from the Servo checkout
VERUS=${VERUS:-verus}
export PATH=$HOME/.cargo/bin:$PATH
T=$(mktemp -d)
run() { # name, python replacement old, new
  python3 - "$F" "$T/m.rs" "$2" "$3" <<'P'
import sys; s=open(sys.argv[1]).read(); o,n=sys.argv[3],sys.argv[4]
assert s.count(o)==1, o; open(sys.argv[2],'w').write(s.replace(o,n))
P
  [ $? -ne 0 ] && { echo "BAD PATTERN: $1"; return; }
  out=$($VERUS --crate-type=lib "$T/m.rs" 2>&1); if [ $? -eq 0 ]; then echo "SURVIVED: $1"; else echo "killed: $1 ($(echo "$out" | grep -m1 -oE "error(\[E[0-9]+\])?: [^$]*"))"; fi
}
run "storage site check dropped" "g.site.is_some()
                    && same_site(claimed_site, &g.site)" "g.site.is_some()"
run "storage webview check dropped" "g.webviews.contains(webview) && g.top" "g.top"
run "clone session check dropped" "&& !*dest_has_session_data" ""
run "Other accepted" "            StorageRequest::Other => false,
        }
    }" "            StorageRequest::Other => true,
        }
    }"
run "grant overwrites site" "Some(s) => (g.top, Some(s), g.webviews)," "Some(s) => (g.top, site, g.webviews),"
run "net grant overwrites" "if !self.grants.contains_key(&el) {" "if true {"
run "net forbidden routed" "if let NetRequest::Forbidden = req { return Route::Drop; }" ""
run "mediator unchecked" "Some(o) => if o.eq(s) { Route::Partition(key) } else { Route::Drop }," "Some(o) => Route::Partition(key),"
run "in-partition routed to base" "_ => Route::Partition(key)," "_ => Route::Base,"
run "unlawful eq assumption dropped" "    &&& obeys_concrete_eq::<S>()
}" "}"
# top-level dimension (toplevel_partition.md)
run "TOP storage grant overwrites top" "Some(s) => (g.top, Some(s), g.webviews)," "Some(s) => (top, Some(s), g.webviews),"
run "TOP storage third-party collapsed to first-party" "if top.eq(site) { None } else { Some(top) }" "None"
run "TOP storage opaque top accepted" "g.webviews.contains(webview) && g.top.is_some() && g.site.is_some()" "g.webviews.contains(webview) && g.site.is_some()"
run "TOP net grant swaps top and frame" "let key = match (top, site) {
                (Some(t), Some(s)) => PartitionKey::Site(t, s)," "let key = match (top, site) {
                (Some(t), Some(s)) => PartitionKey::Site(s, t),"
run "TOP net mediator checks top site" "                PartitionKey::Site(_, s) => {
                    proof" "                PartitionKey::Site(s, _) => {
                    proof"
run "TOP storage top compared to wrong field" "if top.eq(site) { None } else { Some(top) }" "if top.eq(top) { None } else { Some(top) }"
# event loop choice (loop_split.md)
run "LOOP admits ignores the key" "Some((bound_top, bound_site)) => same_site(top, bound_top) && same_site(site, bound_site)," "Some((bound_top, bound_site)) => true,"
run "LOOP admits ignores top" "same_site(top, bound_top) && same_site(site, bound_site)," "same_site(site, bound_site),"
run "LOOP admits ignores site" "same_site(top, bound_top) && same_site(site, bound_site)," "same_site(top, bound_top),"
run "LOOP admits ignores private browsing" "if private != self.private { return false; }" ""
run "LOOP bind without check" "if !self.admits(private, &top, &site) { return false; }" ""
run "LOOP bind forgets the key" "if self.split { self.key = Some((top, site)); }" ""
run "LOOP setting ignored" "LoopBinding { split, private, key: None }
    }

    /// Whether" "LoopBinding { split: false, private, key: None }
    }

    /// Whether"
run "LOOP restricted with the setting off" "if !self.split { return true; }" ""
run "LOOP lookup key without top" "(true, Some(top), Some(site)) => Some(LoopKey { top: Some(top), site })," "(true, Some(top), Some(site)) => Some(LoopKey { top: None, site }),"
run "LOOP opaque top shares by lookup" "(true, Some(top), Some(site)) => Some(LoopKey { top: Some(top), site })," "(true, top, Some(site)) => Some(LoopKey { top, site }),"
# the theorems, with a weaker rule in the specification itself
run "LOOP spec: admits ignores top" "b.key == Some((g.1, g.2))))
}" "b.key->Some_0.1 == g.2))
}"
run "LOOP spec: later grants replace the key without check" "    if b.split && loop_admits_spec(b, g) {" "    if b.split {"
run "LOOP theorem without the setting" "        loop_holds(new_binding(true, private), attempts, i),
        loop_holds(new_binding(true, private), attempts, j),
    ensures attempts[i] == attempts[j], attempts[i].0 == private," "        loop_holds(new_binding(false, private), attempts, i),
        loop_holds(new_binding(false, private), attempts, j),
    ensures attempts[i] == attempts[j], attempts[i].0 == private,"
# navigation: redirects and sandboxed responses (redirects.md)
run "NAV any URL admitted" "if same_site(claimed, &self.url) { return true; }" "if true { return true; }"
run "NAV URL of the granted site refused" "(Some(claimed), Some(granted)) => claimed.eq(granted)," "(Some(claimed), Some(granted)) => false,"
run "NAV sandbox ignored" "let grant = if sandboxed { DocumentGrant::Opaque }
            else if inherits" "let grant = if inherits"
run "NAV about:blank gets no site" "else if inherits { DocumentGrant::Inherited(creator) }
            else { DocumentGrant::Url };" "else { DocumentGrant::Url };"
run "NAV sandboxed document granted its URL's site" "            DocumentGrant::Inherited(site) => site.as_ref(),
            DocumentGrant::Opaque => None," "            DocumentGrant::Inherited(site) => site.as_ref(),
            DocumentGrant::Opaque => self.url.as_ref(),"
run "NAV redirect from another site accepted" "if !self.admits_url(&from) || to.is_none() { return None; }" "if to.is_none() { return None; }"
run "NAV redirect to no site accepted" "if !self.admits_url(&from) || to.is_none() { return None; }" "if !self.admits_url(&from) { return None; }"
run "NAV redirect keeps the first site" "Some(Self::new(sandboxed, false, None, to))" "Some(Self::new(sandboxed, false, None, from))"
run "NAV redirect ends the sandbox" "Some(Self::new(sandboxed, false, None, to))" "Some(Self::new(false, false, None, to))"
run "NAV handed over response granted a site" "Some(Self::new(true, false, None, from))" "Some(Self::new(false, false, None, from))"
run "NAV response of another site handed over" "if !self.admits_url(&from) { return None; }" ""
run "NAV spec: URL not compared with the grant" "claimed == self.url_spec() || (claimed is Some && claimed == self.granted_spec())" "true"
run "NAV spec: redirect ends the sandbox" "Some(document_site_spec(self.grant is Opaque, false, None, to))" "Some(document_site_spec(false, false, None, to))"
run "NAV spec: handed over response keeps the site" "Some(document_site_spec(true, false, None, from))" "Some(document_site_spec(self.grant is Opaque, false, None, from))"
run "NAV theorem: about:blank with the URL of another site" "        inherits ==> url is None,
" ""
rm -rf $T
