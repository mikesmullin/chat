# AGENTS.md

How to build, check and look at this project. Every output below is from a real run; `…` marks where one was cut.

- What the project is, and where things are: [README.md](README.md)
- The format of components, pages, tables and APIs: [docs/units.md](docs/units.md). Read it before you write a unit.
- Why these libraries, and what they cannot do: [docs/stack.md](docs/stack.md)
- Porting from the Rust app: [docs/porting.md](docs/porting.md)

## Which command, after which change

| You changed | Build | Check with |
|---|---|---|
| `units/components`, `units/pages` | none: open pages take it over in about 0.1 s | `scripts/units.sh <name>`, then `scripts/shot.sh <name> <file.png>` and look at the picture |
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

```console
$ ./scripts/dev.sh
ok: built vein.web -> web/public/vein.wasm
ok: built harness.main -> .build/server
http://127.0.0.1:3041/storybook  /db  /api  /openapi.json  /mcp
```

It stays in the foreground, and builds again when a `.blood` file changes. **See if it runs already before you start it:** `ss -ltn | grep 3041`. The user often has a page of it open.

To try something without touching that server or its data, start one of your own. It needs a `web/public/vein.wasm`, which `wasm --release` makes.

```console
$ blood build harness.main -o .build/server-try --dev
ok: built harness.main -> .build/server-try
$ HARNESS_PORT=3050 HARNESS_DATA=.build/try.db HARNESS_FILES=.build/try-files .build/server-try
…
http://127.0.0.1:3050/storybook  /db  /api  /openapi.json  /mcp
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
59 functions over the complexity limit; `bandage complexity` lists them
```

An error ends with exit code 1 and stops the pipeline:

```console
$ bandage
error unused-function (1)  A function or method nothing reaches.
  server/disk.blood:82  harness.port_of
  fix: Delete it.

1 error, 0 warnings in 46 files
```

**Only what you made worse**, against `blood` on GitHub. Run it before you finish, and do not add to the 59:

```console
$ bandage audit
no new findings in 46 files since 6d8a75eb95 (origin/HEAD)
0.0% duplicated, 59 already there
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
warn high-complexity (59)  A function whose cognitive complexity is over the limit (25).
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

**A picture of one component in all its states.** Then open the picture and look at it. The canvas is at 1:1, so give a large component a larger window.

```console
$ scripts/shot.sh switch /tmp/switch.png
$ scripts/shot.sh pr-panel /tmp/pr-panel.png 2400x3600
```

**One value or some text from a page:**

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

**Click and type**, with a script. It is the body of an async function with `page`, not Node.

```js
// /tmp/try.js
await page.goto('http://127.0.0.1:3041/storybook?find=switch')
await page.wait({ selector: 'figure' })
await page.fill({ selector: '.find', value: 'tab-bar' })
await page.wait(300)
return await page.evaluate(() => [location.search, document.querySelectorAll('figure').length])
```

```console
$ blood-browser run /tmp/try.js --allow-private-networks
["?find=tab-bar",2]
```

`page` has: `goto search markdown html screenshot links tree elements forms structured_data find click hover fill select check press scroll wait extract evaluate cookies tabs upload`.

| What it says | What it means |
|---|---|
| `goto: Navigation failed: net::ERR_BLOCKED_BY_CLIENT` | `run` refuses this machine without `--allow-private-networks` |
| `fill: No match` | The page has not drawn yet. `wait` for a selector first |
| `click: More than one match` | A selector has to fit one element. `tap` in `scripts/e2e.js` takes the first |
| `evaluate: Timed out` | Too many elements. Open `?find=<name>` or `?group=<group>`, never the whole storybook |

It draws some short labels with an ellipsis that Chromium and Firefox do not. Trust its DOM more than its pixels, and check looks and speed in a real browser too.

**All checks of the pages**, against the server on 3041. They save a unit and a comment on the way, and put both back.

```console
$ blood-browser run scripts/e2e.js --allow-private-networks
…
ok   a wrong input has an error by name
ok   a route can be cited, with the last try
60 checks passed
```

It stops at the first check that fails, and prints what it saw instead: `FAIL after 31 checks: numpad . fits the selection  [[0,0],1.3391212549678997,0.999609375]`. When you change what a page does, add a check there.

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
60 checks passed
   17541 ms
```

It stops at the first step that fails. Read the exit code, not only the last line. The random clicks print their seed when they crash, so that the same clicks can run again:

```console
$ curl -s http://127.0.0.1:3041/_vein/bundle > /tmp/bundle.json
$ node scripts/clicks.mjs web/public/vein.wasm /tmp/bundle.json '{"group":"Controls"}' 22317 300
fine 22317 300 1101
```
