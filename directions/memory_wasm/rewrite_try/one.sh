#!/bin/sh
# ./one.sh COMMAND...: runs a browser test alone. The lock lets only one run at a time on this machine, whoever starts it;
# it also gets a time limit (LIMIT_S seconds, default 1500).
. ./env.sh; export JOBS=1
exec flock "${TMPDIR:-/tmp}/rewrite_try-$(id -u).lock" timeout -k 10 "${LIMIT_S:-1500}" "$@"
