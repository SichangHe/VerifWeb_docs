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
  if $VERUS --crate-type=lib "$T/m.rs" >/dev/null 2>&1; then echo "SURVIVED: $1"; else echo "killed: $1"; fi
}
run "storage site check dropped" "g.site.is_some() && same_site(claimed_site, &g.site)" "g.site.is_some()"
run "storage webview check dropped" "g.webviews.contains(webview) && g.site" "g.site"
run "clone session check dropped" "&& !*dest_has_session_data" ""
run "Other accepted" "            StorageRequest::Other => false,
        }
    }" "            StorageRequest::Other => true,
        }
    }"
run "grant overwrites site" "Some(g) => (match g.site { Some(s) => Some(s), None => site }, g.webviews)" "Some(g) => (site, g.webviews)"
run "net grant overwrites" "if !self.grants.contains_key(&el) {" "if true {"
run "net forbidden routed" "if let NetRequest::Forbidden = req { return Route::Drop; }" ""
run "mediator unchecked" "Some(o) => if o.eq(s) { Route::Partition(key) } else { Route::Drop }," "Some(o) => Route::Partition(key),"
run "in-partition routed to base" "_ => Route::Partition(key)," "_ => Route::Base,"
run "unlawful eq assumption dropped" "    &&& obeys_concrete_eq::<S>()
}" "}"
rm -rf $T
