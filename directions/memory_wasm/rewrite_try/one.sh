#!/bin/sh
# ./one.sh COMMAND...: runs a browser test alone. The lock lets only one run at a time on this machine, whoever starts it;
# it also gets at most 3 GB and 3 cores, and waits while other heavy jobs hold the memory.
. ./env.sh; export JOBS=1
exec flock "${TMPDIR:-/tmp}/rewrite_try-$(id -u).lock" heavy-run 3 3 -- timeout -k 10 "${LIMIT_S:-1500}" "$@"
