# 💬 Chat

The conversation half of the split: agents hold branching conversations, ask before they act, and work in real checkouts — written in Rust, compiled to wasm, served by one process. The factory features (blueprints, runs, judges) live in the sibling [factory](https://github.com/mikesmullin/factory) app, which drives its work through these chat sessions.

**📖 User guide:** <https://mikesmullin.github.io/chat/> — a self-contained tour of the whole surface.

![The app at a glance: navigation rail on the left, a conversation in the middle, and the inspector on the right holding a pull request](docs/screenshot1.png)

![The agent reports a gameplay test in Chat while the Sandbox desktop shows Darkmarch running in a browser](docs/screenshot3.png)

## The problem

An agent that can act is an agent that can surprise you. The default way to work with one is a flat scrollback and a prayer: you watch logs, you can't rewind or branch a conversation, you can't say *no* to a dangerous command without babysitting it, and everything around the agent — queues, reviews, jobs, spend — lives in another tool with another login.

## What chat does

**Conversations that branch.** Every session is a tree: move the cursor back to any point, fork a new line, keep both. Seated agents reply in turn, or a lead routes who speaks.

**Agents that ask before they act.** A tool call outside an agent's allowlist stops at an approval card — allow once, always, or deny. An agent that needs a decision pauses the turn and asks you with options.

**Real workspaces.** A session can have its own Git worktree and sandbox. Agents edit the checkout at `/work`. Open the sandbox desktop beside the conversation to watch the agent test a change, then review the recording attached to its pull request.

**Review gates.** Pull requests carry job-run checks and an approval policy; merging needs green checks and a decisive approve. Cleanup deletes the branch and reaps the worktree.

**Work that runs itself.** Jobs run on cron, on webhook, or from an inbox of items. Automations open sessions on a schedule or an event.

## How it talks to factory

Chat mounts the [factory](https://github.com/mikesmullin/factory) app's tools as an MCP server (`FACTORY=`), so a factory run's coordinating worker — running here, in a chat session — can route stages and report outcomes back to factory. Cross-service requests authenticate with a Personal Access Token bearer (`FACTORY_TOKEN`); users manage their tokens in the profile form.

## Why it's built this way

- **One process.** The Rust server embeds the conversation engine; the wasm frontend hot-swaps as you edit. One binary, one log, no proxy hop.
- **No JavaScript.** The UI is Rust compiled to wasm over a keyed VDOM; every component is defined exactly once, and the guide shows each by mounting the same builder.
- **Everything on disk.** Conversations, agents, settings and memory live in one SQLite file; nothing is trapped in a browser tab.

## Run it

Two services, both backgrounded — the web app on **:3020** and the sandbox backend [`sbox-b`](../sbox-b) on **:3000**. Check what is already listening first; don't restart a healthy server.

```bash
# from the directory containing the repos (they are siblings)
cd harness && nohup ./dev.sh > /tmp/chat-server.log 2>&1 &
cd ../sbox-b && cargo build && nohup ./target/debug/sbox-b > /tmp/sbox-b.log 2>&1 &

curl -s 127.0.0.1:3020/api/health   # {"ok":true,...}
curl -s 127.0.0.1:3000/healthz      # {"ok":true}
```

Open <http://127.0.0.1:3020> and type a name to sign in — the first name on a server becomes its admin. `dev.sh` builds the wasm frontend and hot-swaps it as you edit; the guide covers the rest.

## References

- [factory](https://github.com/mikesmullin/factory) — the factory app; its runs operate via these chat sessions.
- [sandbox](https://github.com/mikesmullin/sandbox) — the isolated execution backend (sbox-b) and desktop viewer (sbox-a).
- [angela](https://github.com/mikesmullin/angela) — the embedded conversation engine.
- [agl](https://github.com/mikesmullin/agl) — the agent/model config layer.
- [aigw](https://github.com/mikesmullin/aigw) — inference routing, model+runtime swapping, and GPU allocations.