#!/bin/sh
# ./heldout.sh SITE FROM VERSION...: records 10 plain and 10 exploring unseen seeds on the original (once), then checks them on each VERSION (STRICT).
# All seeds share one turn in the queue of one.sh (at most 40 minutes); seeds that already have a result are skipped, so it can be stopped and started again.
if [ -z "$TURN" ]; then
  TURN=1 LIMIT_S=2400 ./one.sh "$0" "$@"; site=$1; shift 2
  for v in "$@"; do echo "$v: $(cat "data/$site/heldout/$v"-*.txt | grep -c 'same: 1/1') of $(ls "data/$site/heldout/$v"-*.txt | wc -l) runs the same"; done; exit
fi
site=$1 a=$2; shift 2; out=data/$site/heldout; mkdir -p "$out"
for i in $(seq "$a" $((a+19))); do
  [ -e "data/$site/traces/$i.json" ] || EXPLORE=$([ "$i" -ge $((a+10)) ] && echo 1) timeout 300 node monkey.mjs trace "$site" "$i" "$i" >> "$out/trace.txt" 2>&1
  for v in "$@"; do [ -s "$out/$v-$i.txt" ] || { STRICT=1 SHOTS=1 timeout 300 node monkey.mjs check "$site" "$v" "$i" "$i" 2>/dev/null > "$out/$v-$i.tmp"; mv "$out/$v-$i.tmp" "$out/$v-$i.txt"; }; done
done
