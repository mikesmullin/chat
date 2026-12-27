# AGENTS.md — harness (a.k.a. chat)

## Deployments

This repo is one source tree with many deployments/installations. The
deployments table (roots, data roots, ports) and the `USE DEPLOYMENT:` contract
live in [`USER.md`](USER.md) — user-specific and gitignored, because those paths
differ per machine. Create your own `USER.md` if you run deployments.

## General

The one UI rule everything else follows:

> **The UI is a composable hierarchy of reusable parts. Every component is
> defined exactly once. There are no one-off derivations.**

If you change something on `/`, it changes on `/storybook` too, and the other
way around — not because the two were kept in sync, but because there is only
one of it to change.

For transcript cards and groups (`Card` → `GroupCard` / `ToolCard`), read
[`docs/CARDS.md`](docs/CARDS.md) before adding or modifying any card component.

## What this repo is now

This repo is the **merged successor** to the old split `harness/` (chat) +
`factory/` apps.

- **One repo, one process, one sqlite DB, one web app, one data root.**
- The old `factory/` repo has been retired (upstream GitHub repo is the
  backup). Do not edit or rely on it; work in this repo.
- The merged binary is **`chat`** (Cargo package `chat-server`; app package
  `chat-app`).
- Each deployment has a single data root at its `<root>/.factory/` (see
  Deployments above). The deployment rooted in this repo is the harness
  editing instance.
- There is no cross-service `FACTORY`/`CHAT` MCP hop and no two-PAT handshake
  anymore; factory server modules and tools run in-process under
  `server/src/factory/`.
- SQLite cache/canonical tables live in one `conversations.db`.

### Concepts (current model)

| Concept | Meaning | Notes |
|---|---|---|
| **Job / Jobfile** | Runnable definition on disk: `jobs/<name>.yaml`, `kind: Job`. | Stages list or map; shell/agent steps; gates; params; per-stage isolation/budget/timeout. `to`/`from` graph edges are Blueprint-only; `when` is supported as LLM-judged prose. `post`, `on`, job-level schedule were removed. |
| **Run** | One execution of a Harness Job. | `runs.kind = 'job'`. Shown under **Jobs**; Pipeline is just its `run_stages`, not a separate resource/page. |
| **Blueprint** | Factory workflow graph in `factory.yaml` inside a factory definition tree. | Based on Warp Open Factory Spec. |
| **Cycle** | Factory-side name for one execution of a Blueprint. | Factory-side “Run” is renamed **Cycle** everywhere; `runs.kind = 'cycle'`; UI route `cycles`. |
| **Automation** | Trigger attached to a definition; YAML frontmatter + Markdown prompt body at `automations/<name>.md`. | Required `triggers[]` array. Cron = `provider: schedule` / `event: cron_fired` / `schedule.cron`; Webhook = `provider: webhook` / `event: received`. Both declare `team` + `activity`. Harness targets a Job (`job:` + optional `stage:`, templated `params`) **or** a Chat Session (`project:` + required `agent:`); factory targets a blueprint `stage` + `worker`. No automation timeout/model. |
| **Cron / Webhook** | Trigger subtypes inside `triggers[]` — **not** separate definition files. | Webhook definition keeps optional `secretName` (Bearer required when present; anonymous otherwise), optional `titleTemplate` (`{{key}}` slots rendered into the session title), and `enabled`. Prompt text lives **only** in the automation md body. One renderer for all webhook templates: `{{key}}` handlebars slots (dotted paths walk the payload); the old `${payload.X}` dialect and webhook `promptTemplate` are removed. |
| **Worker vs Agent** | Same YAML schema/fields; the `kind` differs. | `kind: Agent` lives in `.factory/teams/<team>/<activity>/agents/<name>.yaml` and is listed only under **Agents**. `kind: Worker` lives in `.../workers/<name>.yaml` and is listed only under **Workers**. Factories may only reference Workers for Blueprint stages; Chat Sessions can reference either Agents or Workers. |
| **Pipeline** | Not a resource, table, or page anymore. | A job run’s stages (`run_stages`); job runs live under Jobs. |
| **Project** | Project group settings. | `projects.yaml` is a **bundled** `kind: Project` document: `metadata.team/activity` + `spec.projects[]`. Each entry has `name`, optional `workspaceRoot`, `worktree`, `soul`, `agents`, `routing`, etc. Keys are `soul` and `agents` (not `soulAppendage`/`defaultAgents`). |
| **Repo** | Repository registration. | `repos.yaml`, `kind: Repo`, `spec.repositories[]`. |
| **Team** | Scope definition. | `teams.yaml`, `kind: Team`, metadata team/activity, `spec.activities`, `spec.members`; `teams.yaml` is authoritative for membership; `team_members` is only a cache. |

### Disk layout (authoritative)

Everything scoped lives under:

```
.factory/teams/<team>/<activity>/
  teams.yaml
  repos.yaml
  projects.yaml
  agents/<name>.yaml        # kind: Agent
  workers/<name>.yaml       # kind: Worker
  jobs/<name>.yaml          # kind: Job (flat; no jobfiles/<name>/...)
  automations/<name>.md     # YAML frontmatter + Markdown prompt body
  webhooks/<name>.yaml      # kind: Webhook (optional secretName)
```

Factory definitions live **inside the activity directory** — exactly one
factory per activity (the team-scoped tree is deprecated):
`teams/<team>/<activity>/factory.yaml` + `workers/`, `runners/`, `judges/`,
`benchmarks/`, `stages/`, `skills/`, etc. beside the other activity resources.

Root `.factory/` also holds `config.yaml`, `inboxes.yaml`, `mcps.yaml`,
`mcp.json`, `conversations.db`, `artifacts/`, `hosts.json`, `perimeter.json`.

**Kind-driven YAML:** every resource is `apiVersion: chat/v1` + `kind` +
`metadata: {team, activity, name, description?}` + `spec: {...}`.
`server/src/resources.rs` scans `.factory/**/*.yaml` recursively and supports
`---` multi-document streams. **Flat layout rule:** `.../<thing>s/<name>.yaml`,
never `<thing>s/<name>/<thing>.yaml`.

Agents/Workers are **disk-authoritative**: sqlite `agents` is only a cache
rebuilt from disk at startup and on mutations. Agent/Worker `spec` fields
include `tools` (a map of **complete tool fn names** → `always|ask|none`; omit
`none` entries — missing means `none`), `bash_allowlist` (command regex list
for shell tools), `reasoning`, `icon` (default `robot`), `system` (soul),
`engagement`, `isolation`, etc.

### Runtime caches, watcher, state

- Startup syncs disk into sqlite caches: `projects`, `agents`, `jobs`,
  `repos`, `inboxes`, `factories`, `team_members`, `automation_state`.
- `server/src/watch_yaml.rs` monitors `.factory/**/*.yaml` (polling, debounce)
  and reloads those caches + UI event topics when YAML files change on disk.
- Canonical runtime state lives in the single sqlite DB: neutral `runs`
  (`kind IN ('job','cycle')`, nullable `job_id`/`factory_id`), neutral
  `run_queue_items` (with `dedupe_key`; the old `triggers` table was folded in
  and dropped), `run_stages`/`run_tasks`/`run_log_entries`,
  `automation_state` (keyed by canonical `automation_id`), `automation_runs`,
  `webhook_log_entries`. Migrations live in `server/src/db.rs`
  (`0014_reconcile`, `0015_projects_scope`, `0016_agent_worker_kind`, ...).
- `team_members` is a cache of `teams.yaml` members, not authoritative.

### UI conventions (current)

- Scoped permalinks everywhere: `/team/:team/activity/:activity/<section>`
  (e.g. `chats`, `agents`, `sandboxes`, `jobs`, `crons`, `webhooks`,
  `queues`, `blueprint`, `cycles`, `workers`, `judges`,
  `self-improvement`, `benchmarks`, `metrics`, `mcps`).
- Left nav groups: **Inference** (Chats, Agents, Sandboxes) · **Version
  Control** (Repos, Worktrees, Pull Requests) · **Automation** (Crons,
  Webhooks, Queues, Jobs) · **Factory** (Blueprint, Cycles, Workers, Judges,
  Self-Improvement, Benchmarks, Metrics) · **Global** (MCPs).
- **Pipelines** page/nav is removed; job runs live under Jobs.
- Editor forms for **Agents/Workers** and **Sandboxes** render in the
  **middle column**, with their own scoped permalink
  (`/agents/<name>`, `/agents/new`, `/workers/<name>`, `/sandboxes/<id>`);
  they are not right-sidebar asides. Other contextual panels (settings,
  profile, project/automation/repo target forms, etc.) still use the aside.
- Agent editor Tools checkboxes (`enabled`, `descriptions`, `params`) persist
  globally in browser `localStorage` under `chat.toolAccess.*`.
- Agent tiles style icon+name with the agent accent color; model chip shows
  `default` when unset; engagement chip is not shown.
- No Close buttons on create/edit forms (toolbar has Save/Delete only); leave
  via page navigation/browser back.

## The lego brick metaphor (applies to all UI)

`/storybook` is the **design guide for the entire application**: the box of
lego bricks. When a new page is built, that is where its parts come from.
Everything presented to a user on a `/` route is composed **exclusively** of
those bricks.

So a brick is not an illustration of a component — it *is* the component. The
guide mounts the same builder the app mounts, with a different store behind
it. A second drawing of a card, for the guide to show "what it looks like", is
the thing this repo does not do.

### A component owns one definition of itself

Each `app/src/components/*.rs` file owns, for one thing:

| | |
|---|---|
| its markup | one builder, taking **expressions**, never baked-in text |
| its CSS | a `CSS` const beside the markup, injected by `register()` |
| its condition | the `kind` of row it answers to, as its own `x-if` |
| its demo | the same builder, over the samples store |

Nothing about a card lives anywhere else — not in `web/styles.css`, not
inlined into whichever parent happens to draw it today.

### Builders take the store, not the data

The convention is a store **expression** threaded down from the page:

```rust
pub fn parts(st: &str, v: &str) -> Vec<Node>
//              ^ "$store.live" or "$store.samples"
//                        ^ the expression naming the row: "m", "t.message"
```

`/` passes `$store.live`; `/storybook` passes `$store.samples`. A builder that
hardcodes `$store.live` cannot be shown in the guide without being copied, and
a copy is the bug. Side effects take the store they persist to as well.

### Composition, not re-implementation

A parent lists its children; it does not draw them:

```rust
fn card_kids(st: &str, v: &str) -> Vec<Node> {
    let mut out = Vec::new();
    out.extend(user_card::parts(st, v));
    out.extend(assistant_card::parts(st, v));
    …
}
```

That function decides *which* cards a transcript can hold. Each card decides
what it looks like.

### The samples store

`components/samples.rs` is the guide's data: one conversation with a row of
every kind, a session list, a model list. Its content is built with the app's
own renderers rather than hand-written HTML. Its action methods are inert,
except where being clickable is the point.

When you add a row kind, add a sample for it and a route.

## Checks that keep UI work honest

- **No duplicate selectors.** A selector must appear in exactly one place —
  `web/styles.css` *or* one component.
- **No orphan CSS.** Rules whose classes nothing renders are dead.
- **`web/styles.css` is the skin, not the components' look.** It owns the
  `--mjs-*` token ramp, page frame, shared utilities — not component chrome.
- **Nothing hardcodes `$store.live` below the page level.**
- **The console is clean.** `[rustex1] template lint: clean` on boot, and no
  `could not set ...` errors.

The build should be as warning-free as practical: an unused component usually
means a second definition was left behind.

## The build

### HMR mode (the `harness` deployment)

The `harness` deployment runs from this source tree via `./dev.sh` (from the
harness directory) instead of a pinned `.factory/bin/chat`. Startup builds
`chat-server` into `target/debug/` and execs it with cwd the repo root, so
`ANGELA_ROOT` and the data dir resolve to `.factory/`.

Hot reload (rustex1 devserver):

- Rust, CSS, or JS edits in `app/` or `vendor/rustex1` rebuild the Wasm app
  and remount or swap the UI. Stores on `window` survive remounting.
- Rust or `Cargo.toml` edits in `server/` rebuild and restart the process; the
  browser reconnects and reloads.
- A server restart marks in-flight turns as interrupted by restart. Do not
  expect a turn to survive a server rebuild; finish the turn first, or issue
  the restart detached as the final step.
- A failed frontend build leaves the last working app running. Check the
  terminal, browser console, or `window.__HMR__.error` for Cargo diagnostics.
- The template linter runs at boot and reports directive errors separately.

### Fast local iteration (leaf deployments)

To install an edited build into a deployed instance, run
`time ./build-fast.sh <deployment-root>` from the repo root — deployment roots
are listed in USER.md. Append another deployment root to update several. The
script installs to `~/.local/bin/chat` and the pinned copy in each
listed root; it does **not** touch the global `chat` on `$PATH` (see
USER.md for where that lives) — install it manually after a build.
It checks the stripped binary and its
embedded Wasm before installing. Restart only the instance under test,
preserving its working directory and environment, then confirm health and
reload the browser tab. Do not use this to run the `harness` deployment; it
runs in HMR mode from the source tree.

The script uses incremental Cargo for the optimized Wasm app and the dev
server. It disables optimization and debug symbols for the server crate
only. The first build after clearing caches or changing dependencies may
take longer. For release builds use the steps below.

### Server release with Blaze

```bash
# run from the repo root
BLAZE_PROC_MACRO_WASM=0 blaze stop        # also do this after any failed build
BLAZE_PROC_MACRO_WASM=0 blaze build --release -p chat-server
strip target/release/chat-server -o <dest>/chat
```

Incremental server rebuilds are ~10s (often much less when warm). Every
installed build must also be at the global `chat` on `$PATH` (always latest)
and, for a leaf deployment, at `<root>/.factory/bin/chat` (see Deployments). Prefer `build-fast.sh` for leaf
installs. Never `strip -o` over a running executable; strip to a temp file and
`mv` it into place.

### Wasm frontend

In HMR mode the devserver rebuilds the Wasm app on edits; the manual flow below
is for release and pinned-leaf installs. `cargo` + `wasm-bindgen` is currently
required because **blaze's wasm frontend fails on `chat-app`** with unsupported
MIR for closures in `factory_defs` (`later` / `spawn_local` chains). Do:

```bash
# run from the repo root
cargo build -p chat-app --target wasm32-unknown-unknown --profile wasm
./tools/wasm-bindgen-0.2.129-x86_64-unknown-linux-musl/wasm-bindgen \
  --target web --out-dir web/pkg target/wasm32-unknown-unknown/wasm/chat_app.wasm
touch server/src/assets.rs                  # server embeds web/ at compile time
BLAZE_PROC_MACRO_WASM=0 blaze build --release -p chat-server
```

Then strip/install/restart. `server` embeds `web/` via `include_dir!`, so a
wasm change is not live until the server is rebuilt and restarted.

### Blaze gotchas

- **Always set `BLAZE_PROC_MACRO_WASM=0`.** Blaze's wasm proc-macro sandbox
  panics on `include_dir!(.../web)` (`/blaze/package/../web is not a directory`).
- **`blaze stop` after any failed build.** The daemon keeps bad state and the
  next "successful" build can SIGSEGV before `main`.
- **Don't build the server with the dev profile via blaze** — it can panic
  inside blaze (`Can't find ast id ... in AstIdMap`); release works. Use cargo
  for dev builds if needed.
- **Blaze release binaries are not stripped** (much larger); strip before
  installing.
- **A stale daemon can poison incremental builds even with no failed build** —
  a fast incremental build once produced a binary that ran unstripped but
  segfaulted once stripped. If a stripped binary segfaults: `blaze stop`, full
  rebuild, retest. Always run the stripped binary before installing.
- **Never `strip -o` over a running executable** — strip to a temp file, then
  `mv` into place.
- `[workspace.metadata.blaze.sandbox] unsandboxed-build-scripts = ["rustex1-kit"]`
  is required in `Cargo.toml` for the kit's `RUSTC_VERSION`.
- `blaze stop` after switching branches/big structural edits before rebuilding.

### Dev server / dependencies

`./dev.sh` runs the devserver (watches `server/` and `vendor/rustex1`; not path
dependencies below). For path dependency changes, restart. Leaf deployments run
their pinned `.factory/bin/chat` with `server start -fg` (each leaf's
`AGENTS.md` records its exact command and log); CLI supports
`chat server start|stop|status` and `chat get <resource> [-o md|json|yaml]`.

Path dependencies (not in the devserver watch set — restart after changes):

| Path | Crate | What it is |
|---|---|---|
| `../angela-rs` | `angela` | Embedded conversation engine + agent loader/store cache; sessions, turns, queues, approvals, sandbox backend traits. |
| `../agl-rs` | `agl` | Agent/model config and runtime layer. |
| `vendor/rustex1/kit` | `rustex1-kit` | In-repo wasm frontend kit (`app/Cargo.toml`). Watched. |
| `vendor/rustex1/devserver` | `rustex1-devserver` | In-repo static+HMR server embedded in this process. Watched. |

Sibling services (separate repos):

- `../sbox-b` — sandbox backend on `127.0.0.1:3000`. Not built here.

## Template gotchas (m-js)

- **Class bindings clobber; class calls replace.** Two `bind("class", …)` on
  one element are one binding — the later wins. `Node::icon("x").class("y")`
  does not append; it replaces. Use one binding/one `.class()` with the full
  class list per state.
- **`model` syncs on `change`, not `input`.** Handlers that read the store in
  the same typing event may see the previous value; read
  `$event.target.value` at event time when needed.
- **`for_each` repeats the element it is bound to**, not its children. Bind
  it to the row.
- **Scoped routing:** all scoped pages use `/team/:team/activity/:activity/...`;
  edit forms that have their own permalink (`agents`, `workers`, `sandboxes`)
  must update both store state and URL, and direct URL load must restore them
  after async lists load.

## Verification and tests

- **Measure the visible tree, after it settles.** Hidden duplicate DOM exists
  (both pages render hidden forms/grids); filter by visible ancestors /
  `getBoundingClientRect().height > 0` and wait for transitions before reading
  styles. Use the VS Code integrated browser and reuse one tab.
- **Verify against the cited element** (xpath + bounds) when a citation is
  given.
- **Parallel tests need unique temp dirs** (pid + atomic counter).
- No automated test suite is wired into the repo; smoke-test with `curl`,
  `chat get`, and browser checks.

## Where things live

```
server/src/
├── main.rs            startup, CLI dispatch, lock, watcher start
├── cli.rs             chat server start/stop/status, chat get resources
├── db.rs              migrations (0014_reconcile, 0015_projects_scope, 0016_agent_worker_kind)
├── api.rs             HTTP routes + scope guards + agent/worker/sandbox/project handlers
├── resources.rs       .factory/**/*.yaml kind + multi-doc scanner
├── agents_files.rs    disk-authoritative Agent/Worker YAML ↔ sqlite cache
├── watch_yaml.rs      .factory/**/*.yaml watcher → cache reloads
├── projects_disk.rs   bundled projects.yaml load/write/cache sync
├── teams.rs           teams.yaml/scope discovery + membership cache
├── automations.rs     automation md loader/firing/scheduler/webhooks
├── jobs/              Jobfile validation, registry/sync, orchestrator, drivers, scheduler
├── factory/           merged factory: registry, defs, grammar/invariants, workers, run/cycles, judges, intake, tasks
├── vcs/               repos.yaml, git, PRs, worktrees
├── inbox/             durable queue/inboxes.yaml
├── mcp.rs, mcps_yaml.rs, toolfns.rs, tool_acl.rs  MCP + tool catalog/ACL
├── harness.rs         in-process shim replacing old factory→harness MCP client
└── events.rs          live SSE/event topics

app/src/
├── pages.rs            router
├── pages/home.rs       `/` — the three-column shell
├── pages/storybook.rs  `/storybook` — one route per component
├── permalink.rs        aside/permalink state
└── components/
    ├── samples.rs      guide store
    ├── live.rs         app store
    ├── agents*.rs, agent_editor.rs, tool_access.rs
    ├── target_form.rs, sandboxes_menu.rs, session*.rs
    ├── factory*.rs, blueprint*.rs, runs_panel/run_panel, judges/benchmarks/metrics
    └── *_card.rs       transcript row kinds
```

`web/styles.css` is the shared skin. `css.rs` injects component CSS as
`<style id="css-<name>">`, updated on hot swap.

## House rules

- Don't commit unless asked.
- Use `rg`, never `grep`.
- Use the VS Code integrated browser to look at the app; reuse one tab.
- Don't create or translate MCP servers — run the ones that exist.
- The running app at `/` is **authoritative** for how something should look.
  If the guide disagrees, the guide is wrong — and the fix is never to edit a
  guide copy, because there should not be one.
- When a citation points at a DOM element, verify the change against *that*
  element's geometry and behavior.
- **No real names in committed files.** Placeholders are **Bob** and **Alice**
  (DBs may keep real names; git may not; cover ALL-CAPS variants too).
  Exception: `Mike Smullin` and `mike@smullindesign.com` (this address only)
  are public knowledge, not PII. Do not scrub them, and never replace them with
  a placeholder in `LICENSE` or other attribution.
- Do not commit code comments or unit tests in this repo (temporary by policy).
- **Create/edit forms have no Close button** — toolbar holds Save (and Delete
  when editing). Leave via page nav / browser back / toggling the item.
- Say so when a request seems off, and propose the correction instead of
  building it.

## Dependencies

The path dependencies and sibling services referenced above are companion
repositories maintained by the author. A complete development environment
requires them cloned alongside this repo:

- [angela-rs](https://github.com/mikesmullin/angela) — embedded conversation engine.
- [agl-rs](https://github.com/mikesmullin/agl) — agent/model config and runtime layer.
- [sbox-b](https://github.com/mikesmullin/sandbox) — sandbox backend.
- [vibe-arcade](https://github.com/mikesmullin/vibe-arcade) — optional; an example factory to play with.

Clone them as siblings of this repo — the intended layout is:

```text
<parent>/
├── harness/        # this repo
├── angela-rs/
├── agl-rs/
├── sbox-b/
└── vibe-arcade/    # optional
```
