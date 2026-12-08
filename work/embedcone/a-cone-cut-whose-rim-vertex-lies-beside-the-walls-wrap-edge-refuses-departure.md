---
id: a-cone-cut-whose-rim-vertex-lies-beside-the-walls-wrap-edge-refuses-departure
kind: issue
title: A cone cut whose rim vertex lies beside the wall's wrap edge refuses departure
status: closed
opened: 2026-11-30
priority: P1
cost: M
closed: 2026-12-06
refs: [8075, 8152]
---



## Finding

From `embed/cone-image` (2026-11-30), on the landing branch at
`711248214a` with that unit merged; the refused pair read off the body,
the cause not traced.

**The body.** The frustum `(0,0) (1.9,0) (0.47,0.11) (0,0.11)` revolved
a full turn about `y`, split by the plane through `(0, 0.052, 0)` whose
normal is `y` tilted 0.031 toward the horizontal direction at azimuth
`psi`, the side above kept (`BASE_CUT_BESIDE_THE_WRAP` in
`crates/sweep/tests/self_intersection_proves_injectivity.rs`). The
plane leaves through the base, so the kept side is the wall, the top
cap, the cut cap and a piece of the base, and the section is one arc
that ends on the base rim at azimuths `psi ± 0.489`. The wall is one
band, and its wrap edge ends on the kept rim between them.

**What it reads.** With `psi` at -0.3, 0, 0.1, 0.2 and 0.3 the body is
`Embedded` at `f64`. At 0.4 and 0.45, where one of the section's rim
vertices is 0.089 and 0.039 of a radian from the wrap edge's, it
refuses `Uncertified { Departure }` on the wall against the base piece,
across the rim arc that runs from that section vertex to the wrap
edge's vertex; at 0.4 the same in every pose (as built, turned, a
hundred units out, mirrored) and at `Interval`. The dyadic twin
`(2.0, 0.5, 0.1)` cut at `(0.05, 0.03, psi)`, its rim vertices at
`psi ± 0.586`, is `Embedded` through 0.45 (0.136 of a radian off).

Past the rim vertex (`psi` 0.6, 1.0, 2.0, 3.0 on either shape) the wrap
edge crosses the section instead, which is then two arcs, and the
refusal is the other row's
(`a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading`).

The body is valid; nothing wrong is answered. Without the cone's line
corner every one of these refuses, so nothing held that now refuses.

## Pin

`self_intersection_proves_injectivity::a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim`
pins the cut at 0.4 refusing in every pose at both scalars, one section
arc asserted; the leg moves when this is read.

## Since `embedchart/both-shared` (PR 8129, 2026-12-03)

Traced on that branch: the wrap edge's vertex on the kept rim cuts the rim in
two arcs, both shared by the wall and the base piece, one circle. The base
reads that corner as the circle on through the vertex (`Corner::both`,
`Reading::Conic`, no `past`), the wall reads it by nothing, and the wall's
carrier signs the base. `BASE_CUT_BESIDE_THE_WRAP` (`psi` 0.4) is
`Embedded` in every pose at `f64` and at `Interval`, at the default `ε`, at
`1e-6` and at `1e-12` (its turned and mirrored twins do not build there), and
`a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim`
now pins it there. The same reading turns the `1e-12` `Interval` legs of
`BASE_CUT_NEAR_FLAT_OFF_GRID` (out) and `BASE_CUT_UPRIGHT_OFF_GRID` (as
built). `psi` 0.45 was not asked; this row closes when it is.

## Read since past-corner (2026-12-03, `embedchart/nodes-union-repin`)

Read by EMBEDCORNER's PR 8075 (`embedcorner/past-corner`), soundly,
and re-pinned `Embedded` (PR 8152). The row reads ready to close;
its status is EMBEDCONE's. It came to light as a main red: the row
read `Embedded` at `BASE_CUT_BESIDE_THE_WRAP, AsBuilt` against its pin.

- **Mutant.** With the walk off, the re-pinned row refuses again.
- **What moved.** At `psi` 0.4 all eight legs (four poses, both
  scalars) read `Embedded`, and so do all eight at 0.45. With the
  ellipse piece walk off (`TMP_NOWALK`, measurement only) every leg
  refuses as this row says, at wall `3v1` × base `6v1` across the rim
  arc `1v3`.
- **The reading.** The pair has two near-arm decisions as built at
  `f64`: depth 5, wall `u ∈ [2.749, π]`, `v ∈ [−1.906, −1.189]`, and
  depth 15. Each went from `Split { Departure, Edge(1v3) }` to
  `Certified` by separator 1 (`departure`'s carrier arm). The wall cell
  holds the wrap edge's rim vertex `(1.9, 0, 0)`, at azimuths
  `[0, 0.39]` and `r ∈ [1.19, 1.9]`. The section arc `6v5` leaves the
  vertex beside it (azimuth −0.089) the long way round, so it never
  enters the cell. Only the cover of its sector held the cell, and
  `arc_distance_floor`'s piece walk now clears it. Without the arc the
  wall is presented by its chart's lines, and the base's carrier `y = 0`
  signs it, zero only on the rim. The mirrored `Interval` leg moves the
  same way (three pairs).
- **Oracle.** The wall's height is `(1.9 − r)/13 > 0` off the rim
  (sampled ratio exactly `1/13`), so wall and base meet on the shared
  rim arcs alone. The three cells this leg places `Outside` lie off
  their faces by at least `4.9e-3`.
- **Pin.** `a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim`
  holds the cut `Embedded` beside the other four, its `Interval` legs at
  `1e-12` read `[Embedded, Unbuilt, Embedded, Unbuilt]`. At `1e-12`
  the cut at 0.45 (not pinned) refuses `Departure` on another pair, base
  `6v1` × cut cap `7v3` across the chord `11v1`, in the far pose at
  `Interval`. That is the ground of
  `work/pcert/an-interval-base-cut-of-a-cone-does-not-build-at-1e-12.md`.

Evidence: `embedchart/nodes-union-repin-measure`, `measure/nodes-union/`.

## Closed (2026-12-06, EMBEDCONE orchestrator)

Answered on main. Both conditions the rows above set are met: `psi`
0.4 is pinned `Embedded` in every pose at both scalars by
`a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim`
(PR 8152), and `psi` 0.45 was asked there and reads `Embedded` on all
eight legs, its exit traced sound (PR 8075's ellipse piece walk; the
mutant with the walk off refuses as this row said). The one refusal
left beside it, the 0.45 cut at `1e-12` and `Interval` on the base
against the cut cap, is `work/pcert/an-interval-base-cut-of-a-cone-does-not-build-at-1e-12.md`'s.
