# syntax=docker/dockerfile:1
#
# chat — one stand-alone server binary + the wasm frontend it serves.
#
# Build context must be the common parent of the three source trees
# (angela-rs / agl-rs are path deps of chat/server):
#
#   cd /workspace
#   podman build --ignorefile psicom/factory/.containerignore \
#     -f psicom/factory/Containerfile -t chat .
#
# Run on an arbitrary host port (the app itself reads AIGW_URL / SBOX_HOST /
# SBOX_PORT; the entrypoint also accepts the friendlier AIGW= / SBOX= URL
# forms, and CHAT= is reserved for the harness once it is split out):
#
#   podman run -d --name chat -p 127.0.0.1:3021:8080 \
#     -e AIGW=https://host.containers.internal:1234 \
#     -e SBOX=http://host.containers.internal:3000 \
#     -e CHAT_SHIELDS=down \
#     -v chat-data:/app/.angela chat

FROM docker.io/library/rust:1-bookworm AS build
WORKDIR /src

# Dependency layer: manifests + stub sources so the third-party crates
# (rusqlite's bundled SQLite, rquickjs, reqwest, wasm-bindgen, …) compile once
# and stay cached. App-source edits below never invalidate this layer.
COPY angela-rs/Cargo.toml angela-rs/
COPY agl-rs/Cargo.toml agl-rs/
COPY rustex1/kit/Cargo.toml rustex1/kit/
COPY rustex1/devserver/Cargo.toml rustex1/devserver/
COPY psicom/factory/Cargo.toml psicom/factory/Cargo.lock psicom/factory/
COPY psicom/factory/app/Cargo.toml psicom/factory/app/
COPY psicom/factory/server/Cargo.toml psicom/factory/server/
RUN mkdir -p angela-rs/src agl-rs/src rustex1/kit/src rustex1/devserver/src \
      psicom/factory/app/src psicom/factory/server/src psicom/factory/vendor \
 && ln -sfn ../../../rustex1 psicom/factory/vendor/rustex1 \
 && touch angela-rs/src/lib.rs agl-rs/src/lib.rs rustex1/kit/src/lib.rs \
      rustex1/devserver/src/lib.rs psicom/factory/app/src/lib.rs \
 && printf 'fn main() {}\n' > psicom/factory/server/src/main.rs \
 && rustup target add wasm32-unknown-unknown \
 && cd psicom/factory \
 && cargo build --release -p chat-server \
 && cargo build -p chat-app --target wasm32-unknown-unknown --profile wasm

# App source last: an edit re-runs only this COPY and the two builds below.
COPY angela-rs/ angela-rs/
COPY agl-rs/ agl-rs/
COPY rustex1/ rustex1/
COPY psicom/factory/ psicom/factory/
WORKDIR /src/psicom/factory
# COPY preserves context mtimes (older than the stub build), so touch the
# sources to force cargo to rebuild the workspace crates over the stubs.
RUN find /src -name '*.rs' -exec touch {} + \
 && rustup target add wasm32-unknown-unknown \
 && cargo build --release -p chat-server \
 && cargo build -p chat-app --target wasm32-unknown-unknown --profile wasm
RUN curl -fsSL https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.129/wasm-bindgen-0.2.129-x86_64-unknown-linux-musl.tar.gz \
      | tar xz -C /tmp \
 && /tmp/wasm-bindgen-0.2.129-x86_64-unknown-linux-musl/wasm-bindgen \
      --target web --out-dir web/pkg \
      target/wasm32-unknown-unknown/wasm/chat_app.wasm

FROM docker.io/library/debian:bookworm-slim
# git — the app shells out to it for worktrees / vcs / factory features.
# ca-certificates — system trust store; aigw's self-signed cert arrives
# separately via AIGW_CA_FILE, not through this.
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates git \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /app
RUN mkdir -p /app/.angela
COPY --from=build /src/psicom/factory/target/release/chat-server /app/chat-server
COPY --from=build /src/psicom/factory/rustex1.json /app/rustex1.json
COPY --from=build /src/psicom/factory/web/ /app/web/
COPY --from=build /src/psicom/factory/vendor/rustex1/kit/web/ /app/vendor/rustex1/kit/web/

RUN cat > /entrypoint.sh <<'EOF'
#!/bin/sh
set -eu
# Friendly service URLs → the names the app reads. Native names win.
if [ -z "${AIGW_URL:-}" ] && [ -n "${AIGW:-}" ]; then
  export AIGW_URL="$AIGW"
fi
if [ -n "${SBOX:-}" ] && { [ -z "${SBOX_HOST:-}" ] || [ -z "${SBOX_PORT:-}" ]; }; then
  _hp="${SBOX#*://}"; _hp="${_hp%%/*}"; _hp="${_hp%%\?*}"
  _h="${_hp%%:*}"
  if [ "$_hp" = "$_h" ]; then _p=80; else _p="${_hp#*:}"; fi
  [ -n "${SBOX_HOST:-}" ] || export SBOX_HOST="$_h"
  [ -n "${SBOX_PORT:-}" ] || export SBOX_PORT="$_p"
fi
# CHAT= is reserved for the harness once it is split out; nothing reads it yet.
# Opt-in: seed the perimeter with shields down so port-mapped (non-loopback)
# clients aren't banned by the app's firewall. Only when the file is absent —
# an existing volume's state always wins.
if [ -n "${CHAT_SHIELDS:-}" ] && [ ! -f /app/.angela/perimeter.json ]; then
  mkdir -p /app/.angela
  printf '{"shields":"%s","bans":[]}\n' "$CHAT_SHIELDS" > /app/.angela/perimeter.json
fi
exec /app/chat-server --port "${PORT:-8080}" "$@"
EOF
RUN chmod +x /entrypoint.sh

# Serve web/pkg as shipped — never invoke cargo/wasm-bindgen at runtime.
ENV RUSTEX1_NO_BUILD=1
EXPOSE 8080
ENTRYPOINT ["/entrypoint.sh"]