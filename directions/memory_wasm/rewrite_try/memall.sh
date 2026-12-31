#!/bin/sh
# ./memall.sh: memory of every version of both sites, 5 repeats each, into data/SITE/mem-VERSION.txt
# The rewritten sites (icons-js and so on) are not published.
. ./env.sh
for p in "hn original" "hn hn-js" "hn blank" "icons original" "icons icons-js" "icons icons-rust" "icons icons-rust-small"; do set -- $p; node memory.mjs $1 $2 5 > data/$1/mem-$2.txt 2>&1 & done; wait
