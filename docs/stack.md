# The stack

## Chosen

| For | What | Why |
|---|---|---|
| Language | Blood 0.0.24, pinned | One language for the server and the browser. `needs` rows say what each function can reach, and the compiler holds it to that |
| Server | [hyper-blood](https://github.com/tunnckoCoreHQ/hyper-blood) 0.5.0 | HTTP, OpenAPI, MCP, server-sent events, static files and a supervisor from one definition of an operation |
| Database | `bsqlite`, in Blood's repository | SQLite in Blood, no C. Used directly: the `sql` package on top of it cannot be shared between workers |
| UI | `vein`, in this repo, about 4,000 lines | m-js in pure Blood and wasm: web components, a virtual DOM and keyed patches, without the script from a CDN |
| Browser tests | [blood-browser](https://github.com/context-dot-dev/blood-browser) 0.1.3 | 53 checks in 17 seconds. It is slow with many elements, so the script looks at one group of components at a time |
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
- **Wasm cannot touch the DOM.** `web/public/host.js` (170 lines) does it. It holds no state and knows no component.
- **`bsqlite` is not all of SQLite.** Missing here: `EXPLAIN`, `pragma_table_info()`, `json_group_array`, recursive queries, and some subqueries that look at a column two levels up. All SQL of the 162 routes works around that. The server checks each statement at its start and names the ones that it refuses.
- blood-browser draws some short labels with an ellipsis that Chromium and Firefox do not. Trust its DOM more than its pixels.

## Compile time

Same machine, 64 threads, empty caches, dependencies already downloaded. The Rust app has 95,000 lines of its own and 21,000 in its two sibling crates. This project had 4,500 when this was measured. **So this is not a race between the languages.** It is what a change costs today in each project.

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
