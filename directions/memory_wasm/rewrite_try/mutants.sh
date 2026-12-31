#!/bin/sh
# ./mutants.sh SITE FROM: after mutants.py, runs every planted bug on the 20 seeds from FROM until one run catches it. One turn of one.sh (at most 80 minutes);
# bugs that already have a result in data/SITE/mutants/N.txt are skipped. Only seeds on which the bug-free rewrite passes count.
if [ -z "$TURN" ]; then TURN=1 LIMIT_S=4800 ./one.sh "$0" "$@"; cat "data/$1/mutants/"*.txt; exit; fi
site=$1 from=$2
for d in "data/$site/mutants"/*/; do
  n=$(basename "$d"); [ -s "data/$site/mutants/$n.txt" ] && continue
  found="missed"
  for i in $(seq "$from" $((from+19))); do
    grep -q 'same: 1/1' "data/$site/heldout/$site-js-$i.txt" || continue
    out=$(STRICT=1 timeout 300 node monkey.mjs check "$site" "../data/$site/mutants/$n" "$i" "$i" 2>/dev/null)
    case $out in *'same: 1/1'*) ;; *) found="caught by run $i: $(echo "$out" | head -1 | grep -o '"diff":.*' | cut -c1-300)"; break;; esac
  done
  echo "bug $n $found" > "data/$site/mutants/$n.txt"
done
