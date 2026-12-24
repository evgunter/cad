---
id: a-face-with-no-chart-is-split-to-the-depth-floor-beside-a-local-partner
kind: issue
title: A face that presents Structural in every cell (no pcurve row, so no chart) is still split to the depth floor where its partner is Local, and the pair refuses Uncertified Departure after thousands of cells
status: closed
opened: 2026-11-30
closed: 2026-12-24
priority: P2
cost: C
---

## Finding

Found by EMBED's lane `embed/clip-vertex` (2026-11-30) on the landing
tip `c4b7aaf991` (main `2f92f7ad7b`), where a test fixture asked
injectivity of a body with no pcurve row: `topo::mirror_body` carries
none, by its contract, and the fixture had not completed them.

With no row an edge use reads `iso = None, harmonic = None`,
`face_extent` is `Unknown`, and `present_chart`
(`crates/topo/src/injective.rs`) answers `Err(Unpresented::Structural)`
for a chart face in EVERY cell: nothing a smaller cell holds changes
it. `certify_pair` refuses at once only where both faces are stuck
(`stuck(x, &px) && stuck(y, &py)`); where the partner is `Local` it
splits, and the walk goes to the depth floor.

**Measured** (a half rod united with a block, mirrored across a generic
plane, `f64`, no rows): the wall `4v1` against the block face `3v3`,
root cell `Err(Structural) || Err(Local)`; the pair ends
`Uncertified { Vertex(12v1), Departure }` after 167 cells and 174
splits; the whole body after 14,270 cells and 23,473 splits (the merge
lane's count, the same on bare main). The mirrored near-full ring's
pair `3v1 × 4v1`, `Interval`: 1,222 cells, 1,286 splits, 1,178 of them
`Err(Structural) || Err(Local)`.

## What it costs

A slow refusal with a misleading name: "the pair's departure is not
certified at a vertex", after thousands of cells, for a body whose
defect is "this face has no rows". No wrong verdict.

**Already answered at the door callers use**: tier 3 names it at once.
`topo::validate_geometric` on the same rowless body returns
`Pcurve { finding: Unminted { face: 4v1 } }` as its first finding, so
once the injectivity question reads tier 3's verdict first (PR 7666) it
refuses `NotValid` with that finding before the walk. What is left is
the bare walk, asked of a body tier 3 has not seen.

## What is needed

A pair one of whose faces is `Structural` refused at the first cell,
whatever the partner presents, with the refusal naming the face that
has no reading; or the walk reading "this face has no row" once, before
any cell. Not a change to what `Structural` means.

## Valid or in band

Not valid: a body with no pcurve rows is unfinished. The cost is in how
the refusal is reached.

## Evidence

No row pins the slow walk. The fixture that produced it now completes
the image's rows and asserts it holds some
(`mirrored_across` in
`crates/sweep/tests/self_intersection_proves_injectivity.rs`).


## 2026-12-01: the exact rule is now expressible, and was not taken (`embed/stuck-typing`)

`Unpresented::Structural` now carries where the part is stuck
(`Stuck`: vertices, an edge, the whole face), and `departure` refuses a
pair without a split only where both parts are stuck at a common point
(`stuck_together`). A rowless chart face answers `Stuck::Face`, so
against a partner that is also stuck it refuses at once; against a
`Local` partner it still splits, as this row describes. This row is not
answered.

The locus makes the exact extension statable: a part stuck at a point
`p` the partner's cell holds, where the stuck part's own carrier arm is
unavailable to the pair, can be certified by no arm at any depth, so
the pair could be refused there whatever the partner presents. It was
not taken, for two reasons measured in the code:

- `creased`, which opens the carrier arm, is read over the PARENT
  pair's near edges, not over the edges at `p`: a sub-pair near fewer
  edges may be creased where its parent is not;
- a rowless face on an analytic carrier still has that carrier
  (`implicit_of`), and it may sign a presented partner. A rowless
  cylinder against a presented plane is such a pair.

So "refuse when one part is stuck whole" would newly refuse pairs the
carrier arm certifies today; the rule needs the arm's availability
decided at `p`, which is its own piece of work.

**Six census solids that reach this walk since PR 7974** (the cone
census of `embed/stuck-typing`, `f64`, default ε): four of
`reach_cone_split::steep_frusta_in_a_generic_pose_split_at_a_shallow_tilt`
(the cut plane stuck at a vertex where two circle arcs meet, the cone
`Local` at every depth; 929 to 5,939 splits to `Uncertified
{ Departure }`) and two of
`reach_cone_split::an_upright_cone_splits_at_every_pose_through_its_apex_faces`
(the plane a curve read past the shared cell, the cone `Local`). On the
base each was refused after one split, the cone being typed stuck too,
at a vertex a split parts it from. At ε = 1e-12 the same walk is what
the base cut's `Interval` twin makes in six legs (the wall stuck along
the shared section edge against the cut cap presented; 13,536 to 34,096
splits).

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

CHANGED: the census witnesses no longer reach the walk. Through the
census door of `embedchart/run-junction-measure-final` `a9195069a8` (clearance.rs and validate.rs only), dev opt-level 1, on `embedchart/p2-triage-measure`, `f64`:
`reach_cone_split::steep_frusta_in_a_generic_pose_split_at_a_shallow_tilt`
is 28 E / 0 R (the row had 4 solids refused `Uncertified { Departure }`),
and `reach_cone_split::an_upright_cone_splits_at_every_pose_through_its_apex_faces`
is 594 E / 0 R (the row had 2). The rowless bare walk the finding is about
has no fixture, so it was not re-measured.

## Closed (2026-12-24, tracker clean-up): moot

The door takes a body that tier 3 has passed (`topo::clearance::embedded` in `crates/topo/src/clearance.rs` takes `Geometric`), and tier 3 refuses a face whose edge has no pcurve row, so the walk this row describes is not reached through it. The bodies it named stopped refusing by the 2026-12-17 re-measure above.
