---
id: two-faces-that-share-a-vertex-alone-and-touch-anywhere-in-the-band-spend-the-pair-budget
kind: issue
title: Two faces that share a vertex and no edge, and touch or overlap within the band anywhere on them, are routed to the certificate, which splits the touch to the pair budget rather than refusing it typed
status: open
opened: 2026-12-17
priority: P2
cost: M
---


## Finding

Found by `embedchart/vertex-alone` (2026-12-17), measuring the cost of
routing a pair of faces that share a vertex alone to the certificate
(`crates/topo/src/clearance.rs:2803`–`2850`; `Shared::as_near`,
`crates/topo/src/injective.rs:1163`). The census door of `a9195069a8`,
dev opt-level 1, `f64`, on `embedchart/vertex-alone-measure`;
`TMP_NOROUTE` restores main's route in the same binary.

Two faces that share a vertex and no edge, and touch or overlap within
the band anywhere on them, are not injective there. The touch need not
be beside what they share: every pair of their cells that distance has
not cleared is routed, wherever it lies. The measured witnesses below
are pinches between two shared vertices. The PR's first review lane
(`embedchart/vertex-alone-review-a` `cbe8dce490`) built a fan with one
shared vertex whose faces touch 3.5 units from it. It moved from
`Crosses(Coincidence)` to `Budget` at about 15 s, against 0.09 s. Before the route, distance found a station pair on the line and
answered `Crosses(Coincidence)`. Routed, the pair is the certificate's.
No separator parts it, so it is split along the line until the pair
budget is spent, and the body is refused `Budget { Pairs { 65536 } }`.

| witness | asks moved | before | now |
|---|---|---|---|
| `sweep::all a_cylinder_through_a_hole_tangent_to_its_wall::*` (3 tests) | 42 of 677 | `Crosses(Coincidence)`: the plate less the cylinder pinching along the ruling through `(0.3, 0)`, the stations a distance of about `2e-16` apart (the cylinder row the sibling row calls honest) | `Budget { Pairs }` on the same face pairs |
| `topo boolean::holdings_rows::every_brick_booleans_face_holds_only_member_faces_on_its_plane` | 2 of 1779 (the topo lib) | `Crosses(Coincidence)` at `(1.5, 0, 0.5)`, on the segment between the shared vertices `(1, 0, 0.5)` and `(2, 0, 0.5)`, distance `0` (`9v21` × `17v1`, `8v9` × `20v1`) | `Budget { Pairs }` |
| `sweep::all a_slit_tip_on_a_curved_face_reads_its_full_turn::the_keel_at_the_tip_keeps_no_tie_and_refuses_nothing_there` (the 12-face keel solid) | 1 | `Crosses(Coincidence)` across the slit, `7v5` × `16v1`, `2e-15` | `Budget { Pairs }`; the row asserts only no `SecondOrder` refusal, so it passes |

The cost is time as well as the answer. On the hosted runner the keel
row went from 0.2 s to 36.9 s alone, and it moved to the slow set (PR
9557). The three cylinder tests ran
in 12 s through the door before the route, and in 2715 s after it,
with two threads.

The question is asked in production too, at the shell's cavity gate
(`crates/topo/src/shell.rs:4657`, `cavity_embedded`, at `Interval`, at
65,536 pairs per solid). There a pinched cavity moves from
`ShellError::CavityCrosses` to `CavityUncertified { Budget }`, at about
100 times the time. That was measured by the PR's second review lane, on
`embedchart/vertex-alone-review-B` `39bec78f0b`.

## Why a refusal, and why not this one

The ratified reading refuses these touches. A part of either face's
boundary off what they share must be more than the band from the other
face (`docs/DESIGN.md:1036`–`1038`), and an edge that meets what they
share and never leaves the band refuses (`:1040`–`1044`). A reading
inside the band refuses, naming the part, the face and the gap
(`:1060`). Between cells
of the two faces, distance only clears (`:1063`–`1064`). So `Crosses`
was reached by a reading DESIGN does not make, and a refusal is owed.
But the refusal is owed typed, naming the part, the face and the gap,
not as a spent pair budget.

## What a fix needs

These are candidates, not weighed.

- DESIGN's "rest of an edge" reading, for faces that share a vertex
  alone, which would name the edge or part that never leaves the band.
- Or a typed refusal where a routed vertex-alone pair splits along a
  line of the other face, within the band at every depth: the shape of
  `two-rims-tangent-at-a-vertex-alone-are-split-to-the-depth-floor-not-refused-second-order`,
  merged below.
  This one needs no design choice: a routed pair of faces that share a
  vertex alone that stays within the band along a line of the other
  face at every depth refuses typed, naming the faces and the vertex,
  before the pair budget is spent.

## 2026-12-19: the fin crown's poked sweep went past the nightly's 30-minute cap (GREEN lane C)

`topo::all the_fin_crown_winds_as_a_solid::every_poked_crowns_crossing_faces_are_never_read_embedded` (slow set) timed out at 1800 s on both eps legs of nightly run 50448586029 (main `819bd42a26`); it ran in 16 to 36 s on every nightly through 12-16. Bisected by hosted probes (`probe.yml`, topo, default ε, slow set): 16.5 s on `065417abc3`, 18 to 25 s on the merges of #9477, #9472, #9507 and #9523 (`344945d175`), and slow from #9557's merge (`21edc16c10`) on. On main `289bf39827` it passes, in 3367 s; the row's verdicts are unchanged, only its cost. Between #9523 and #9557 main holds only #9524, which touches no kernel code.

Measured locally on main `289bf39827` (test profile at opt-level 1), each crown and pose takes 48 to 73 s, where the whole row took about 20 s before: the fin crowns with their bottoms 0.2 to 0.003 off the slit, at rest and turned, are the first nine read. The row asks 100 crowns at two poses each, every crossing pair alone and each body whole, at the gate's budgets. So this row is the cost this row names, on a test that gates the nightly; it is held on GREEN's shared row `work/green/main-red-nine-nightly-rows-no-row-holds-at-819bd42a26.md` until this is fixed or GREEN's orchestrator rules on it.

## 2026-12-23: the fin crown's row again (EMBED orchestrator)

`every_poked_crowns_crossing_faces_are_never_read_embedded` passes in 4,908 s on main `cf43dad81f` and in 4,925 s with PR 9857's search merged in (one loaded box, opt level 1, run beside other work, so no figure to compare with the ones above). `.config/nextest.toml` listed it at 20 s until PR 10399, which lists it at 4,908 s. PR 9857 ends the crossing proof's search over a family of bodies; it does not touch what this row spends.

**Slower on 2026-12-25.** The same row was still running after 2 h 31 min at
`25653778f81`, with no verdict, on a loaded box. Crown 0 took 228 s at rest and
205 s turned at `eceb1b21f0e`, 214 s and 208 s at `25653778f81`; crown 84 took
96 s and 113 s at rest. So PR 10905, which is between the two, did not do it:
the pairs asked are equal, and none reads `Embedded`. How much of the rise over
48 to 73 s is the box is not separated, and no merge is named.

## 2026-12-23: the slanted rims row spends the pair budget at ε 1e-6 (GREEN lane C)

`sweep::all sheets_part_on_slanted_rims::no_body_at_the_crossing_rims_is_told_it_crosses` (slow set, added by #9557) stops at ε 1e-6 on nightly run 51255719130 (main `d35fffba5b`), the first night whose 1e-6 leg reached it:

    tilts (0, 0.3) A∪B: Refused(Budget { stop: Pairs { max_cell_pairs: 65536 }, a: FaceKey(5v1), b: FaceKey(8v7) })

where the row wants the refusal at the shared vertex (`Uncertified`, `Departure`). The two faces share the rods' crossing alone, so this is this row's cost class on its own witness. It passes at the default ε and at 1e-12. It is pinned at this stop at 1e-6 (GREEN), so it goes red the day the pair refuses at the vertex there or stops otherwise.

**That pair is certified** once a corner of a rim's arc and a flat rim is read from the arc at its tie (`embedgate/rim-corner-at-a-tie`), and the row's pin at 1e-6 is on the next stop, the same cost class where both rims are slanted:

    tilts (0.2, 0.5) A∪B: Refused(Budget { stop: Pairs { max_cell_pairs: 65536 }, a: FaceKey(5v1), b: FaceKey(8v7) })

Read whole at 1e-6 (2026-12-28), five of the six other `A ∪ B` stop so, and (0.45, 0.5) refuses `Departure`. No `B ∖ A` does: since PR 11495 each refuses at the vertex at once, as a `TangentContact` against the side tier 3 kept.

## Merged from `two-rims-tangent-at-a-vertex-alone-are-split-to-the-depth-floor-not-refused-second-order` (2026-12-24)

**The typed refusal beside the vertex.** Two walls whose rims are tangent at
the one vertex they share have tangent cones that share the rims' tangent
line, so no plane through the vertex parts them at first order, and every
cell that holds the vertex reads the same. Should such a pair refuse at the
root, as the second-order arm, instead of being split to the depth floor and
refused `Departure`? A separator that vanishes on both rims exists only where
the two circles are one plane or one sphere as stored, so no reading of that
kind holds in every pose.

**The witness that is left**: `sweep::all
sheets_part_on_slanted_rims::rims_crossing_on_tangent_walls_build_every_op`.
Since PR 9557 its `A ∪ B` and its `B − A` each refuse `Uncertified { Vertex,
Departure }` at all 9 tilts, but for `A ∪ B` at the three of them where `A` is cut
flat, which `embedgate/rim-corner-at-a-tie` certifies. (From PR 11495 to PR 12044 the
`B − A` refused there as a `TangentContact`, `AgainstTheParting`, a bend read off the wrong
line.) The pairs are the two tangent walls (the inner
rod's and the outer's) and a cap against the other rod's wall, all tangent at
the vertex to second order. The cylinder tests and
`a_boss_over_two_holes_tangent_outside_with_no_vertex_at_either_touch`, the
first witnesses, stopped refusing `Departure` by 2026-12-17.

## 2027-01-01: the fin crown's row timed out at the default ε again (GREEN lane B)

`every_poked_crowns_crossing_faces_are_never_read_embedded` ran out of the 1,800 s at the default ε in the 1-1 nightly (run 53094285099, main `47484b3620`), as it did on 12-29 and 12-30; it passed on 12-31, so the 1-1 nightly's list counted it new. At the least ε it passed in 1,287 s on 1-1 (919 s on 12-30, 1,616 s on 12-29), and at 1e-6 it stands down. No answer changed: every run that finished read no crossing pair `Embedded`, which is what the row asks. So it is this row's cost near the nightly's cap, held here as a timeout, and it goes in and out of the nightly's list from night to night until the pair refuses typed or the sweep is cheaper. Not bisected again: the nightly's attribution put the 1-1 run's range at `aa5957bb76..47484b3620` only because 12-31's run finished under the cap.
