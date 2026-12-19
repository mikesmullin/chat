#!/usr/bin/env bash
set -euo pipefail

destinations=("$HOME/.local/bin/chat")
for root in "$@"; do
    if [[ ! -d "$root/.factory/bin" ]]; then
        echo "Expected a deployment with .factory/bin in $root" >&2
        exit 2
    fi
    destinations+=("$(realpath "$root")/.factory/bin/chat")
done

cd "$(dirname "$0")"
work=$(mktemp -d)
pending=
trap 'rm -rf "$work"; if [[ -n "$pending" ]]; then rm -f "$pending"; fi' EXIT

export BLAZE_PROC_MACRO_WASM=0
cargo --config 'profile.wasm.package.chat-app.incremental=true' \
      --config 'profile.wasm.package.chat-app.codegen-units=64' \
      build --profile wasm --target wasm32-unknown-unknown -p chat-app
RAYON_NUM_THREADS=8 ./tools/wasm-bindgen-0.2.129-x86_64-unknown-linux-musl/wasm-bindgen \
    --target web --out-dir "$work/pkg" target/wasm32-unknown-unknown/wasm/chat_app.wasm

mkdir -p web/pkg
for file in "$work"/pkg/*; do
    dst="web/pkg/${file##*/}"
    if ! cmp -s "$file" "$dst"; then
        cp "$file" "$dst"
    fi
done

cargo --config 'profile.dev.package.chat-server.opt-level=0' \
      --config 'profile.dev.package.chat-server.debug=0' \
      build -p chat-server
strip target/debug/chat-server -o "$work/chat"
"$work/chat" --help >/dev/null
python3 - "$work/chat" <<'PY'
from pathlib import Path
import sys
if Path('web/pkg/chat_app_bg.wasm').read_bytes() not in Path(sys.argv[1]).read_bytes():
    sys.exit('Server contains stale assets. Touch server/src/assets.rs and rebuild.')
PY

for dst in "${destinations[@]}"; do
    pending=$(mktemp "$dst.XXXXXXXX")
    install -m 755 "$work/chat" "$pending"
    mv -f "$pending" "$dst"
    pending=
    echo "Installed $dst"
done
