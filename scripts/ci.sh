#!/usr/bin/env bash
# The local pipeline. Everything has to pass before a merge.
set -euo pipefail
. "$(dirname "$0")/tools.sh"
step() { local t=$(date +%s%N); echo "── $1"; shift; "$@"; echo "   $(( ($(date +%s%N) - t) / 1000000 )) ms"; }

step types blood check vein/ web/ server/
step lint blood lint vein/ web/ server/
step bandage bandage
step tests blood test vein/ server/
step wasm wasm --release
step server server --release

# The pages, on a port and a database of their own.
dir="$(mktemp -d)"
HARNESS_PORT=3049 HARNESS_DATA="$dir/app.db" .build/server > "$dir/log" 2>&1 & app=$!
trap 'kill $app 2>/dev/null || true; rm -rf "$dir"' EXIT
for _ in $(seq 50); do curl -fs -o /dev/null http://127.0.0.1:3049/api/vcs/repos && break; sleep 0.1; done
# A line in the log about a unit is an error in that unit.
if grep '^units/' "$dir/log"; then exit 1; fi
sed "s/127.0.0.1:3041/127.0.0.1:3049/" scripts/e2e.js > "$dir/e2e.js"
step pages blood-browser run "$dir/e2e.js" --allow-private-networks
