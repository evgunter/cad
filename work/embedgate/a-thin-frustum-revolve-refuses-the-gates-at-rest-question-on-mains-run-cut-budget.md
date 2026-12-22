---
id: a-thin-frustum-revolve-refuses-the-gates-at-rest-question-on-mains-run-cut-budget
kind: issue
title: A thin frustum's revolve refuses the gate's at-rest question on main's run-cut budget after main's merge, so tess-meter's MESH-5 reach probe mints no cone wall
status: dispatched
opened: 2026-12-20
priority: P1
cost: M
branch: embedgate/thin-frustum-runcuts
---


## Finding

`tools/tess-meter/tests/r1_mesh5_reach.rs`
`a_public_door_mints_the_removed_refusal` (its assert at `:188`, "the
sweep minted no cone wall at all") is red on EMBEDGATE's merge of main
into the gate (PR 9689; CI's `tools` job 156411105042 on `15492450c9`,
and locally on the merge, 176 s at dev). Locally at dev it passes on
both parents:
- main `1f6c5958fc`, in 0.13 s;
- the gate `c4175e1de3`, in 336 s.

The probe revolves frustum wedges, and only one of its rows mints a cone
wall: `r 1..1.0000001`, height `1`. On the merge that row's revolve
refuses at the finish:
`NotFinished { EmbeddingUncertified { Budget { stop: RunCuts {
max_run_cuts: 4096 }, a: 3v1, b: 5v1 }, width: Cell } }`. That is main's
part reading beside a shared cell (`CellBudget::RunCuts`,
`crates/topo/src/clearance.rs`), stopping inside the gate's at-rest
question. Main asks no embedding question of a revolve, and the gate
before main had no part reading, so neither parent reaches it. The
other rows refuse on both parents in the same way (`OutsideSessionBox`,
`LaminaWedge`).

The body is a wedge of a frustum whose radii differ by `1e-7`, so its
cone wall is within a few bands of a cylinder's. That faces `3v1` and
`5v1` are the cone and a neighbour has not been read.

## Fix

Read the pair: which faces, what they share, and why the part's bracket
neither clears the band nor falls in it after 4096 cuts. Then decide
whether the at-rest question should ask the part reading here, or
whether the bracket stalls where it should decide.
