---
id: main-red-the-fan-mev-plane-x-nurbs-row-misses-a-tied-vertex-finding-at-the-default-eps
kind: issue
title: Main red at 1c22b9c7ec, default ε: the fan-mev plane × NURBS row reads one TiedVertexUnread where it pins two
status: closed
opened: 2026-12-05
closed: 2026-12-14
priority: P2
cost: E
pr: 9264
---


Found by PR 7262 (`oneround/turn-lever`): its hosted `test (kernel)`
(run 47440370502, on GitHub's merge into main `057f3b2f6c`) was red on
this row, and it is red the same way on a clean build of main's tip.

## Measured

On main `1c22b9c7ec`, `cargo nextest run --profile ci
--ignore-default-filter -p topo` with `CAD_TOLERANCE_EPS` unset (the
default ε), `CARGO_INCREMENTAL=0`:
`euler::tests::a_fan_mev_rebases_the_plane_x_nurbs_class_through_the_policy_lane_and_mev_null_splits_it`
fails at `crates/topo/src/euler.rs:5942`, `assertion left == right`:

- left (got): `ScaffoldAtRest(1v1)`, `ScaffoldAtRest(3v1)`,
  `PlanarBoundaryResidual(2v1, 3v1)`, `Pcurve { Unminted { face: 1v1 } }`,
  `TiedVertexUnread { vertex: 2v1, edges: [1v1, 2v1], cause: HigherOrder }`;
- right (pinned): the same, with a further
  `TiedVertexUnread { vertex: 1v1, edges: [1v1, 2v1], cause: HigherOrder }`
  ahead of the one for `2v1`.

At `CAD_TOLERANCE_EPS=1e-12` on the same tree the row passes.

`work/pcert/main-red-a-fan-mev-plane-x-nurbs-row-escalates-its-general-lane-at-1e-12`
holds this row's red at 1e-12 and says it passes at the default ε; this
red is the other way round, so that row does not hold it. No cause is
measured here: which commit dropped the `1v1` finding, and whether the
pin or the reading is the one to move, are open.

## Done when

The row is green at the default ε on main, with the change that moves
the pin or the reading named.

- 2026-12-10 — (TOPO op-lineage lane, PR 8925) **Still red, and the printed cause is now `CurveAlike`.** On PR 8925's hosted `slow set` (head `6e8c7be50c`, the run that selected this row because the diff edits `euler.rs`) the row fails as measured above, with the same `1v1` finding missing. Both the got and the pinned findings now print `cause: CurveAlike`, not `HigherOrder`. The reviewers of PR 8925 report the same on main's own tree, so the change of cause is main's, not that PR's.

## Seen again, 2026-12-13

PR 9108 (`boxfinish/bare-fields`, head `beaefdc8ff`, main merged in): its `slow set` job (run 49064266786) ran this row because the diff edits `euler.rs`, and it failed the same way. One `TiedVertexUnread` (vertex `2v1`) where the row pins two (`1v1` and `2v1`). The cause now reads `CurveAlike` on both sides, not `HigherOrder`.

## Closed (2026-12-14)

Measured by EMBEDSMOOTH's spline-jet lane (PR 9264). The pin is the pillow's own tier-3 reading, and one of its two ties is one the split takes apart. In the pillow, edges `1v1` and `2v1` meet at vertex `1v1` (`edges_of_vertex(1v1) = [1v1, 2v1]`), the tie read there. `mev_null` moves the M7-8 edge `2v1` onto the new vertex `3v1`, so in the split body vertex `1v1` joins `3v1` and `1v1`, and `3v1` joins `3v1` and `2v1`: the pair `[1v1, 2v1]` meets at `1v1` no more, and no tie is read at either vertex. The reading is right and the pin is wrong. The row drops the pillow's tie at the M7-8 edge's old start from what it expects, and passes at the default ε, 1e-6 and 1e-12 on that branch. Not measured: why the row was once green, that is, which commit made the pillow read its `1v1` tie or stopped the split body reading one.

