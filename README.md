# harness-blood

[harness](../harness) in the [Blood language](https://github.com/anomalyco/blood). Its database, its API and its components are here as units. So are its queue, its cycles, its jobs, its crons, its webhooks and its judges, with a mock in place of a model. Its screens and the part that asks a real model are not. Three tools show the units, all on one engine:

| Page | What it shows |
|---|---|
| `/` | What happens now: what came in, what waits for a slot, what runs, and the levers of the queue. Nuke empties the database and keeps the setup |
| `/inbox` | What came in from other systems, in the look of Slack, a mail program or Jira. Make a task from an item, or delete it |
| `/board` | The tasks by column. Drag them, release Backlog to Todo, and open one to see what worked on it |
| `/cycles` | The cycles of all blueprints. An open one shows its blueprint, the stage where it is, and every visit with the chat that did the work |
| `/jobs` | The runs of jobs with their stages, their log and what they ask, and everything that starts by itself, with its next time |
| `/chats` | The chat sessions, also those of cycles and jobs. Begin one, write to it, and take back what still waits in the queue |
| `/sandboxes` | The desktops of [sbox-b](../sbox-b) as small pictures, only to look at. A click opens one in full size, with the mouse and the keyboard |
| `/quality` | How good the work of a factory is: its judges and what they said, what it should do better, and its benchmarks with their scores |
| `/metrics` | What all sessions used: tokens, times and tools by day, and the sessions behind the numbers |
| `/storybook` | A wall of collections. An open one has its components in every state on a canvas, with the tree that the engine drew |
| `/db` | The schema as a diagram, the rows, and read-only SQL |
| `/api` | Every route with its inputs, outputs and errors, and a form that sends it |

## Run it

    ./scripts/dev.sh     # http://127.0.0.1:3041, builds again when a .blood file changes
    ./scripts/dev.sh --mock   # the same, with a mock that answers in place of a model and sends work by itself
    ./scripts/ci.sh      # types, lint, bandage, tests, release builds, random clicks, 177 checks in blood-browser

It needs Blood 0.0.24 in `~/.blood`, a `wasm-ld` (rustup has one) and `blood-browser` on the path. The database and the files are in `.factory/`. `--root` and `--port` change the folder and the port, and `.factory/config.yaml` has the port, the model and the limits of the models. The sandboxes come from `sbox-b` at `127.0.0.1:3000`, or where `SBOX_HOST` and `SBOX_PORT` say. They are real ones, also with `--mock`.

The server listens on this machine only. Who sends no token is the owner of this machine, an admin. Signing in, devices, tokens and rights are there, but two things have to change before the tablet can use it over the LAN: the server has to listen there, and a request without a token must no longer be the owner.

## Where things are

    units/        what the app is: components, collections of them, pages, tables, APIs. Pure YAML. See docs/units.md
    vein/         the engine for units: values, expressions, contract, frames and their diff. It has no capability, so it cannot reach a file or the network
    web/          the engine as wasm for the browser, and host.js, which applies its patches to the DOM
    server/       hyper-blood + bsqlite: turns tables into a schema and API units into routes
    scripts/      dev, ci, e2e

Why these libraries and not others: docs/stack.md. How to build, check and test, with example output: AGENTS.md.
