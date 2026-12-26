---
id: a-draft-beside-a-spline-face-takes-minutes
kind: issue
title: A draft of a wall that crosses a spline face takes minutes
status: open
opened: 2026-12-26
priority: P3
cost: H
---


`topo::draft_faces` drafts a wall with a spline-walled hole through it to
its closed form, and takes about five minutes over it: 310 s for the whole
of `draft_curved_neighbours::a_spline_walled_hole_matches_its_closed_form`
(`crates/sweep/tests/draft_curved_neighbours.rs`) at opt 2, beside other
work, and 1855 s unoptimised. At opt 2 a ring-shaped groove takes 20 s and
a round hole about one.

Stacks taken during the run stand in `faces_stand_apart`
(`crates/topo/src/draft.rs`), which asks `clearance::embedded` of every
pair with a curved face where either face changed, inside
`injective::certify_cells`. Which pair takes the time, and whether it is
a wall against the spline face beside it or two halves of the hole, was
not measured. The shell asks the same question of its own pairs
(`crates/topo/src/shell.rs`).

Two held faces are worth a look first: neither surface moves, and only
their boundaries do, so what they share is already settled wherever
their old regions reached. Done when such a draft takes seconds.
