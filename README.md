# 💬 Chat

Chat combines branching conversations, repeatable jobs and factory workflows in one Rust server and WebAssembly app. Follow a request from the first message through worker sessions, recordings and a reviewed pull request.

**📖 User guide:** <https://mikesmullin.github.io/chat/> — a self-contained tour of the whole surface.

![The coordinator session for Evil Snail Gary with the icon toolbar, stage timeline, and artifacts for PR 22](docs/screenshot1.png)

![Cycle 106 on the Darkmarch blueprint, showing the workers responsible for implementation, recording and the pull request](docs/screenshot3.png)

## The problem

An agent that can act is an agent that can surprise you. The default way to work with one is a flat scrollback and a prayer: you watch logs, you can't rewind or branch a conversation, you can't say *no* to a dangerous command without babysitting it, and everything around the agent — queues, reviews, jobs, spend — lives in another tool with another login.

## What chat does

**Conversations that branch.** Every session is a tree: move the cursor back to any point, fork a new line, keep both. Seated agents reply in turn, or a lead routes who speaks.

**Agents that ask before they act.** Set a tool to `ask` to review each proposed call. Choose Allow once, Always or Deny on its approval card. An agent that needs a decision pauses the turn and asks you with options.

**Real workspaces.** A session can have its own Git worktree and sandbox. In the sandbox, agents edit the checkout at `/work`. Open the sandbox desktop in the conversation to watch the agent test a change, then review the recording attached to its pull request.

**Review gates.** Inspect the diff, linked job runs and review decisions before merging a pull request. Check the checkout before removing its branch and worktree.

**Automations.** A schedule or webhook can start a session, enqueue a job or launch a factory cycle.

## How factories work

A blueprint defines stages and the workers who perform them. A cycle records one execution. The coordinator routes work through in-process tools, and each attempt can have its own chat. [Build a factory](https://mikesmullin.github.io/chat/#factories) or [trace a cycle](https://mikesmullin.github.io/chat/#run-lifecycle).

## Why it's built this way

- **One process.** The Rust server embeds the conversation engine and runs factory tools in process.
- **Shared components.** The WebAssembly app and Storybook use the same Rust components. Storybook supplies sample data so you can inspect each component in isolation.
- **One data root.** Each deployment keeps definitions in YAML and Markdown under `.factory/`. Conversations, reviews and execution history share `.factory/conversations.db`.

## Run it

Follow [Build and deploy](https://mikesmullin.github.io/chat/#build) to compile the WebAssembly frontend with Cargo and the release server with Blaze. If `chat` is already on your path, initialize a new deployment from the directory that will contain `.factory/`.

```bash
mkdir chat-demo && cd chat-demo && chat init
```

Check the port in `.factory/config.yaml`. For an existing deployment, wait for active turns to finish before restarting. Run these commands from the deployment directory, substituting the configured port if it differs from 3040.

```bash
chat server stop
chat server start
chat server status
curl -fsS http://localhost:3040/api/health
```

Open [Chat](http://localhost:3040) and follow the [quickstart](https://mikesmullin.github.io/chat/#quickstart). To build from source with hot reload, follow [Run from a source checkout](https://mikesmullin.github.io/chat/#runtime). Sandboxed work also requires the sandbox backend.

## References

- [sandbox](https://github.com/mikesmullin/sandbox) — the isolated execution backend (sbox-b) and desktop viewer (sbox-a).
- [angela](https://github.com/mikesmullin/angela) — the embedded conversation engine.
- [agl](https://github.com/mikesmullin/agl) — the agent/model config layer.
- [aigw](https://github.com/mikesmullin/aigw) — inference routing, model+runtime swapping, and GPU allocations.
