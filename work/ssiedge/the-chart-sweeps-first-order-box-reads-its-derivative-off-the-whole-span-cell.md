---
id: the-chart-sweeps-first-order-box-reads-its-derivative-off-the-whole-span-cell
kind: issue
title: ssi: the chart sweep's first-order box reads its derivative off the whole span cell, so on a one-span wall it never tightens below the cell
status: closed
opened: 2026-10-02
closed: 2026-12-14
branch: sectarms/enclosure-rect-box
pr: 9281
priority: P2
cost: M
---


Found by the lane on `plane-nurbs-tube-straddles-a-curved-dome-at-coarse-eps`
(branch `ssi/dome-tube`), 2026-10-02.

## What

`NurbsBoxes::deriv_box` (`crates/geom-brep/src/ssi/enclose.rs`) now
cuts each span cell's net to the rectangle before it reads the quotient
rule's hull (`CellNet::cut`, blossoming in certification arithmetic),
and meets that box with the whole cell's. So limb 3's chart tube sees
the wall's derivative over its own window.

The exhaustiveness sweep does not. `sweep_chart_plane`
(`ssi/exhaust.rs`) excludes cells with `NurbsBoxes::rect_box`, and the
seeding subdivision rides on that box. `rect_box` still reads its
`S_u` and `S_v` boxes off every touched cell whole
(`NurbsBoxes::cell_deriv_box`). Take a wall of one span, such as the
3×3 quadratic dome of `plane-nurbs-ssi-does-not-certify-a-curved-dome`.
There that is the whole patch's derivative hull at every cell size, so
the box never gets narrower than `|S_d|_patch · h`, however small the
cell is.

## Why it was not moved with limb 3

These were measured with `rect_box` on the cut box, at the default ε:

- `m5_pr7_ssi::an_unseeded_chart_run_refuses_typed_rather_than_receipting_an_unprovable_domain`
  fails its mode pin `out.seeds > 0`. Its fixture, `hull_slack_wall`,
  misses the plane by 2 mm under a net that crosses the plane by
  50 mm. It exists to keep cells alive down to the seed floor on the
  hull's slack, and the cut box excludes them above that floor. The
  fixture needs a near miss that the cut box still cannot separate.
- At ε 1e-9 the dome's tilt cuts still refuse limb 2 or limb 1, but
  the margins move a little: HullSup 5.07e-9 → 4.98e-9 at d = 1.5 and
  1.13e-8 → 1.19e-8 at d = 2, OnLocus 6.56e-9 → 7.25e-9 at d = 3. The
  sweep hands the marcher different seeds.

So the move changes seeding. That was outside that lane's fence while
`[ev]` PR 3862 rebuilds the plane × NURBS boundary handling.

## Evidence from PR 3862

The flat 1 m bilinear wall with weights `8, ¼, 1, 4`, against the edge
plane `x = 0.3ε` (a `Side` region of the boundary pass), refuses the
200 000-cell budget at ε = 1e-9, 1e-6 and 1e-12. With `cell_deriv_box`
reading `deriv_hull(.., true)` (the cut box) the same row answers the
region at every ε, measured 2026-10-03. `a_walls_weights_move_no_answer`
(`crates/geom-brep/tests/m5_pr7_ssi.rs`) carries the milder net
`2, ½, 1, 4`; add `8, ¼, 1, 4` to it when this lands.

A third sighting, not diagnosed (`ssi/hermite-first`, 2026-10-03):
the 41-column `zigzag_wall` (`m5_pr7_ssi.rs`) cut by the vertical
planes `y = 0` and `y = 0.045` refuses `plane_nurbs_ssi` on the
200 000-cell budget at ε = 1e-9, at extents 1 m and 4 m, before any
branch is traced. The nine-column wall cut the same way certifies in
seconds (`converging_crossings_certify_no_wrong_pairing`). Measure it
on the cut box when this lands; if the budget still binds, it is a
row of its own.

## Next

- Call `deriv_box` from `rect_box`, and delete `cell_deriv_box`.
  `deriv_box` is never wider than `cell_deriv_box`, since it meets
  the two, so the sweep can only exclude more.
- Retune `hull_slack_wall` so the mode holds on the tighter box.
- Re-pin whatever moves.

Expect fewer examined cells on single-span walls.

## A second reader (2026-11-23, the `sectarms/rim-pad-cells` lane)

A rim arc's cells (`pair_section::spline_implicit::cells`) are imaged
by `rect_box`, so each cell's image is as wide as its chart extent
times the span cell's fastest speed, not the speed where it stands. On
a one-span wall whose `v` speed runs from 0.6 to 3.4, a tube window
whose true image is 0.3 rung across is enclosed a full rung across
(pad 1.06 rungs, as on a wall of even speed). The cells stay sound and
still narrow as they are halved; they are wider than the wall there by
the wall's speed spread. That reader tightens with this row's first
step, and its pad tripwires
(`carry_rows::a_rim_arc_is_carried_as_its_reading_fitted_it_with_its_pad_in_metres`)
are among what moves.

## Closed by the restricted net hull (2026-12-14)

Site 1 of `sectarms/enclosures-read-a-weaker-bound-where-a-stronger-one-exists`
(branch `sectarms/enclosure-rect-box`) closes this by a different road
from the one "Next" names. `NurbsBoxes::rect_box` still reads the
first-order box off the whole span cell, and where that box does not
decide, it meets it with the hull of the wall's net restricted to the
window (`NurbsSurface::rect_net`), axis by axis. That hull narrows with
the window on a one-span wall, so the box does too: on the dome
`y = −4s(1−s)t(1−t)` at `h = 1/256` the box reads 2.0× the true range
at the apex where it read 1024×, and 1.0× at a generic point where it
read 3.6× (`ssi::enclose` test
`the_point_box_beside_a_domes_apex_is_its_ranges_width`).
`cell_deriv_box` stays, as the first-order box's derivative: the meet
is what narrows the box, and a cut derivative would only change which
side of the meet speaks.

What this row measured, on that branch:

- `hull_slack_wall` was rebuilt so the mode holds on the tighter box.
  Its near miss now sits off every dyadic cut in `u` and on a trough
  in `v` that keeps it off the wall's sides. The row
  `an_unseeded_chart_run_refuses_typed_rather_than_receipting_an_unprovable_domain`
  passes at the default ε, 1e-6 and 1e-12.
- The flat wall with weights `8, ¼, 1, 4` against the edge plane at
  `0.3ε` answers its region (1.1 s; it refused the cell budget at
  14 s on main). The net is added to `a_walls_weights_move_no_answer`,
  which passes at the three ε.
- The 41-column zigzag certifies at a 4 m extent and still refuses
  the budget at 1 m. That is now a row of its own:
  `the-41-column-zigzag-wall-exhausts-the-chart-sweeps-cell-budget-at-a-one-metre-extent`.
- The dome tilt cuts at d = 1, 1.5, 2 and 3 answer one branch each, as
  on main.
