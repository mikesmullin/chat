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
# With the mock, because it answers and has a team with judges and a benchmark. It sends nothing by itself.
dir="$(mktemp -d)"
mkdir -p "$dir/factory/teams" && cp -r .factory/mocks "$dir/factory" && cp -r .factory/teams/mock "$dir/factory/teams"
# The sandboxes are not real ones, so that no check starts a container.
node scripts/sbox-fake.mjs 3048 > "$dir/sbox" 2>&1 & sbox=$!
SBOX_PORT=3048 .build/server server start -fg --mock --root "$dir/factory" --port 3049 > "$dir/log" 2>&1 & app=$!
trap 'kill $app $sbox 2>/dev/null || true; rm -rf "$dir"' EXIT
for _ in $(seq 50); do curl -fs -o /dev/null http://127.0.0.1:3049/api/vcs/repos && break; sleep 0.1; done
curl -fs -o /dev/null -X PATCH http://127.0.0.1:3049/api/queue -H 'content-type: application/json' -d '{"mock_per_minute": 0}'
kill -0 "$sbox" 2>/dev/null || { echo "The stand-in for sbox-b did not start:"; cat "$dir/sbox"; exit 1; }
# A line in the log about a unit is an error in that unit.
if grep '^units/' "$dir/log"; then exit 1; fi
clicks() {
  curl -fs http://127.0.0.1:3049/_vein/bundle > "$dir/bundle.json"
  # The empty name is the wall itself.
  for name in "" $(basename -s .yaml units/collections/*.yaml); do node scripts/clicks.mjs web/public/vein.wasm "$dir/bundle.json" "{\"collection\":\"$name\"}" "$RANDOM" 300 & done > "$dir/clicks"
  local bad=0; for job in $(jobs -rp); do [[ "$job" == "$app" || "$job" == "$sbox" ]] || wait "$job" || bad=1; done
  cat "$dir/clicks"; return $bad
}
step clicks clicks
sed "s/127.0.0.1:3041/127.0.0.1:3049/" scripts/e2e.js > "$dir/e2e.js"
step pages blood-browser run "$dir/e2e.js" --allow-private-networks
