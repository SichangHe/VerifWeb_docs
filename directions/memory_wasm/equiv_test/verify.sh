#!/bin/sh
# Checks statement.rs (must verify) and five_loose.rs (must fail exactly at the lines marked FAILS).
# Needs `verus` and rustup on PATH. Run under the machine's memory limiter if there is one.
cd "$(dirname "$0")" || exit 1
tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT
verus statement.rs >"$tmp/s" 2>&1 || { cat "$tmp/s"; echo "FAIL: statement.rs"; exit 1; }
grep 'verification results' "$tmp/s"
! grep -v '^ *//' statement.rs | grep -nE '\b(assume|admit)\(|external_body' || { echo "FAIL: trusted code"; exit 1; }
verus five_loose.rs --multiple-errors 20 >"$tmp/l" 2>&1 && { echo "FAIL: five_loose.rs verified"; exit 1; }
want=$(grep -n '// FAILS$' five_loose.rs | cut -d: -f1 | tr '\n' ' ')
got=$(grep -E '^ *[0-9]+ \|.*// FAILS' "$tmp/l" | awk '{print $1}' | sort -nu | tr '\n' ' ')
errors=$(grep -c '^error: postcondition not satisfied' "$tmp/l")
grep 'verification results' "$tmp/l"
echo "expected failures at lines: $want"
echo "failed at lines:            $got"
[ "$want" = "$got" ] && [ "$errors" = 5 ] || { cat "$tmp/l"; echo "FAIL: five_loose.rs"; exit 1; }
echo OK
