---
id: main-red-a-boss-on-a-lofted-barrels-rim-refuses-its-shave-at-an-unsupported-join
kind: issue
title: main red: a boss on a lofted barrel's rim does not shave off, JoinCarrierUnsupported on a spline edge
status: open
opened: 2026-12-25
priority: P2
cost: M
---


Found by SCALAR's after-merge slow run for PR 10934, and not that PR's.

## What

`sweep`'s
`a_vertex_beside_a_lofted_wall_joins::a_barrel_bossed_at_its_rim_and_shaved_is_the_barrel_again`
(`crates/sweep/tests/a_vertex_beside_a_lofted_wall_joins.rs:88`), a slow
row, panics at line 68, on "the boss shaves off":

`JoinCarrierUnsupported { edge: EdgeKey(30v5), carrier: Nurbs, closed: false }`

The boss unites with the barrel. The subtraction that should take it off
again is what refuses. The row tries three poses, and the message does
not say which one refused.

## Where it is red

The same message on main at `229dae4d8a` (just before PR 10934),
`d91aac83bb` (its merge), `232fb375b9` and `6eef550e4d` (2026-12-25).

## Not known

The cause, and the commit that turned it red: nothing was bisected. The
row came with PR 10296, and its file was last changed by the merge
`ec1128c116` (a loft takes a match), which makes that merge a place to
start and no more.
