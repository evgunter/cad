---
id: the-properties-pane-buries-the-selection
kind: issue
title: Properties is one long column in which the creation menus sit above the selected node and every field carries two more buttons
status: open
opened: 2026-12-10
priority: P1
cost: M
design: true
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

## The design question

Where creation lives (a toolbar or a palette, not the inspector), what
the inspector shows for a selection and in what order (the node's own
values first; display aids and provenance folded), and where variables
live (their own tab or panel). This is the "where are things" half of
Ev's report; integrating information into the viewport is the longer
half and starts with `a-failure-reads-in-kernel-vocabulary` and
`clicking-a-profile-segment-does-not-open-its-step`.
