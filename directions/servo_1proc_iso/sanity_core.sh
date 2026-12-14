#!/bin/bash
# Each weakened copy of isolation_core/lib.rs must fail Verus.
F=${1:-/mnt/home/sichang/agents/servo_1proc_iso/src/components/shared/isolation_core/lib.rs}
VERUS=/mnt/home/sichang/agents/servo_1proc_iso/tools/verus-x86-linux/verus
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
rm -rf $T
