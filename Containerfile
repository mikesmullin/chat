# syntax=docker/dockerfile:1
#
# chat — one stand-alone server binary + the wasm frontend it serves.
#
# Build context must be the common parent of the three source trees
# (angela-rs / agl-rs are path deps of chat/server):
#
#   cd /workspace
#   podman build --ignorefile psicom/harness/.containerignore \
#     -f psicom/harness/Containerfile -t chat .
#
# Run on an arbitrary host port (the app itself reads AIGW_URL / SBOX_HOST /
# SBOX_PORT; the entrypoint also accepts the friendlier AIGW= / SBOX= URL
# forms, and CHAT= is reserved for the harness once it is split out):
#
#   podman run -d --name chat -p 127.0.0.1:3021:8080 \
#     -e AIGW=https://host.containers.internal:1234 \
#     -e SBOX=http://host.containers.internal:3000 \
#     -e CHAT_SHIELDS=down \
#     -v chat-data:/app/.harness chat

FROM docker.io/library/rust:1-bookworm AS build
WORKDIR /src

# Dependency layer: manifests + stub sources so the third-party crates
# (rusqlite's bundled SQLite, rquickjs, reqwest, wasm-bindgen, …) compile once
# and stay cached. App-source edits below never invalidate this layer.
COPY angela-rs/Cargo.toml angela-rs/
COPY agl-rs/Cargo.toml agl-rs/
COPY rustex1/kit/Cargo.toml rustex1/kit/
COPY rustex1/devserver/Cargo.toml rustex1/devserver/
COPY psicom/harness/Cargo.toml psicom/harness/Cargo.lock psicom/harness/
COPY psicom/harness/app/Cargo.toml psicom/harness/app/
COPY psicom/harness/server/Cargo.toml psicom/harness/server/
RUN mkdir -p angela-rs/src agl-rs/src rustex1/kit/src rustex1/devserver/src \
      psicom/harness/app/src psicom/harness/server/src psicom/harness/vendor \
 && ln -sfn ../../../rustex1 psicom/harness/vendor/rustex1 \
 && mkdir -p psicom/harness/web psicom/harness/vendor/rustex1/kit/web \
 && printf '{}\n' > psicom/harness/rustex1.json \
 && touch angela-rs/src/lib.rs agl-rs/src/lib.rs rustex1/kit/src/lib.rs \
      rustex1/devserver/src/lib.rs psicom/harness/app/src/lib.rs \
 && printf 'fn main() {}\n' > psicom/harness/server/src/main.rs \
 && rustup target add wasm32-unknown-unknown \
 && cd psicom/harness \
 && cargo build --release -p chat-server \
 && cargo build -p chat-app --target wasm32-unknown-unknown --profile wasm

# App source last: an edit re-runs only this COPY and the two builds below.
COPY angela-rs/ angela-rs/
COPY agl-rs/ agl-rs/
COPY rustex1/ rustex1/
COPY psicom/harness/ psicom/harness/
WORKDIR /src/psicom/harness
# COPY preserves context mtimes (older than the stub build), so touch the
# sources to force cargo to rebuild the workspace crates over the stubs.
RUN find /src -name '*.rs' -exec touch {} + \
 && rustup target add wasm32-unknown-unknown \
 && cargo build -p chat-app --target wasm32-unknown-unknown --profile wasm
RUN curl -fsSL https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.129/wasm-bindgen-0.2.129-x86_64-unknown-linux-musl.tar.gz \
      | tar xz -C /tmp \
 && /tmp/wasm-bindgen-0.2.129-x86_64-unknown-linux-musl/wasm-bindgen \
      --target web --out-dir web/pkg \
      target/wasm32-unknown-unknown/wasm/chat_app.wasm
# The server embeds web/, vendor/rustex1/kit/web/ and rustex1.json, so it
# must be compiled after wasm-bindgen has populated web/pkg.
RUN cargo build --release -p chat-server

FROM docker.io/library/debian:bookworm-slim
# git — the app shells out to it for worktrees / vcs / factory features.
# ca-certificates — system trust store; aigw's self-signed cert arrives
# separately via AIGW_CA_FILE, not through this.
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates git \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /app
RUN mkdir -p /app/.harness
COPY --from=build /src/psicom/harness/target/release/chat-server /app/chat-server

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
if [ -n "${CHAT_SHIELDS:-}" ] && [ ! -f /app/.harness/perimeter.json ]; then
  mkdir -p /app/.harness
  printf '{"shields":"%s","bans":[]}\n' "$CHAT_SHIELDS" > /app/.harness/perimeter.json
fi
exec /app/chat-server --port "${PORT:-8080}" "$@"
EOF
RUN chmod +x /entrypoint.sh

# Serve web/pkg as shipped — never invoke cargo/wasm-bindgen at runtime.
ENV RUSTEX1_NO_BUILD=1
EXPOSE 8080
ENTRYPOINT ["/entrypoint.sh"]