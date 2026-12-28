---
id: the-skinned-scenes-twisted-loft-is-refused-at-rest-its-arms-unread
kind: issue
title: The skinned scene's twisted loft has unread creases: its walls' cells bound no arm near the top rim
status: closed
opened: 2026-12-20
priority: P1
cost: M
branch: embedsmooth/corner-arms
closed: 2026-12-24
pr: 10554
---


**What breaks.** The tour's skinned scene builds its twisted loft (the
prism's square, trapezoid and square with the top authored from its
second corner, a quarter turn, v-degree 2) with `.expect("the twisted
loft builds")` at `demos/tour/src/skinned.rs`. With an unread edge
refused at rest, the loft refuses: `NotFinished` with
`SliverDihedral { check: Span }` on its struts and top rims
(`contact_crossing`, margin `Invalid`), at the default ε and at 1e-12.
The tour walk panics there, and
`eps_regression::tour_runs_green_at_eps_1e_12` fails on the same panic.
With the scene caught and skipped by a local, uncommitted edit, the walk
runs every later scene to the end with no other panic (census of
`an-unread-edge-is-left-unmarked-not-refused-at-rest`, run at
`8dc300c08c`), so this is the one demo the refusal breaks.

**Why.** The contact reader reaches these edges (the struts as a row of
both walls' charts, the top rims by the plane cover) and
decides every piece's sine off zero (least sine 0.99 at depth 9), but
the crossing arm is unread: `chart_arm_over`
(`crates/geom-brep/src/curvature_arm.rs`) reads the walls' cells, and
near the top rim some cell bounds no curvature (`ChartArmRefusal::Unbounded`)
or a curvature so large the arm reads 1e-8 to 1e-5. The single span cell
reads arm 0; the 256 cells cut finer read arm 0 on the top edges; a
trial cutting the edge into 16 pieces still read 0 on the piece nearest
the top.
At the bottom the same walls read arms 0.4–0.46. The wall's normal does
not vanish on the top row by a hand computation at uniform parameters,
so the bound looks loose rather than the curvature large; this was not
confirmed at the skin's own (chord-average) parameters.

**Probe.** Branch `embedsmooth/unread-refusal-dbg2`, test
`ur_twisted_prism_probe` (the scene's sections rebuilt in
`crates/sweep/tests/pinned_corners_at_the_loft_door.rs`), hosted probe
runs 50691684534 and 50692856466 at ε 1e-12, with `UR arm_within` prints
in `chart_arm_over` and `ChartArmCells::arm_within`.

**Why P1.** The refusal waits on this row (PR 9707 landed the readings
without it), so no demo breaks today; the row is a prerequisite of the
refusal.

**Done when** the twisted loft builds at rest and the tour walks past
the skinned scene.

## Closed

**The curvature is really large, and the bound was loose as well.** The
hand computation read the wall at uniform parameters, where its greatest
curvature on the top rim is about 12 per metre. At the skin's own
chord-average station (`v ≈ 0.308`) the middle control row stands at
`z ≈ 1.9` of 2, the rows' `v` partials nearly lie in the top rim and
reverse across the wall, and the curvature there is 600 to 850 per metre,
a radius near 1.2 mm. The normal vanishes nowhere, so an arm exists.

The bound read none for two reasons. A normal's floor was read along its
coefficients' mean direction, which reads zero where the normal turns by
nearly a half turn over a piece; it is read along their hull's point
nearest zero too. And a cell bounded at 1e5 per metre and more was taken
at its word; it is cut finer where its own bound lets the normal turn a
whole turn across it. The top rims' arms read 0.4 to 0.8 mm. At ε 1e-9 the
first alone marks the loft, at an arm of 1.5 µm; at 1e-6 it marks no edge
without the second.

`a_loft_whose_corners_turn_a_quarter_is_creased_along_every_edge`
(`crates/sweep/tests/a_quarter_turned_loft_builds.rs`) holds the scene's
loft: all twelve edges are marked Transverse.

**At `f64` this is the whole of it**: with an unread edge refused at rest
the loft builds, and the tour at 1e-12 writes the scene and walks on. **At
`Interval` the arm is read too, and the struts are still unread**
(`self_intersection_proves_injectivity::a_twisted_loft_holds_along_its_seams_at_both_scalars`):
two walls held in boxes are told no shared row, and the turn bound the
strut falls to cannot carry a wall that bends this hard. PR 10036, which
compares each wall with the edge, is what lets the arm be asked there
(`two-walls-rows-held-in-enclosures-read-no-one-net`). The two together
were not run.
