# The stack

## Chosen

| For | What | Why |
|---|---|---|
| Language | Blood 0.0.24, pinned | One language for the server and the browser. `needs` rows say what each function can reach, and the compiler holds it to that |
| Server | [hyper-blood](https://github.com/tunnckoCoreHQ/hyper-blood) 0.5.0 | HTTP, OpenAPI, MCP, server-sent events, static files and a supervisor from one definition of an operation |
| Database | `bsqlite`, in Blood's repository | SQLite in Blood, no C. Used directly: the `sql` package on top of it cannot be shared between workers |
| UI | `vein`, in this repo, about 4,000 lines | m-js in pure Blood and wasm: web components, a virtual DOM and keyed patches, without the script from a CDN |
| Browser tests | [blood-browser](https://github.com/context-dot-dev/blood-browser) 0.1.3 | 60 checks in 17 seconds. It is slow with many elements, so the script looks at one group of components at a time |
| Code smell | [bandage](https://github.com/anveld-dev/bandage) 0.2.0, plus `blood lint` | Dead code, repeated code, cycles, complexity |

## Looked at, and not used

- **BloodHeroUI** draws on a GPU canvas. There is no DOM, so hilite, the browser's own tools and a cite by selector would not work. Taken from it: the explicit states of each component, and the format of the gallery.
- **bloodline** claims speed. Its author calls the benchmark "not very scientific". Only the post was read, not the code. hyper-blood already brings the MCP and OpenAPI that were asked for, and the routes are data, so another server can go below them later.
- **The MCP server example**: its idea is here. The scorer there has no `needs` clause and so cannot touch a file. `vein` has no capability for the same reason.
- **BloodQL**: the grid, Ctrl + Enter and the recent statements of `/db` come from it.

## Later

- **Actors** ([blade](https://github.com/ryuzcorp/blade), Rivet) for state that has to survive and stay in order between clients. Today a route says `touches: [topic]`, and each open page reads again what it shows. That is enough for these three tools. A chat session with many writers is where an actor earns its place.
- **Native apps** (Bone Native, by the author of the mobile pipeline). A phase of its own.

## What to know before you commit to it

- **Blood is two weeks old** as a public repository (12 December 2026), and it changes daily. Versions are pinned here, and an update is a task. There is no formatter yet.
- **Wasm cannot touch the DOM.** `web/public/host.js` (378 lines) does it. It holds no state and knows no component.
- **The HTTP client for a server with workers is `http.ClientFetch`.** `http.Client.Live` does not build there. Environment variables cannot go to the workers either, so `main` reads them once at the start. See `server/boxes.blood`.
- **`bsqlite` is not all of SQLite.** Missing here: `EXPLAIN`, `pragma_table_info()`, `json_group_array`, recursive queries, and some subqueries that look at a column two levels up. All SQL of the 162 routes works around that. The server checks each statement at its start and names the ones that it refuses.
- **`bsqlite` refuses a `UNION` inside `IN (…)` of an `UPDATE`** with "usage error", and only when there are rows to change. Two `IN` with an `OR` do the same.
- **`bsqlite` picks its index by simple rules.** A column of another row, such as `o.session_id = w.session_id` in a subquery, made it read every waiting turn to find one that was named by its id. Give such a value as a parameter, and measure with many rows.
- **`bsqlite` empties its journal only when nobody reads.** With steady readers it grows, up to a hard limit of 1 GB. See `fold` in `server/data.blood`.
- blood-browser draws some short labels with an ellipsis that Chromium and Firefox do not. Trust its DOM more than its pixels.

## Compile time

How it grew with the code: the first commit (`e018f51`) against the port of the database, API and components (`c600632`), measured side by side on 26 December 2026. The builds from scratch ran once each, and the small changes are averages of three runs.

| | First commit | After the port | Change |
|---|---|---|---|
| Blood code, with tests | 4,491 lines | 9,986 lines | 2.2× |
| YAML units (not compiled) | 1,761 lines | 19,598 lines | 11× |
| **From scratch, with empty caches** | | | |
| Server, dev | 15.8 s | 16.3 s | +3% |
| Server, release | 47.7 s | 51.8 s | +9% |
| UI engine (wasm) | 6.6 s | 7.4 s | +12% |
| Type check | 4.2 s | 4.4 s | +4% |
| **After adding a function** | | | |
| Server, dev | 4.2 s | 4.3 s | +1% |
| UI engine (wasm) | 1.5 s | 1.7 s | +10% |
| Type check | 5.0 s | 5.2 s | +3% |
| **After changing only a text or number** | | | |
| Server, dev | 3.0 s | 3.0 s | none |
| UI engine (wasm) | 0.63 s | 0.73 s | +16% |
| Type check | 0.13 s | 0.15 s | +15% |

Against the Rust harness, at the first commit: same machine, 64 threads, empty caches, dependencies already downloaded. The Rust app has 95,000 lines of its own and 21,000 in its two sibling crates. This project had 4,500 when this was measured. **So this is not a race between the languages.** It is what a change costs today in each project.

| | Rust harness | harness-blood |
|---|---|---|
| Browser part, cold | 19.6 s + 0.8 s bindgen | 7.3 s |
| Server, dev, cold | 34.8 s | 15.8 s |
| Server, release, cold | not measured | 47.2 s |
| **Change a component** | **5.5 s + 0.8 s bindgen** | **0.3 s, no build: saved to on screen** |
| Change a table or a route | 7.7 s | 0.2 s, no build: the server restarts |
| Change server code, dev | 7.7 s | 3.8 s |
| Change the UI engine | – | 1.5 s |
| Type check after a change | 0.5 s (the app crate) | 4.9 s (everything) |
| wasm | 4.6 MB (the whole app) | 0.48 MB |

Measured again with all tables, routes and components in it: a component 0.1 s, a route about 0.3 s, server code 3 to 5 s, the UI engine 1.6 s, the type check 5 s, and 0.55 MB of wasm.

A cold Blood build is not fast for its size, and its type check after a small change is slower than Cargo's. The gain is in the units: components, tables and routes are data, so changing them builds nothing.
