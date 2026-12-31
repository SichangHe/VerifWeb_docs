#!/bin/bash
# Runs the `notes` demo and checks each status. usage: demo_test.sh <notes binary>
set -u
PORT=18431 timeout 30 "$1" &
sleep 1
fail=0
t() { # expected-status method path [curl args...]
    want=$1 m=$2 p=$3; shift 3
    got=$(curl -s -o /dev/null --path-as-is -X "$m" "http://127.0.0.1:18431$p" -w '%{http_code}' "$@")
    [ "$got" = "$want" ] && r=ok || { r=FAIL; fail=1; }
    echo "$r $got $m $p $*"
}
A=(-H 'Authorization: Bearer alice')
R=(-H 'Authorization: Bearer root')
t 200 GET /health
t 405 DELETE /health
t 404 GET /nope
t 404 GET /users/x/notes
t 401 GET /users/1/notes
t 201 POST /users/1/notes "${A[@]}" -d '{"text":"hi"}'
t 200 GET /users/1/notes "${A[@]}"
t 400 POST /users/1/notes "${A[@]}" -d hi
t 400 POST /users/1/notes "${A[@]}" -d '{"text":1}'
t 400 POST /users/1/notes "${A[@]}" -d '{"text":"a","text":"b"}'
t 401 POST /users/1/notes -d hi
t 200 GET /users/1/notes "${R[@]}"
t 403 POST /users/1/notes "${R[@]}" -d '{"text":"x"}'
t 403 GET /users/2/notes "${A[@]}"
t 200 GET /users/2/../1/notes "${A[@]}"
t 403 GET /users/1/../2/notes "${A[@]}"
kill %1
exit $fail
