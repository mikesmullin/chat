# 🏭 Factory

The factory half of the chat split: blueprints that route work to workers, runs that execute them, and scorers, benchmarks and metrics that judge the result — written in Rust, compiled to wasm, served by one process. Factory does not own conversations; it drives its work through [chat / harness](https://github.com/mikesmullin/chat) chat sessions over `CHAT=`, and exposes its own tools back to harness as an MCP server.

**📖 User guide:** <https://mikesmullin.github.io/factory/> — a self-contained tour of the whole surface.

## What factory does

**Blueprints and runs.** A factory is a blueprint — a graph of stages — plus the workers that own the roles. A run executes the blueprint: a coordinating worker routes each request to the right stage, and every stage runs as its own session in harness.

![A factory blueprint run: the stage graph with a nested scope, and the inspector listing its stages and transitions](docs/screenshot2.png)

**Workers.** Workers are filesystem Agentfiles (role, model, allowlist). When a run begins, factory upserts them into harness so they exist as agents there, and seats them on the run's sessions.

**Automations and webhooks.** Schedules and webhooks trigger blueprint stages, so a factory can triage → implement → review on a cron or on an event.

**Scoring and benchmarks.** Scorers judge finished runs against a rubric; benchmarks compare models on fixed tasks; metrics and spend track the cost. Self-improvement proposes changes from the results.

## How it talks to harness

- `CHAT=` names a harness instance. A run creates its session in harness via the harness MCP (`session_create`), appends the coordinating prompt (`chat_session_prompt`), and upserts its team and workers (`team_upsert`, `agent_upsert`).
- Factory exposes its own tools (`chat__transit_blueprint`, `chat__stage_outcome`, `chat__notify_supervisor`, scorers, self-improvement) as an MCP server at `/mcp`; harness mounts it with `FACTORY=`.
- Cross-service requests authenticate with a Personal Access Token bearer (`CHAT_TOKEN` / `FACTORY_TOKEN`); users manage their tokens in the profile form.

## Why it's built this way

- **One process.** The Rust server embeds the orchestration; the wasm frontend hot-swaps as you edit. One binary, one log.
- **No JavaScript.** The UI is Rust compiled to wasm over a keyed VDOM; every component is defined exactly once.
- **Everything on disk.** Runs, blueprints, scorers and results live in one SQLite file; nothing is trapped in a browser tab.

## Run it

Factory needs a harness to run its sessions against. Start harness (see its README), then:

```bash
cd /workspace/psicom/factory
CHAT=http://127.0.0.1:3040 CHAT_FACTORIES_ROOT=/path/to/factories ./dev.sh
```

Open <http://127.0.0.1:3031> and type a name to sign in — the first name on a server becomes its admin. `dev.sh` builds the wasm frontend and hot-swaps it as you edit; the guide covers the rest.

## References

- [chat / harness](https://github.com/mikesmullin/chat) — the conversation app; factory runs operate via its chat sessions.
- [sandbox](https://github.com/mikesmullin/sandbox) — the isolated execution backend.
- [angela](https://github.com/mikesmullin/angela) — the conversation engine.
- [agl](https://github.com/mikesmullin/agl) — the agent/model config layer.
- [aigw](https://github.com/mikesmullin/aigw) — inference routing, model+runtime swapping, and GPU allocations.