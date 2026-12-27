# harness-blood

[harness](../harness) in the [Blood language](https://github.com/anomalyco/blood). Its database, its API and its components are here as units. Its screens and the part that runs agents are not. Three tools show the units, all on one engine:

| Page | What it shows |
|---|---|
| `/storybook` | Every component in every state on one canvas, with the tree that the engine drew |
| `/db` | The schema as a diagram, the rows, and read-only SQL |
| `/api` | Every route with its inputs, outputs and errors, and a form that sends it |

## Run it

    ./scripts/dev.sh     # http://127.0.0.1:3041, builds again when a .blood file changes
    ./scripts/ci.sh      # types, lint, bandage, tests, release builds, random clicks, 60 checks in blood-browser

It needs Blood 0.0.24 in `~/.blood`, a `wasm-ld` (rustup has one) and `blood-browser` on the path. `HARNESS_PORT`, `HARNESS_DATA` and `HARNESS_FILES` change the port, the database file and the folder of the files (`data/files`).

The server listens on this machine only. Who sends no token is the owner of this machine, an admin. Signing in, devices, tokens and rights are there, but two things have to change before the tablet can use it over the LAN: the server has to listen there, and a request without a token must no longer be the owner.

## Where things are

    units/        what the app is: components, pages, tables, APIs. Pure YAML. See docs/units.md
    vein/         the engine for units: values, expressions, contract, frames and their diff. It has no capability, so it cannot reach a file or the network
    web/          the engine as wasm for the browser, and host.js, which applies its patches to the DOM
    server/       hyper-blood + bsqlite: turns tables into a schema and API units into routes
    scripts/      dev, ci, e2e

Why these libraries and not others: docs/stack.md. How to build, check and test, with example output: AGENTS.md.
