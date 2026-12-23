#!/bin/bash
# Each mutation weakens the code; verification must FAIL (errors > 0).
V="$(cd "$(dirname "$0")/.." && pwd)/tools/verus-x86-linux/verus"
export PATH=$HOME/.cargo/bin:$PATH
cd "$(dirname "$0")"
run(){ name="$1"; shift; python3 - "$@" <<'PY'
import sys
a,b=sys.argv[1],sys.argv[2]
s=open('net_exec.rs').read()
assert s.count(a)>=1,a
open('/tmp/mut_ne.rs','w').write(s.replace(a,b,1))
PY
 echo "== $name: $(nice -n 19 $V /tmp/mut_ne.rs 2>&1 | grep 'verification results')"; }
run "grant overwrites" "if !self.grants.contains_key(&el) {
            self.grants.insert" "{
            self.grants.insert"
run "None site shares one opaque key" "None => Key::Opaque(el) }
}" "None => Key::Opaque(0) }
}"
run "Exit accepted (exec)" "Msg::Store { .. } | Msg::Load { .. } | Msg::History { .. } | Msg::Mediator { .. } => true,
        Msg::Exit |" "Msg::Store { .. } | Msg::Load { .. } | Msg::History { .. } | Msg::Mediator { .. } | Msg::Exit => true,
        Msg::Exit |"
run "ClearCache accepted" "Msg::Store { .. } | Msg::Load { .. } | Msg::History { .. } | Msg::Mediator { .. } => true,
        Msg::Exit |" "Msg::Store { .. } | Msg::Load { .. } | Msg::History { .. } | Msg::Mediator { .. } | Msg::ClearCache => true,
        Msg::Exit |"
run "no grant => base state" "let key = match self.grants.get(&el) { None => return None, Some(k) => *k };" "let key = match self.grants.get(&el) { None => Key::Opaque(0), Some(k) => *k };"
run "mediator ignores origin" "if allowed { Some(Target::Part(key)) } else { None }" "Some(Target::Part(key))"
run "mediator allows opaque" "Key::Opaque(_) => false," "Key::Opaque(_) => true,"
run "write goes to wrong partition (fixed key 0)" "self.put_state(k, apply_exec(p, m));" "self.put_state(Key::Site(0), apply_exec(p, m));"
run "write to Hsts clobbers cookie" "Field::Hsts => PState { hsts: *v, ..p }, Field::Pool => PState { pool: *v, ..p },
        }," "Field::Hsts => PState { cookie: *v, ..p }, Field::Pool => PState { pool: *v, ..p },
        },"
run "everything routed to base" "_ => Some(Target::Part(key))," "_ => Some(Target::Base),"
