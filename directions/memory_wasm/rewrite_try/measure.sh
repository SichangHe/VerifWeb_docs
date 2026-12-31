#!/bin/sh
# ./measure.sh SITE FROM N VERSION...: memory, download and processor time of an empty page and of each VERSION on seeds FROM..FROM+N-1, in one turn of one.sh.
# Results: data/results/{cost,mem}-SITE-FROM.txt
if [ -z "$TURN" ]; then TURN=1 LIMIT_S=3600 exec ./one.sh "$0" "$@"; fi
site=$1 n=$3; export FROM="$2"; shift 3; out=data/results; mkdir -p $out
node cost.mjs "$site" "$n" blank "$@" > "$out/cost-$site-$FROM.txt" 2>&1
for v in blank "$@"; do node memory.mjs "$site" "$v" "$n" 2>&1; done > "$out/mem-$site-$FROM.txt"
