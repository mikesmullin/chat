# AGENTS.md

How to build, check and look at this project. Every output below is from a real run; `…` marks where one was cut.

- The Blood language and its toolchain, the things that cost time to learn: [BLOOD.md](../tmp/BLOOD.md). Read it first.
- What the project is, and where things are: [README.md](README.md)
- The format of components, pages, tables and APIs: [docs/units.md](docs/units.md). Read it before you write a unit.
- Why these libraries, and what they cannot do: [docs/stack.md](docs/stack.md)
- What comes in from other systems, and what it begins: [docs/webhooks.md](docs/webhooks.md)
- What starts by itself, and what a job does: [docs/automations.md](docs/automations.md)
- How the work is judged, and what a benchmark is: [docs/quality.md](docs/quality.md)
- Porting from the Rust app: [docs/porting.md](docs/porting.md)

## Which command, after which change

| You changed | Build | Check with |
|---|---|---|
| `units/components`, `units/pages` | none: open pages take it over in about 0.1 s | `scripts/units.sh <name>`, then `scripts/shot.sh <name> <file.png>` and look at the picture |
| `units/collections` | none | `scripts/units.sh`, then `/storybook` |
| `units/tables`, `units/api` | none: the server restarts by itself | the log of `dev.sh`, then `curl` |
| `server/*.blood` | `dev.sh` does it, 3 to 5 s | `blood check server/`, `blood test server/` |
| `vein/*.blood`, `web/web.blood` | `dev.sh` does it, about 2 s for the wasm | `blood check vein/ web/`, `blood test vein/` |
| `web/public/host.js`, `theme.css` | none | `node --check --input-type=module < web/public/host.js`, then the browser |
| anything, before you say it is done | | `./scripts/ci.sh` |

## Set up the shell

`scripts/tools.sh` puts `blood` on the path, finds `wasm-ld`, goes to the root of the project, and defines `wasm`, `server` and `bandage`. The scripts do this themselves. For the single commands below, do it once in each shell:

```console
$ . scripts/tools.sh
$ blood --version
blood 0.0.24 (store vintage #e480e909)
$ bandage --version
bandage 0.2.0
$ blood-browser --version
blood-browser 0.1.3
```

`bandage` is a shell function, not a program on the path. Its first call downloads the pinned version to `.build/tools`.

## Run it

Two versions are running in the VS Code browser: the Rust one at http://127.0.0.1:3020/ and this one at http://127.0.0.1:3041/. The Rust one is the reference; do not change it.

If you're asked to log in, you can log in as the admin user "Mike".

```console
$ ./scripts/dev.sh
ok: built vein.web -> web/public/vein.wasm
ok: built harness.main -> .build/server
http://127.0.0.1:3041/  /inbox  /board  /cycles  /chats  /storybook  /db  /api  /openapi.json  /mcp
```

`./scripts/dev.sh --mock` runs it with the mock: see [The queue and the mock](#the-queue-and-the-mock). It stays in the foreground, and builds again when a `.blood` file changes. **See if it runs already before you start it:** `ss -ltn | grep 3041`. The user often has a page of it open.

To try something without touching that server or its data, start one of your own. It needs a `web/public/vein.wasm`, which `wasm --release` makes.

```console
$ blood build harness.main -o .build/server-try --dev
ok: built harness.main -> .build/server-try
$ mkdir -p .build/try/teams && cp -r .factory/mocks .build/try && cp -r .factory/teams/mock .build/try/teams
$ .build/server-try server start --mock --root .build/try --port 3050
reading .build/try
factory online with the mock
listening on http://127.0.0.1:3050/
$ .build/server-try server stop --root .build/try
stopped chat server (pid 3505188)
```

It still reads the same `units/`. Stop only what you started.

## Build

```console
$ wasm --release          # the engine for the browser. Always with --release: the page is four times as fast
ok: built vein.web -> web/public/vein.wasm
$ server --dev            # the server, for work
ok: built harness.main -> .build/server
$ server --release        # the server, with optimisation: about 50 s from scratch
ok: built harness.main -> .build/server
```

## Blood: types, tests, lint

**Types.** A file or a folder. Nothing else is needed to know whether it compiles.

```console
$ blood check vein/ web/ server/
ok: check
```

A mistake gives the place, and often the fix. The exit code is 1.

```console
$ blood check server/disk.blood
[check] rejected type_mismatch: expected `i64`, found `u64`: convert it with `.to_i64()` (harness.port_of) at server/disk.blood:83:5 (expr 0)
  --> server/disk.blood:83:5
   |
83 |     name.len()
error: 1 definition(s) refused
```

**Tests.** They are in `vein/*_tests.blood` and `server/*_tests.blood`. `-k` picks by name, and `--list` names them all.

```console
$ blood test vein/ server/
…
ok listed=0 picked=48 executed=13 passed=48 failed=0 skipped=0 refused=0 cached=35
$ blood test vein/ -k address
ok listed=0 picked=1 executed=0 passed=1 failed=0 skipped=0 refused=0 cached=1
```

`cached` is a test whose code did not change since it passed. `refused` is a test that does not compile, and it fails the run too. A test that fails:

```console
$ blood test vein/ -k 'two is three'
vein.two is three (depth 0, Direct) native
  fail cases=1: blood failure: assert failed in vein:vein.two is three (vein/unit_tests.blood:63)
2 != 3

  rerun: blood test 'vein.two is three' --engine native
listed=0 picked=1 executed=1 passed=0 failed=1 skipped=0 refused=0
```

**Lint.** `advice` does not fail the pipeline, a warning does. Four pieces of advice are known.

```console
$ blood lint vein/ web/ server/
server/factory_auto.blood:76:1: advice lint[swappable_str_params] (harness.auto_val): function `harness.auto_val` takes 4 consecutive `str` parameters; …
```

**Find your way.** Ask the compiler before you search by text:

```console
$ blood show vein.Rt.fire --sig
1 | priv fn vein.Rt.fire(mut rt: Rt, lib: Lib, inst: u64, handler: u32, args: Val, event: Val)
$ blood show vein.Rt.fire --callers
callers of vein.Rt.fire (1 direct):
  vein.App.settle  vein/app.blood:608
```

`blood guide` explains the language, and `blood guide std` the standard library. The language is new and changes fast, so look there and do not guess from Rust. There is no formatter.

## Bandage: dead code, repeated code, cycles, complexity

```console
$ bandage
no findings in 46 files
0.0% duplicated
58 functions over the complexity limit; `bandage complexity` lists them
```

An error ends with exit code 1 and stops the pipeline:

```console
$ bandage
error unused-function (1)  A function or method nothing reaches.
  server/disk.blood:82  harness.port_of
  fix: Delete it.

1 error, 0 warnings in 46 files
```

**Only what you made worse**, against `blood` on GitHub. Run it before you finish, and do not add to the 58:

```console
$ bandage audit
no new findings in 46 files since 6d8a75eb95 (origin/HEAD)
0.0% duplicated, 58 already there
```

**Before you delete or change a function**, see who needs it. `--cut` also shows what breaks and what else can go.

```console
$ bandage trace is_slug
function harness.is_slug  server/disk.blood:13
  live: production code reaches it
  …
  used by 10
    harness.World.activity_dir  server/factory_auto.blood:255
    …
```

**The functions that are hard to follow**, and what a rule means:

```console
$ bandage complexity --top 3
warn high-complexity (58)  A function whose cognitive complexity is over the limit (25).
  server/factory_auto.blood:107  harness.World.auto_save  cognitive complexity 34, over the limit of 25
  …
$ bandage explain unused-function
unused-function (dead code, error by default)
…
Fix:      Delete it.
Suppress: // bandage-ignore-next-line unused-function -- reason
```

Fix the cause. Nothing is suppressed here so far.

Bandage reads only `.blood` files. The contract does the same job for units:

## The queue and the mock

The binary has the command line of the Rust app: `init`, `server start|stop|status`, with `--root`, `--port`, `-fg` and `--nolock`. Everything it keeps is below `.factory/`: `app.db`, or `mock.db` with `--mock`. Only one server runs on one `.factory/`.

Every turn of a chat session is a row in `turns` and waits there for a slot. `World.enqueue` in `server/line.blood` is the only place that makes one. One loop in `server/engine.blood` gives the slots away, takes the answers, and moves cycles, tasks and jobs. A turn that ran when the server died waits again after the next start.

`Brain` is who answers. Today that is only `MockBrain`: it waits 3 to 9 seconds, says one fixed sentence, and takes a random way through a blueprint. Without `--mock` nothing answers, so the queue only fills.

```console
$ curl -s http://127.0.0.1:3041/api/queue
{"paused":false,"throttle":4,"mock_per_minute":12,"archive_after_ms":86400000,"mock":true,"waiting":1,"held":0,"running":2,…}
$ curl -s -X PATCH http://127.0.0.1:3041/api/queue -H 'content-type: application/json' -d '{"throttle": 50, "mock_per_minute": 60}'
```

The mock sends the events in `.factory/mocks` through the webhooks in `.factory/teams/mock`, and starts the automations in `mocks/clock.yaml`. With `mock_per_minute` at 0 nothing starts by itself, also no cron. You can do it by hand, and see what came of it:

```console
$ curl -s http://127.0.0.1:3041/wh/mock/alerts -H 'content-type: application/json' -d '{"alert": {"id": "a1", "name": "Disk", "host": "tiles-2"}}'
{"accepted":true,"duplicate":false,"delivery_id":"sha256:…","event":"","outcome":"a task is in todo","item_id":"…","task_id":"…","session_id":"…"}
```

`scripts/load.mjs` sends many at once and watches them until they are done. It wants a server with `--mock` of your own, built with `server --release`:

```console
$ node scripts/load.mjs http://127.0.0.1:3050 1000 1000 2000
sent {"chats":1000,"cycles":1000} in 6021 ms
10 s: 0 wait, 1032 run, 1488 done, 0 failed | …
```

Look at `/` and `/board` while it runs: they read again whenever the engine says that something changed, at most twice a second.

The journal of the database (`mock.db-wal`) grows while someone always reads, and at 1 GB no write works any more. `fold` in `server/data.blood` empties it after every 1,000 writes.

Only the writer checks the whole file, once at the start. The connections that read are opened as `trusted`: without that, bsqlite walks through all of the database again after each write, before the smallest question. Do not change that in `connect`.

Inside of the engine, ask with `ask_now` and not with `ask`: the first question of another connection after a write costs about 3 ms, and the engine asks after every write.

## Units: the contract

It asks the server that runs, so `dev.sh` has to be up. `HARNESS_PORT=3050` asks another one. Without names it lists every unit with an issue, so no output is good.

```console
$ scripts/units.sh
$ scripts/units.sh switch pr-panel
pr-panel: ok, 5 states
switch: ok, 4 states
```

A handler with a typing error, exit code 1:

```console
$ scripts/units.sh
switch error template <button @click>: there is no handler `toggel` in `on`
```

## blood-browser: look at the pages and use them

A browser without a window. Use it first; it needs no setup.

**Preferred: the MCP tools, one call at a time.** `blood-browser` is registered in `~/.pi/agent/mcp.json` as `blood-browser` (`blood-browser mcp --allow-private-networks`, `exposure: direct`), so its tools are `mcp__blood_browser__*`: `goto`, `tree`, `elements`, `find`, `click`, `fill`, `select`, `check`, `press`, `hover`, `scroll`, `wait`, `evaluate`, `extract`, `markdown`, `html`, `screenshot`, `links`, `forms`, `structured_data`, `cookies`, `tabs`, `upload`, `search`. If they are not in this session, `/reload`.

Make **one call, look at what it says, then make the next**. Do not batch a whole visit into one `blood-browser run` script: an error only surfaces at the end, and a fresh `run` starts with no login, cookies or `localStorage`. The MCP session keeps them, so log in once and keep going. A typical visit:

1. `goto` the page, then `tree` (or `elements`) for refs. `elements` sometimes says `No matches`; `tree` gives stable refs like `e4`, `e6`.
2. `fill` / `click` by ref, or by a selector that fits exactly one element. Palette rows: `.cp-list .cp-row:nth-child(n)`.
3. `wait` for the selector before reading it. A pill is not drawn the moment `goto` returns.
4. `evaluate` one value to check state (the pill text and `localStorage.getItem('kept')`, say), then decide the next call.

For example, to check that a filter holds after a reload: `goto /login`, `tree`, `fill` the name, `click` Sign in, `evaluate` `location.href`, `goto /cycles`, `wait` for `.kind-pill`, `evaluate` its text, `click` it, `evaluate` the `.cp-row` labels, `click` one row, `evaluate` the pill and `kept`, `goto /cycles` again, `wait`, `evaluate` again. Each step was seen before the next was made.

**A picture of one component in all its states.** Then open the picture and look at it. The canvas is at 1:1, so give a large component a larger window.

```console
$ scripts/shot.sh switch /tmp/switch.png
$ scripts/shot.sh pr-panel /tmp/pr-panel.png 2400x3600
```

**One value or some text from a page**, one shot, no session:

```console
$ blood-browser eval 'http://127.0.0.1:3041/storybook?find=switch' --settle-ms 20000 --script 'document.querySelectorAll("figure").length'
15
$ blood-browser text 'http://127.0.0.1:3041/storybook?find=switch' --selector .tree --settle-ms 20000
CONTROLS
switch4
On
Off
…
```

`blood-browser run` is for `scripts/e2e.js` and other reproducible scripts, not for looking at a page. A script is the body of an async function with `page`, not Node; `page` has the same names as the MCP tools above.

| What it says | What it means |
|---|---|
| `goto: Navigation failed: net::ERR_BLOCKED_BY_CLIENT` | The browser refuses this machine without `--allow-private-networks`. The MCP server is started with it; a `run` needs the flag too |
| `fill: No match` | The page has not drawn yet. `wait` for a selector first |
| `click: More than one match` | A selector has to fit one element. `tap` in `scripts/e2e.js` takes the first |
| `evaluate: Timed out` | Too many elements. Open `/storybook?find=<name>` or `?collection=<name>`. A search with 50 answers or more draws none of them |

It draws some short labels with an ellipsis that Chromium and Firefox do not. Trust its DOM more than its pixels, and check looks and speed in a real browser too.

**All checks of the pages**, against the server on 3041. They save a unit and a comment on the way, and put both back. They pause the queue while they use the board, flush what is in Todo, and leave one task in Done and one stopped run of a benchmark.

The checks of `/sandboxes` run only against `scripts/sbox-fake.mjs`, which stands in for sbox-b, so that no check starts or destroys a real container. `ci.sh` starts it. By hand, give it a port and how many sandboxes it has, then start a server that asks it:

```console
$ node scripts/sbox-fake.mjs 3048 200
sbox-fake on 3048 with 200
$ SBOX_PORT=3048 .build/server-try server start --mock --root .build/try --port 3050
```

A script has 1000 steps, and each call of `page` is one. `until` therefore waits longer each time.

```console
$ blood-browser run scripts/e2e.js --allow-private-networks
…
ok   a wrong input has an error by name
ok   a route can be cited, with the last try
177 checks passed
```

It stops at the first check that fails, and prints what it saw instead: `FAIL after 31 checks: numpad . fits the selection  [[0,0],1.3391212549678997,0.999609375]`.

**A check is for proving a feature, not for keeping it.** Add one when you build something new, run it until it passes, then take it out again. The UX is in flux, and a suite that covers everything ossifies it and takes too long to run. What stays is the contract (`scripts/units.sh`), the types, the tests of the server and the random clicks.

## The API and MCP

```console
$ curl -s http://127.0.0.1:3041/api/vcs/prs/999
{"title":"Not Found","status":404,"detail":"There is no pull request with this id.","code":"pr_missing","fix":"Read the ids from GET /api/vcs/prs."}
$ curl -s http://127.0.0.1:3041/mcp -H 'content-type: application/json' -H 'accept: application/json, text/event-stream' \
    -d '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"vcs_pr","arguments":{"id":999}}}'
{"jsonrpc":"2.0","result":{"content":[{"type":"text","text":"{\"title\":\"Not Found\",\"status\":404,…}"}],"isError":true},"id":2}
```

A route is an MCP tool when its unit says `tool: true`. `tools/list` names them all. `bsqlite` is not all of SQLite: the server names each statement that it refuses in its log when it starts.

## The whole pipeline

Types, lint, bandage, tests, both release builds, random clicks, and the checks of the pages. It takes about a minute, longer when nothing is built yet, and uses a port and a database of its own, so `dev.sh` can stay up.

```console
$ ./scripts/ci.sh
── types
ok: check
   4479 ms
── lint
…
── pages
…
177 checks passed
   17541 ms
```

It stops at the first step that fails. Read the exit code, not only the last line. The random clicks print their seed when they crash, so that the same clicks can run again:

```console
$ curl -s http://127.0.0.1:3041/_vein/bundle > /tmp/bundle.json
$ node scripts/clicks.mjs web/public/vein.wasm /tmp/bundle.json '{"group":"Controls"}' 22317 300
fine 22317 300 1101
```
