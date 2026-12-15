---
id: a-thin-torus-less-a-box-folds-past-its-rim-chord
kind: issue
title: a thin torus less a box refuses FoldedTriangle at N = 8: a lattice point past a rim chord, and the fold cure walks onto the rim
status: closed
opened: 2026-12-08
priority: P2
cost: H
refs: [8761, 9335, 9351]
branch: tesslane/one-division
pr: 9351
closed: 2026-12-15
---


Found by the pieces-a-turn traces (`how-few-pieces-a-turn-the-angular-cap-can-allow`, "Traces", 6). A valid body refuses at today's N = 8: a defect reachable now.

## The body

The circle ((1, −r), (1, r)) of bulge 1 revolved a full turn about `y` (a torus of major radius 1, tube r; `join::tests::revolved`), less `sweep::test_support::brick` over x ∈ (c, 2), y ∈ (−2, 2), z ∈ (−2, 2) (`topo::boolean::subtract`, both operands `finished`). `join::tests::less_box` is c = 0.5.

## What it answers

Measured on main `ecb3bc6ad` (N = 8, default ε, debug), `crate::tessellate`, a scratch test not committed, δ 1e9 and δ 1 alike:

| r | c that refuse `FoldedTriangle` (face 5v1, the inner half) | c that mesh |
|---|---|---|
| 0.1 | 0.55, 0.8, 0.85 | −0.6, −0.3, 0 to 0.45, 0.6 to 0.75 |
| 0.05 | 0.85 | the rest of that list |
| 0.02 | none | all of that list |

At c = 0.5, every r from 0.25 down to 0.05 meshes with no fold round. c = 0.9 panics in the scratch test's `unwrap` of the boolean or its body (not read further); at c = 0.95, r = 0.1 refuses on face 1v7 (not traced).

Traced at r = 0.1, c = 0.85: the chart arm's fold cure (`TrimmedFace::attempt`) runs 18 rounds and adds 216 points. The 19th attempt meets `UnresolvedWinding`, which `trimmed::mid_cure` renames `FoldedTriangle`. Each round's points land nearer the rims v = π/2 and 3π/2; by round 18 they are within about 1e-8 of them. At N = 5 the same face of r = 0.25, c = 0.5 does this in 31 rounds (`join::tests::every_lane_reads_the_pieces_of_its_split`, red there).

A finer sweep on main `c8db2d2be` (the `sweep` test's `torus` helper, δ 1e9, c from 0.30 to 0.70 in steps of 0.02): r = 0.1 refuses at c = 0.54, 0.56, 0.58 (18 rounds and 108 points each), r = 0.05 at 0.58 (18 rounds, 248 points), and every other cell meshes with no round. At c = 0.56 a lattice node sits at u = −180°, under the middle of a 49.6° rim chord, at v 135° and 225°.

## Why (computed from the traced chart points)

On the inner half (v from π/2 to 3π/2), a triangle with a side on a rim chord of chart width w and its third corner at radius ρ, φ in azimuth from the chord's middle, is wound against the face exactly when **ρ·cos φ > R·cos(w/2)**: its third corner lies past the chord's line, seen down the axis. That test agreed with the fold read on every rim triangle of every traced cell: N = 5, r 0.25: 6 of 6 (2 fold); N = 8, r 0.25, 0.1, 0.05 at c 0.5: 10 of 10 each (none fold); N = 8, r 0.1 at c 0.85: 12 of 12 (all fold). At c = 0.85 the first fold has w 49.4°, φ 1.7°, third corner at v 225°: 0.929·cos 1.7° = 0.929 > cos 24.7° = 0.909. At c = 0.5 the third corners sit about 23° off the chords' middles and none crosses, though ρ > R·cos(w/2) for every one. So whether a body folds turns on where the lattice's columns fall against the rim's chord points. The cure's point lands inside the folded triangle, nearer the rim, and folds again.

The outer half (v from −π/2 to π/2) never folds this way: its rim-chord triangles all have ρ·cos φ > R·cos(w/2), and that is its correct side.

## Not the same as

- `a-shallow-frustum-walks-into-a-fold`: the same geometry (a point past a rim's chord), but on the walk, which refuses with no cure. Here the chart arm's cure does not converge.
- `a-thin-torus-less-a-corner-brick-refuses-folded-at-a-coarse-delta`: that row's body (R 10, r 0.5, its corner brick, built here with `join::tests::revolved`) meshed on this tree at δ 30, 3 and 1 with no fold round. That is not a reproduction of that row's branch, so whether it is this class is open.

## Weighed (2026-12-08): the cure, design fork 11, `[ev]` PR 8761

Two designers weighed this row and `a-shallow-frustum-walks-into-a-fold` together over fifteen rounds and agree (`docs/DESIGN-FORK-LOG.md`, row 8761). The answer first agreed after six rounds was reopened by the lane's measurements (7e, 7g, 7h) and three of its sentences changed; the one agreed after eleven had its reason for the chord pass changed by the lane's count (7i); what follows is the final one. The mesh draws a rim as chords; the sliver between a chord and its arc, the chord's *lens*, is inside the face's chart and outside the mesh's boundary, and nothing in the mesher represents it. The cure adds to two ratified `[mesh.sizing]` bullets, so it waits on Ev (`design: true` until PR 8761 is answered):

- **The chord pass** (this is the frustum's cure). On a plane, cylinder or cone face, a boundary point in the lens of a chord of the same face (read in space: the triangle of the chord and the point is wound against the face by the one fold read; the nearest point of the chord's own arc, its foot, is strictly inside the arc, with the point on the face's side of the arc there) gives that chord a point at such a foot, until none stands in a lens; every face is read against the same chords and the cuts of a round are applied together. The reason, as signed: on a plane such a point means the chorded boundary crosses itself or its loops no longer nest as the face's do, so no triangulation of it is the face's; on a cylinder or cone the chord leaves the surface, and its triangle with the point is wound against the face even where the unrolled boundary does not cross (the frustum at height 0.0231 refuses with a strict fold, and its unrolled chords cross only below 0.0228). That the rule names these three surfaces is a measurement, said as one in the text and held by no row yet. "Past a chord with its foot inside" was not enough: read on the straight chord it fires across a plain cylinder at an odd chord count, and read on the whole curve it fires on a dovetail slot's corner (both computed by a designer, not run).
- **The lattice node** (this is the torus's cure). A lattice node that a fold joins to two boundary points is taken out for good and the face triangulated again; no point is added. Only a lattice node: a point the fold cure or the δ correction added comes back when taken out, and the two cycle (7h: 21 of 48 pole cells regress).
- **Every other fold keeps the centre cure and its refusal**, a fold of boundary points alone included (7h: 70 of 102 folds on the faces that take rounds today are of that kind, and the cure mends them). The at-once refusal of such a fold is withdrawn.

Measured (7i, the lane, no cut built, the test read in space; tables in `how-few-pieces-a-turn-the-angular-cap-can-allow` and PR 8761's body): over `mesh`'s ci set at eight pieces a turn (7,418 faces) and at five (7,288) the test fires on four boundary points, all on the thin D prism a ci row holds to a refusal, and on no plane, cylinder or cone face that meshes right; on the added bodies it fires on the frustum, the flat ring, the filled hole and a disc less a rod tangent inside its rim (exact ties), and not on a plain cylinder, a plate with a round hole, or a dovetail plate, plain or crowned (where the nearest-point test alone does fire). With the chords cut by hand where it names, the flat ring and the filled hole mesh clean. On torus faces, counted at five, it fires 1,369 times, nearly all on right meshes. Not read: the slow set, `sweep`, sphere faces, ci torus faces at eight. Not waiting on Ev, by both designers: the typed refusal of `a-hole-inside-an-outer-chords-lens-is-filled-and-nothing-refuses` (PR 8771), which the chord-pass rule then mends.

Left to the unit by both designers: the foot found by the arc's parameter and clamped to the arc, an end counting as an end exactly, and a tie between two feet; a row that pins the bodies the test must not fire on (the dovetails, a notched pipe, a plain cylinder, a plate with a hole), which is the row "held by no row" would then name; what becomes of `split_rulings::a_thin_d_prism_split_on_every_line_edge_refuses_as_its_split_caps_do`, the one ci body the test fires on; a cylinder and a cone face with a small hole in a chord's lens, and a steep oblique cut, counted before building; the slow set and `sweep` under the test; curved edges that are not conics; the budgets of the removal rounds and of the cut pass, and the cut pass's typed refusal; whether a correction tries its other free side once a point is barred; how a foot within rounding of a chord's end is decided (an aligned rim must not be cut by a rounding). To measure before building: the cuts made over the suites (none expected on a body that meshes today); the removal on the 12 faces that take fold rounds and on the 72-cell pole map; corrections left refused by a barred point; the cut pass on a planar face with two arcs bowing into it and at a tangent corner. Docs that change with the code: `FoldedTriangle`'s doc and Display text ("a finer δ may clear it" is untrue of the frustum), `trimmed.rs`'s census comment, "gets a point inside it" and "indices only grow", `chords.rs`'s "a pure function of", and `planar.rs`'s comment calling a crossing constraint "corrupt input geometry", which a valid ring reaches (trace 7a).

Not in the signed text, a designer's note with no witness body: the sphere may belong beside the three surfaces (computed on one meridian only).

## Measured against the weighed cure (2026-12-08, trace 7e): a chord is too narrow a word

A local hack in the chart arm that takes out a lattice node instead of adding the centre, on the traced cell (tube 0.1, box at 0.85, N = 8), in two variants (`how-few-pieces-a-turn-the-angular-cap-can-allow`, "Traces", 7e):

- **Taking out only a node whose folded triangle has a constrained boundary chord as its side** (the rule as PR 8761 first worded it): round 1 takes out the 12 nodes of the rows beside the rims; four folds remain, each joining a middle-row node to a rim point and a section-curve point that share no constraint; the centre cure's points for those fold on rim chords and are taken out in turn, and the two alternate until the rounds end. No mesh.
- **Taking out the node of any folded triangle with exactly two boundary corners**: meshes closed and outward-wound at δ 1e9 and 1, 14 nodes out in two rounds, no centre cure.
- The N = 5 face (tube 0.25, box at 0.5) meshes under both, one round, 2 nodes.

Both designers have this and are asked what the rule should say; PR 8761's body carries a hold on its first addition until they answer.

## The wider rule over the faces that fold today (2026-12-08, trace 7h): it has to name lattice nodes

The same hack over the 48 meshed cells of the pole-circle map and `mesh`'s ci set (N = 8, debug; `how-few-pieces-a-turn-the-angular-cap-can-allow`, "Traces", 7h), in two spellings:

- **Taking out only the face's own lattice nodes**, never a point the centre cure or the δ correction added: no outcome changes. The map's 48 cells end as on main (39 mesh, 9 refuse `FoldedTriangle`), with nodes taken out in 21 of the cells that mesh in both; the ci set is 495 of 495. The two thin-torus cells of 7e took out lattice nodes only (read from the order of rounds, not re-run).
- **Taking out any point of the lane's**, cure and correction points included: 21 of the 48 cells change (meshes become `CertificateExceeded` or `FoldedTriangle`), and `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice` goes red. The points taken out come back, and the two cycle.
- **Folds of boundary points alone are common and the centre cure mends them today.** Over the 12 face meshings that take fold rounds on main, the folds count 70 of boundary points alone, 8 with one lattice-or-added corner (all on cure-added points), 20 with two and 4 with three; 6 of the 12 faces have boundary-only folds and mesh. A rule that refuses a boundary-only fold at once would refuse faces that mesh today.

Both designers are sent this; the answer on `[ev]` PR 8761 changes with it.

## Ev's answer (PR 8761, 2026-12-14)

Ev asked for a picture on 2026-12-08 and, with it posted, answered: "thanks, those are super useful! this plan sounds good." So both additions to `[mesh.sizing]` stand as the diff has them, and this row builds the second: a lattice node that a fold joins to two boundary points is taken out for good (branch `tesslane/lattice-node-out`, stacked on the branch that carries the README text). It is P2 and is built in this sitting all the same: its sentence of the README lands in one PR with the chord pass's, and the README does not say what the code does not do.
- 2026-12-15 — (TESSLANE orchestrator) The lattice-node removal signed on PR 8761, built as signed, meshes 2 of the 8 cells this row lists. `[ev]` PR 9335 puts one division of the turn for a face's rims and its lattice to Ev in its place, with the removal struck. What was measured, and what the unit building the division owes, is the entry headed "Fork 12" in `log.md`.

2026-12-15 — **Dispatched as the one division.** Ev approved both decisions of `[ev]` PR 9335 ("this sounds good", and on striking the removal "yes, of course"), with a question on the two merge constants answered on that PR. The unit builds the division on `tesslane/one-division`, cut from PR 9335's branch with the chord's-lens cut (PR 9312) merged in; PR 9308, the removal as signed, is not merged. A fresh implementer on Opus 5.5, because the probe's implementer was at the edge of its context; the probe branch and the fork's problem branch are its record. **Tier: dual review.** The rule decides how every lattice face with a rim is divided, it was reopened by measurement three times after it was first agreed, and a missed defect is a wrong or refused mesh on bodies that mesh today.

## Closed

Closed 2026-12-15 by the one division of the turn (PR 9351, landing through PR 9335; `crates/mesh/src/division.rs`). The cure is not the one weighed above: fork 12 replaced the lattice-node removal with one division of the turn for a run's rims and lattices, Ev approved it on PR 9335 and struck the removal. The body of this row meshes at every cut the reviews and the unit built; the 100 control runs go from 28 meshing to 100.

What it leaves, each its own row:

- `a-rim-a-spline-face-holds-is-divided-without-that-faces-ask` (a spline face, or a lattice face of another run, that holds a rim's edge).
- `bodies-the-one-divisions-rows-do-not-build`.
- `the-one-divisions-frustum-and-wide-notch-moves-are-untraced`.
- `the-merge-constants-are-picked-inside-brackets-not-derived`.
- `the-clearance-means-keeps-its-line-in-three-cases-not-measured-on-a-thin-face`.
- `a-slanted-cut-of-a-thin-torus-tube-refuses-folded`.
- `the-eps-inventory-reads-a-pub-crate-test-mount-as-a-cut`.
