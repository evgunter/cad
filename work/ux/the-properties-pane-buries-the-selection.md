---
id: the-properties-pane-buries-the-selection
kind: issue
title: Properties is one long column in which the creation menus sit above the selected node and every field carries two more buttons
status: closed
opened: 2026-12-10
priority: P1
cost: M
branch: ux/inspector
closed: 2026-12-14
pr: 9151
---

## Finding

Ev: "It's not clear where to find things, and generally all the info
is off in the right pane." Driven in a 1400 × 900 window:

- The creation sections (`Add feature`, `Combine bodies`,
  `Reshape a body`, `Assemble parts`, `Requirements`) sit at the top of
  Properties and stay open once opened, so the selected node's rows
  start at y ≈ 450 and its last rows (the extrude's `reads profile`,
  the fillet's `selection`) fall below the window bottom. Opening the
  blend tool pushes the selected node's rows off screen entirely.
- `variables` is the last thing in the column, below the selection, so
  the variable list moves every time the selection changes and is
  usually off screen.
- Every value row carries `range?` and `name…` under it, so a revolve
  is eight rows of buttons for four numbers.
- Every node, a profile included, shows `free-move probe (m, display
  only): 0 0 0`, a display-only debugging aid, before its own values.
- A profile with no loops says `this feature carries no parameters`
  directly above the loop editor that is its parameters, offers
  `Extrude` and `Revolve` enabled (they produce nothing), and shows
  `Discard pending changes` with nothing pending.

## The design

`properties_ui` (`crates/viewer/src/pane/properties.rs:56`) draws five
scopes in call order (creation, the open tool, the selection, the
variables, the part-file sources), so where a thing sits is the height
of everything above it. Each scope has its own surface instead:

- **A create bar**: one non-wrapping line of menus under the toolbar
  (`Add ▾  Combine ▾  Reshape ▾  Assemble ▾  Require ▾`) lists
  everything that can be made, always. Extrude and Revolve are in it.
  An entry that cannot apply now is greyed and says what it waits for
  ("select a profile with a loop").
- **The inspector** (the Properties pane), top to bottom: the open
  tool, if one is open (prompt, picks, Commit/Cancel; one
  `open_tool_ui` dispatching on the `Tools` open value); the selected
  node's name (renamed in place), status and Delete; the acts that take
  it (Extrude, Revolve, Add to the product), enabled only when they
  would produce something, reading the same admission the create bar
  reads; the node's own values; then, folded, *Reads / read by* and
  *Display* (shown, the free-move probe).
- **What edits a node is one value**, `EditSurface` =
  `Slots | Profile | Placement | Nothing`, which the inspector draws by
  matching on; "this feature carries no parameters" is its `Nothing`
  arm, so it cannot be drawn above a profile's loop editor.
- **A Variables pane** (`Pane::Variables`) docked under the inspector,
  with its own scroll, sized to its rows up to a cap as the recipe
  graph's pane is. It does not move when the selection changes; `edit
  t` scrolls it and leaves the inspector where it was. How tall it
  starts against the recipe graph is GRAPH's
  `the-graph-pane-starts-as-a-sliver`.
- **One row per value**: `distance [10 mm] ⋯`. The unit is part of
  what the field shows and takes. The doors (name its variable, set a
  range, pick a unit) sit behind `⋯`, which right-click on the field
  also opens. An unused door draws nothing; a used one shows its state
  on the row (`= t`, `5..20 mm`).

A revolve selected at 1400 × 900 reads `Revolve 1 ● ok ⋯`, its axis
point, heading and angle one line each, `▸ Reads (Profile 1)` and
`▸ Display` folded, and the Variables pane below, unchanged as the
selection changes.

The profile editor's half is
`work/ux/the-profile-editor-reads-as-code.md`. Plain defects the
implementing lane fixes with this: Extrude and Revolve enabled on a
profile with no loops; `Discard pending changes` drawn with nothing
pending (`untouched` is already computed in `edit_profile_ui`); the
node's name drawn three times (`standing_ui`, `label_ui`,
`display_ui`).

The files are shared: `pane/{properties,create,profile}.rs` and
`widgets.rs` with DOORS, FORMWORDS, VNEWS and CHROME; `Pane` and
`initial_layout` with GRAPH (`model_stack`, `fit_graph_share`).

## Overflow (exploratory drive 1, 2026-12-11)

At 1400 px the rectangle row (`centre x y unit width unit height unit`)
clips its height unit picker at the window edge, and `Delete "Profile 1"
(…) and 1 dependent feature` is cut off; there is no horizontal scroll.
