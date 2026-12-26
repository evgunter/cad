---
id: the-census-reads-a-wall-tangent-to-a-curved-face-as-undecided-where-the-parting-reads-its-bend
kind: issue
title: census::edge_in_curved_face reads a wall tangent to a curved face as undecided, where the parting reads its second-order bend: one question, two answers
status: open
opened: 2026-10-31
priority: P2
cost: M
refs: [5793]
---

Found by the re-review of PR 5793 (CLEAVE). Unverified: no witness
has been built.

## What

`crates/topo/src/census.rs` `edge_in_curved_face` (`census.rs:4408`)
reads the sides of a line edge lying in a curved face of its own
solid. Where a wall of the edge is tangent to the face at first order
(`pm_census_ef_curved_wall_side` reads `Zero`), it reports the edge
undecided (`FaceThroughEdgeWedgeUndecided`, `TouchUnread::InBand`),
with no second-order reading.

The Boolean's parting asks the same question of the same edge
(`crates/topo/src/boolean/slit.rs` `walls_inside`, the tangent arm at
`slit.rs:1338`). There a tangent wall's side is read at second order,
`bool_rider_wall_bend_across`: a wall bending away from the face's
material leaves the face alone. So a same-solid body whose wall bends
away along a ruling of its own curved face would build at the parting
and then refuse at the census's tier-3′ pass. One question, two
answers (D3, one reading per question).

## Fix

Give the census the parting's second-order reading, ideally one shared
function of the two sheets' bends across the line, and build the
witness: a same-solid body with a wall tangent to its own cylinder face
along a ruling and bending away from it.

## Slate triage

2026-11-01: moved from `work/cleave/` by CLEAVE's split on its semantic seams (Ev, in chat: CLEAVE measured 114 budget points against 30). ONEREAD holds the boolean questions read by two homes; id and body unchanged. (CLEAVE orchestrator)

Moved from ONEREAD to HONEONE on 2026-11-20, by `git mv`, when ONEREAD merged into HONEONE: ONEREAD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEONE carries.

## 2026-12-19: the census's reading is now one function for every face kind

`coincident-edge-and-edge-in-face-wedges-are-read-by-two-readers`'s lane
(branch `honeone/one-wedge-reader-on-a-line`) folded `edge_in_curved_face`
into `census.rs` `edge_in_own_face`, which reads an edge in a planar or a
curved face of its own solid alike. Its first-order wall side is now
`pm_census_ef_wall_side` (renamed from `pm_census_ef_curved_wall_side`),
read for its sign: a wall behind the face's plane crosses. A wall on the
plane still descends only against a planar face (the touch analysis,
`rest::judge`, a ruled wall as its chord); against a curved face it
still refuses in band, so this row's question stands as written. The
parting's own first-order side, `slit.rs` `walls_inside`
(`bool_rider_wall_side`), is the same sign spelled a second time: the
one shared function this row owes would carry both orders.

## 2026-12-23: the census reads the second order (REACHHOLD, `reachhold/line-in-a-curved-wall`)

`census::wall_beside` reads how a wall and the curved face part square to
the line: a leaning wall by its lean and the two bends, a tangent one by
the carrier identity or the `Tangent` table along the line. So a wall
bending away along a ruling rests at both doors. What this row still owes
is the one shared function: `slit.rs` `walls_inside` spells its own first
and second order (`bool_rider_wall_side`, `bool_rider_wall_bend_across`).

## Read 2026-12-26 (nothing run)

How far apart are the two readers now, for the one shared function owed? `census::wall_beside` and `slit::walls_inside` differ in more than spelling:
- **The first order.** `walls_inside` levers the lean at `wedge_reach` of the wall alone. `wall_beside` levers at the lesser run of the wall and the face, square to the line. So one lean can be Zero at one and decided at the other.
- **A lean that is not Zero.** `walls_inside` stops there and answers. `wall_beside` goes on to weigh the lean against the bend that turns the wall back (`WallParts`), and asks `wall_comes_back`.
- **A lean of Zero.** `walls_inside` decides the difference of the two bends across the line at the reach, only on a `Line` edge. `wall_beside` leaves it to `wall_along_face`, which reads one carrier or the `Tangent` table.
- **On a curved floor**, `walls_inside` refuses `Tangent` where the bends are alike or go in. `wall_along_face` can answer for a wall on the same carrier.

`wall_beside` is the fuller reading. The code to settle first is the lever, since a shared function has one.
