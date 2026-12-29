# Porting from harness

The source is `/workspace/harness` (Rust). **Read it, never write to it, and never run it.** Its `.factory/` folder, its database, its `.env` and its logs are private: do not open them. All example data here is invented (repositories `atlas` and `lantern`, people `ann` and `ben`, agents `planner`, `builder` and `reviewer`).

Read `docs/units.md` first. Then read two or three units that exist, such as `units/components/harness/pr-thread.yaml` and `tool-bash-card.yaml`.

## Components

The source of one is `app/src/components/<name>.rs`. Its CSS is in the same file, and shared rules are in `web/storybook.css` and `web/styles.css`. Its examples are in its `demo()` or in `samples.rs`.

1. **Same look.** Copy the CSS values. Drop the prefix `:is(#sb, #home)`. A rule for a child component goes to that child. A shared token that is missing goes to `web/public/theme.css`: tell the lead, do not edit it.
2. **Same behaviour.** What it keeps to itself is `state`. What the app keeps, such as the open run or the draft, comes in as a prop, and a change goes out with `emit`. A call to the API or to a store is an `emit` too: a page makes the call.
3. **Same hierarchy.** Where the Rust uses another component, use that component. Do not copy its markup. If it belongs to someone else and is not there yet, write the tag as it will be: kebab file name, PascalCase tag, and the props that its Rust function takes. Check again when it is there.
4. **Every state.** One for each look: empty, loading, error, long text, open, disabled, each value of an enum and both values of each bool. The contract asks for the last two.
5. `group` is one of: Inference, Version control, Jobs, Automation, Factory, Metrics, Controls, Layout, Global. `source` is the path of the Rust file. `doc` is one or two plain sentences.
6. A file of the Rust app that is only state, API calls or a store has no unit. Say so in the report. A helper that several components share becomes an expression in `derive` or a small component.
7. If the engine is missing something, do not work around it with something that looks nearly right. Leave it out, and report exactly what is missing.

Check each one: `scripts/units.sh <name>` has to say ok, and `scripts/shot.sh <name> <file.png>` makes a picture. **Look at the picture**, compare it with the CSS and the markup of the source, and use the component where it has events.

## API

1. A route that a statement can do is `sql` in `units/api/<area>.yaml`. Only what needs the disk or git is a function in `server/<area>.blood`, in the list at its top.
2. Same rules as the Rust: who may do it, what is refused, and in which order things happen. Paths can be better (`DELETE /api/x/{id}` in place of `POST /api/x-delete`), and the names of fields are those of the columns.
3. Every error has a code, a message that a person can read and, where it helps, a `fix`. Every route has `needs`, `doc`, `out` and examples for its inputs.
4. `bsqlite` is not all of SQLite. It has no `json_group_array`: use `parts`, or `group_concat`. It has no recursive query, and it refuses some subqueries that look at a column two levels up. The server names each statement that it refuses at the start.
5. Files are below `w.files` (`.factory`), with the layout that the Rust has below `.factory`. A path or a name of a caller goes through `place`, `is_slug` or `is_ref` in `server/disk.blood` before anything uses it. Git runs with `git(dir, args)`. There is never a shell.
6. A route that needs the agent engine (a model, a running session and its sandbox, an MCP connection) cannot work here yet. **Leave it out and list it.** Do not write a route that only pretends. A message to a chat is the exception that shows how: it is a turn in the queue (`World.enqueue`), and who answers is the `Brain`.
7. Tests for functions that write to disk or run git are in `server/<area>_tests.blood`, in a folder below `.build/`.

Try each route on a server of your own: build with `blood build harness.main -o .build/server-<area>`, and start it with `server start --root .build/<area> --port <port>`.
