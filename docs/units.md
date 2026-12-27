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

Also: `state` (its own values), `derive` (values computed from others), `width` and `height` (of its stage in the storybook), `source` (where it was ported from), and `overlay: true` for a dialog, which may then use `position: fixed`. The storybook keeps it inside of its stage.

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

`<rich of={md(text)}/>` and `<rich of={code(text, 'rust')}/>` draw Markdown and coloured code. It is a tree of elements and never HTML text, so nothing in it can run.

**Events** of an element: `click dblclick input change keydown submit focusin focusout`, and

- `outside`: a click anywhere else. A menu closes with it.
- `enter leave move`: the pointer, with `event.x`, `y`, `w` and `h` in pixels of the element
- `wheel`: the same, with `event.dy`
- `drag`: the same, with `event.phase` (`start`, `move`, `end`), `dx` and `dy`
- a drag also has `event.over`, the value of the nearest `data-drop` under the pointer, and `event.part`, how far down in it from 0 to 1
- `event.value` is the text of an input or whether a box is checked, and `event.key` is the key. A file input gives `{name, size, text}`.
- an event goes to the first element from the target upwards that listens to it, and no further

**Attributes that the host helps with:**

- `data-keys="Enter ArrowUp"`: the component takes these keys over. Shift and Enter is still a new line.
- `data-grow` on a text area: it is as high as its text. Give it a `max-height`.
- `data-stick` on a list: it stays at its end until the reader scrolls up
- `autofocus`: it gets the focus when it appears. Not on a canvas, where many components are open at once.
- `data-view`: it scrolls into sight when it appears

### Statements

`set path = expression`, `emit name {…}`, `when condition: statement`. One per line. A derived value is the old one until the handler ends, so do not read it after a `set` it depends on.

### Functions

len upper lower trim round floor ceil min max abs sum join split contains starts ends slice fixed str num json keys values map filter find some every sort reverse range merge get replace type bytes ms plural index parse put uniq group flat hash sqrt sin cos pow search grouped outline

`md(text)` `code(text, language)` for `<rich>`. For times, which are milliseconds or ISO text: `time(x)`, `date(x, form, shift)`, `ago(x, now)` ("5min ago"), `since(x, now)` ("5m"). `count(n)` is "41.0k". `md(text, 'line')` is Markdown without paragraphs, for a title. `group(list, x => key)` splits a list into `{key: [..]}` in one walk: use it in place of a `filter` inside of a loop, which takes the square of the time. `search(list, query, keys)` filters the rows of a table: words, `key:value` and `-key:value`. `grouped(list, keys, shut)` gives rows and the heads of their groups as one flat list, and `outline(levels)` numbers a tree as 1, 1.1, 1.2. A component has no clock: the page gives it `now`.

## Page

A page is a component with effects. It has `page:` in place of `component:`, and more statements: `call operation {inputs} -> state`, `copy text`, `go path`, `query {name: value}`, `reveal instance`, `fit instance`, `mark instance`, `title text`, `keep {name: value}`, `save {name, type, text}` and `after ms handler`. It is the only place that talks to the API, and it does so by the name of an operation in an API unit.

- `load` runs when it opens, `live` when another client changed something (`event.topic`), and `<state>_done` after an answer
- `route` runs when the page is open and its address changes, by a link or the back button
- an answer is `{ok, status, data, loading}`
- `$route` is `{path, query, kept}`
- `keep` puts values in this browser, and `$route.kept` has them at the next visit. For a draft or the columns of a table, and not for data.
- `after` runs a handler later, and starts again when it is called again. When the page closes first, the handler runs then, so an edit is not lost.
- `save` gives the user a file
- `title` is the title of the tab
- `query` puts values in the address, and takes out the ones that are empty. It leaves no trail for the back button.
- `reveal` puts an instance in the middle of the canvas at 1:1. `reveal null` does so with everything that has `data-fit`, and shows its start when that is too much.
- `fit` makes an instance as large as the canvas allows, up to 4:1. When it is that already, it goes back to 1:1.
- both take the `data-fit` box around an instance, when the instance is all that is in the box or draws nothing of its own
- a child of `data-frame` gets no outline from `mark`, because its frame shows the selection
- `$units` are all units, and `$tree` is what is on the canvas. `shown` is false for a component that draws nothing at the moment.
- `key`, a handler with this name, gets each key that no field takes, such as Escape. `event.code` names the place on the keyboard, such as `NumpadDecimal`

**What it costs.** A component whose props, state and slot are what they were is not drawn again: the engine copies its part of the last frame. When a second goes by, only what reads `$now` is drawn. So give `now` only to what shows a time.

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

Also: `key: [a, b]` (a primary key of many columns), `unique: [[a, b]]`, `checks: [expression]`, `auto: true` (a number is never used again), `nocase: true`, and `where` in an index.

At the start the server compares the units with the database. It **adds** what is missing by itself. Before it changes a database that exists, it puts a copy in `backups` beside it. It never drops or changes anything: `/db` shows the difference with the SQL, and a person decides.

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

Also: `check` (a condition and its error), `set` (computed values), `unique` and `foreign` (which error a refused write is), `touches` (which topic other clients hear about), a list of `sql` statements (all or none; the last one is the answer), `parts` (lists that an answer with `one` also has, each from its own statement), and `run` (a function of the host, for what a statement cannot do).

**Who may call it** is in `needs`: `anyone`, `user`, `admin`, or a capability such as `pr.merge`. It can stand at the top for all routes. The engine checks it, so no route does that by itself. A route that changes something and has no `needs` is a warning.

A check inside of the statements is `{must: SELECT …, error: code}`. When it finds no row, nothing of the write stays.

What several routes check is a **guard**. The API names it once in `guards: {read: {must: SELECT …, error: code}}`, and a route says `guard: read`. It runs before the statements, and also before a function of the host. A guard that needs an input that its route does not have is an error.

Every rule and statement also knows `:now` (milliseconds), `:new_id`, `:me` (the id of the person), `:me_name`, `:me_handle` (their name in a mention), `:admin` and `:device`. A route with `token: pat_` makes a new token: the statement gets `:token_hash` and `:token_hint`, and the answer has `token`, or `cookie: set` puts it in the cookie.

Inputs are always parameters and never text in the statement. SQLite prepares each statement at the start, so a wrong column is an error of the unit and not of a caller. A route with an error does not start, and the others do. The same definition serves HTTP, `/openapi.json` and `/mcp`.

`out` also says which columns are a bool or JSON. `{..: conversation, events: int, asks: [asks]}` has the columns of a table, one more, and a part with the shape of another table.

A route with `run` can answer with a file (`file: true`): the function gives its `path` and `type`. The browser gets it in a sandbox, and downloads what is no picture, sound, video, PDF or text. A route that takes a file raises its limit of 1 MB with `max_body`.
