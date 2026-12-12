#!/bin/bash
# Each mutation weakens the check; verification must FAIL.
V=~/vl_servo_agent/1proc_iso/tools/verus-x86-linux/verus
cd "$(dirname "$0")"
run(){ name="$1"; shift; python3 - "$@" <<'PY'
import sys
a,b=sys.argv[1],sys.argv[2]
s=open('storage_exec.rs').read()
assert s.count(a)>=1,a
open('/tmp/mut_se.rs','w').write(s.replace(a,b))
PY
 echo "== $name: $(nice -n 19 $V /tmp/mut_se.rs 2>&1 | grep 'verification results')"; }
# 1 drop site check in allows (spec and exec together)
run "allows ignores site" "self.webviews@.contains(webview) && self.site is Some && spec_rd(o) == self.site" "self.webviews@.contains(webview)"
run "exec allows ignores site (spec kept)" "Some(s) => match registered_domain(o) { Some(d) => d == s, None => false }," "Some(_) => true,"
run "Clone drops session check" "g.webviews.contains(src) && g.webviews.contains(dest) && !self.session.contains(dest)" "g.webviews.contains(src) && g.webviews.contains(dest)"
run "grant overwrites site" "Some(g) => (match g.site { Some(s) => Some(s), None => site }, g.webviews)," "Some(g) => (site, g.webviews),"
run "write to claimed-origin key not grant (Other accepted)" "Msg::Other => false," "Msg::Other => true,"
