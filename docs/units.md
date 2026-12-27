# Units

A unit is one YAML file. It says what something is, and the engine does the rest. It can be read in one sitting, copied to another app, and reviewed in a pull request. The comments of a review are in a file beside it, `<unit>.review.json`, one per line.

The engine checks each unit when it is saved. A unit that breaks its contract shows its errors in its own place, and everything else keeps running.

## Component

    component: switch
    group: Controls
    doc: A toggle. The parent keeps the value.
    props:
      checked: {type: bool, doc: Whether it is on.}      # str bool num enum icon list obj any
    emits:
      change: "{checked}, the value that the user asks for."
    on:
      toggle: "emit change {checked: !checked}"
    template: |
      <button class="sw {checked ? '' : 'is-off'}" @click="toggle"><slot/></button>
    css: |
      .sw { display: inline-flex; }
    states:
      - {name: On, props: {checked: true}}
      - {name: Off, props: {checked: false}}

Also: `state` (its own values), `derive` (values computed from others), `width` (of its stage in the storybook), `source` (where it was ported from).

What a component **can** do: read its props, its state and what it derives, set its own state, and emit.

What it **cannot** do, because there is no way to write it:

- reach `window`, the DOM, the network, storage or another component
- ask for a redraw. The engine draws once per frame, and only if something changed, so there is no loop to get into
- run forever. Expressions have no loops and no recursion, and `x / 0` is `0`
- style anything but its own elements

What the contract refuses:

- a component without `states`, or with an enum value or a bool that no state shows
- a list without `:key`, a prop or an event that does not exist, a name that is not in scope
- `<script>`, `onclick=`, an `id`, `position: fixed`, a selector for `body`

### Template

`:if` `:else` `:for="x, i in list"` `:key` `:is` `:props`, `attr="text {expression}"`, `attr={expression}`, `@event="handler(args)"`, `<slot/>`. A tag in PascalCase is a component.

### Statements

`set path = expression`, `emit name {…}`, `when condition: statement`. One per line.

### Functions

len upper lower trim round floor ceil min max abs sum join split contains starts ends slice fixed str num json keys values map filter find some every sort reverse range merge get replace type bytes ms plural index parse put uniq flat hash

## Page

A page is a component with effects. It has `page:` in place of `component:`, and four more statements: `call operation {inputs} -> state`, `copy text`, `go path`, `reveal instance` and `mark instance`. It is the only place that talks to the API, and it does so by the name of an operation in an API unit.

- `load` runs when it opens, `live` when another client changed something (`event.topic`), and `<state>_done` after an answer
- an answer is `{ok, status, data, loading}`
- `$units` are all units, and `$tree` is what is on the canvas

## Table

    table: prs
    doc: One change that wants to go into a repository.
    columns:
      id: {type: int, pk: true, doc: …}                   # text int real bool time json blob
      repo_id: {type: text, not_null: true, ref: repos.id, on_delete: cascade, doc: …}
      state: {type: text, default: open, options: [open, merged], doc: …}
    indexes:
      prs_by_number: {on: [repo_id, number], unique: true}
      prs_by_state: [repo_id, state, number desc]
    seed: [{…}]

At the start the server compares the units with the database. It **adds** what is missing by itself. It never drops or changes anything: `/db` shows the difference with the SQL, and a person decides.

## API

    api: vcs
    base: /api/vcs
    routes:
      pr:
        get: /prs/{id}
        doc: One pull request.
        tool: true                                        # also an MCP tool
        in:
          id: {type: int, doc: …, example: 2}             # str int num bool enum any
        sql: SELECT * FROM prs WHERE id = :id
        one: true
        none: pr_missing                                  # which error it is when there is no row
        errors:
          pr_missing: {status: 404, message: …, fix: …}
        out: prs                                          # a table, [table], or {name: type}

Also: `check` (a condition and its error), `set` (computed values), `unique` and `foreign` (which error a refused write is), `touches` (which topic other clients hear about), a list of `sql` statements (all or none), and `run` (a function of the host, for what a statement cannot do).

Inputs are always parameters and never text in the statement. SQLite prepares each statement at the start, so a wrong column is an error of the unit and not of a caller. A route with an error does not start, and the others do. The same definition serves HTTP, `/openapi.json` and `/mcp`.
