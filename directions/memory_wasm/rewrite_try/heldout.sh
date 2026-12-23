#!/bin/sh
# ./heldout.sh SITE FROM VERSION...: records 10 plain and 10 exploring unseen seeds on the original (once), then checks each version, normal and strict.
. ./env.sh; site=$1 a=$2; shift 2; b=$((a+9)) c=$((a+10)) d=$((a+19)); export JOBS=10 SHOTS=1
[ -e data/$site/traces/$d.json ] || { node monkey.mjs trace $site $a $b; EXPLORE=1 node monkey.mjs trace $site $c $d; } > data/$site/heldout-$a-trace.txt 2>&1
for v in "$@"; do for m in "" 1; do STRICT=$m node monkey.mjs check $site $v $a $d > data/$site/heldout-$a-$v-strict$m.txt 2>&1; echo "$v strict=$m $(tail -1 data/$site/heldout-$a-$v-strict$m.txt)"; done; done
