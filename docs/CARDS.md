# Transcript Card Hierarchy (`Card` → `GroupCard` / `ToolCard`)

All collapsible cards in the chat transcript inherit from one composable hierarchy so behavior changes (fold states, default expansion, collapsed summaries, partial-state opt-outs) live in **one** place rather than drifting across individual cards.

## Hierarchy

```
card.rs  (Card — base collapsible component)
 ├── group_card.rs  (GroupCard — collapsible container of child cards; nestable)
 │    ├── work_group_card.rs     (preset: icon=hammer, heading=Worked for <dur>, summary=<digest>)
 │    ├── thought_group_card.rs  (preset: icon=brain,  heading=Thought for <dur>)
 │    └── tool_group_card.rs     (preset: icon=stack/tool, heading=<brief counts>, items=ToolCard)
 ├── tool_card.rs  (ToolCard — central registry & dispatcher for all tool cards)
 │    ├── slack_tool_card.rs             (slack__speak / scv__slack_speak · default=expanded · has_partial=true)
 │    ├── ask_card.rs                    (chat__ask · default=pending?expanded:collapsed · has_partial=false)
 │    ├── approval_card.rs               (approval · default=pending?expanded:collapsed · has_partial=true)
 │    ├── tool_label_card.rs             (chat__label · default=expanded · has_partial=false)
 │    ├── tool_bash_card.rs              (bash · default=collapsed · has_partial=true)
 │    ├── tool_codemode_card.rs          (codemode · default=collapsed · has_partial=true)
 │    ├── tool_browser_evaluate_card.rs  (sandbox__browser_evaluate · default=collapsed · has_partial=true)
 │    ├── tool_browser_open_card.rs      (sandbox__browser_open · default=collapsed · has_partial=true)
 │    ├── tool_vcs_pr_card.rs            (chat__vcs_open_pr · default=collapsed · has_partial=true)
 │    └── tool_call_card.rs              (generic fallback for any unregistered tool fn)
 ├── reasoning_card.rs  (extends Card)
 └── user_card.rs       (extends Card's level engine · has_partial=false · collapsed "N more lines..." cue)
```

Typical rendered tree inside a turn:

```
GroupCard (WorkGroup)
 └── GroupCard (ToolGroup)
      ├── ToolCard (SlackToolCard)
      └── ToolCard (AskCard)
```

## Shared `Card` Contract (`app/src/components/card.rs`)

Every `Card` shares the same header/body anatomy and state machine:

```
| (icon) (heading) (summary) [trailing]
| (content)
```

- **States:** `collapsed`, `partial`, `expanded`.
- **`default`:** JS expression (`CardOpts::default`, defaults to `'collapsed'`).
  - Effective level precedence (identical in both `card::level_expr` and `card::toggle_level`):
    `row.level` (explicit user toggle) → `advanced && running` (`partial`) → `nested` (`expanded`) → card `default`.
- **`has_partial`:** when `false`, click-to-toggle skips `partial` and cycles strictly `collapsed <-> expanded`.
  - Currently `has_partial: false` on: `user_card`, `ask_card`, `tool_label_card`.
  - Individual rows can also dynamically set `row.twoState = true` when content is too short for a distinct partial view (e.g., short `reasoning` or `bash` output).
- **`head_only_toggle`:** set `true` for cards with interactive controls inside `body` (`ask_card`, `approval_card`) so clicking buttons/inputs never collapses the card.
- **`.card-summary`:** single-line CSS-ellipsized preview in the header that displays **only while `.is-collapsed`** (hidden automatically by `card.rs` CSS whenever `:not(.is-collapsed)`). Do not invent per-card summary classes.

## `GroupCard` Contract (`app/src/components/group_card.rs`)

- `work_group_card`, `thought_group_card`, and `tool_group_card` are thin `GroupSpec` presets calling `group_card::render(...)`.
- **Single-child rail suppression:** `.group-body.is-single` drops the outer border-left/indent whenever a group wraps a single row (`rows.length === 1`) so cards don't render double blockquotes.
- **Per-instance default expansion (`session::row_default_level`):** a `ToolGroup` or `WorkGroup` defaults to `'expanded'` **iff** at least one of its actual child rows defaults to `'expanded'` (e.g., `slack__speak`, pending `ask`, `tool_label`, pending `approval`). Sibling cards inside keep their own defaults.

## Adding a New Specialized `ToolCard`

Do **not** add `match kind` branches in `session.rs` or name exclusions in `tool_call_card.rs`.

1. Create `app/src/components/<my>_card.rs` using `card::render(...)` (or `tool_call_card::card(...)`) and declare `KIND`, `ICON`, `prepare`, `phrase`, `brief`, `parts`.
2. Add **one** `ToolSpec` entry to `SPECS` in `app/src/components/tool_card.rs` (and register its CSS in `mod.rs` + demo in `storybook.rs`).

`session.rs` and `tool_group_card.rs` automatically pick up kind mapping, pairing, default-level propagation, `has_partial`, icons, group summaries, and rendering from `tool_card::SPECS`.
