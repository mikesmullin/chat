# harness-blood

The start of [harness](../harness) in the [Blood language](https://github.com/anomalyco/blood). Three tools so far, all on one engine:

| Page | What it shows |
|---|---|
| `/storybook` | Every component in every state on one canvas, with the tree that the engine drew |
| `/db` | The schema as a diagram, the rows, and read-only SQL |
| `/api` | Every route with its inputs, outputs and errors, and a form that sends it |

## Run it

    ./scripts/dev.sh     # http://127.0.0.1:3041, builds again when a .blood file changes
    ./scripts/ci.sh      # types, lint, bandage, tests, release builds, 35 checks in blood-browser

It needs Blood 0.0.24 in `~/.blood`, a `wasm-ld` (rustup has one) and `blood-browser` on the path. `HARNESS_PORT` and `HARNESS_DATA` change the port and the database file.

The server listens on this machine only, and nobody has to sign in. Give it a login before you open it to the LAN for the tablet: `/api` can write the unit files.

## Where things are

    units/        what the app is: components, pages, tables, APIs. Pure YAML. See docs/units.md
    vein/         the engine for units: values, expressions, contract, frames and their diff. It has no capability, so it cannot reach a file or the network
    web/          the engine as wasm for the browser, and host.js, which applies its patches to the DOM
    server/       hyper-blood + bsqlite: turns tables into a schema and API units into routes
    scripts/      dev, ci, e2e

Why these libraries and not others: docs/stack.md.
