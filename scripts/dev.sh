#!/usr/bin/env bash
# Builds, serves on http://127.0.0.1:3041, and builds again when a .blood file changes.
# What follows it goes to the server: ./scripts/dev.sh --mock answers without a model and sends work by itself.
# A unit (units/**/*.yaml) needs no build: the server and every open page take it over by themselves.
set -euo pipefail
. "$(dirname "$0")/tools.sh"
mkdir -p .build

stamp() { find vein web server workspace.blood -name '*.blood' -printf '%p %T@\n' | sort | sha256sum; }
# The engine in the page is always built with optimisation: it costs a second, and the page is four times as fast.
wasm --release & a=$!
server --dev & b=$!
wait $a; wait $b
.build/server server start -fg "$@" & app=$!
trap 'kill $app 2>/dev/null || true' EXIT

was="$(stamp)"
while kill -0 $app 2>/dev/null; do
  sleep 0.3
  now="$(stamp)"
  [[ "$now" == "$was" ]] && continue
  was="$now"
  # The page reloads itself when vein.wasm changes.
  wasm --release || continue
  if server --dev; then kill $app; wait $app 2>/dev/null || true; .build/server server start -fg "$@" & app=$!; fi
done
