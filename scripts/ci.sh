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
