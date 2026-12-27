#!/usr/bin/env bash
# A picture of one component in every state, from the storybook of the server that runs: scripts/shot.sh fold-card /tmp/fold-card.png [1600x950]
set -euo pipefail
. "$(dirname "$0")/tools.sh"
blood-browser screenshot "http://127.0.0.1:${HARNESS_PORT:-3041}/storybook?find=$1" --delay-ms 400 --settle-ms 20000 --viewport "${3:-1600x950}" -o "$2"
