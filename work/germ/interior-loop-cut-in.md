---
id: interior-loop-cut-in
kind: issue
title: A face pair with a certified interior loop (the section certificate's R-loop) refuses where the loop could be cut into both faces and answered
status: open
opened: 2026-09-28
priority: P0
cost: H
refs: [torus-face-meeting-a-partner-only-in-an-interior-loop-while-crossings-exist-elsewhere]
design: true
---

## What

The section certificate (`crates/topo/src/boolean/section_cert.rs`,
PR 3372) refuses R-loop when a face pair's section has a component
certified strictly inside both faces with no event on the pair: the
half-donut bracket, the dome bracket, the cylinder P0 saddle and its
pin-less control. Each is a definite fact, with a closed-form witness
point on the loop, and the refusal is the honest answer while nothing
can cut the loop in.

The fork's second half (the spec's Q2): insert the loop as a ring edge
in both faces (`euler_ring`), so the join sees it and the op answers.
Rows to flip: `germ_interior_oval.rs`' half-donut and dome rows,
`germ_interior_saddle.rs`' saddle rows, with closed-form volumes
(the half-donut lens is `oval_lens_volume`; the P0 ∩ is `0.0900944`).

## Evidence (2026-10-05, `reach/trimmed-sphere-escape`)

For a sphere face's R-loop against a plane face, the cut that answers
is not a ring: `boolean::ops::apply_cut_ins` cuts the sphere face along
its own chart's meridian through the circle, boundary to boundary, so
the crossing layer meets the circle at two pierces and no face carries
a ring. A ring edge cut into the sphere face (measured first on that
branch) reached the join's sphere ring lane
(`a-ring-on-a-sphere-face-has-no-island-winding`) and then props and
point classification, neither of which reads a ringed sphere face
(`sphere-face-with-a-hole-has-no-closed-form`). The meridian's pieces
stay in the result (the cosurface merge records a period closure and
keeps them), so the hole a kept region leaves runs into the face's
outer loop instead of standing as a ring.

## Evidence (2026-10-08, JOIN `join/sphere-pair-whole-circle`)

On the no-crossings path, a sphere × sphere R-loop is now cut in on
both faces (`sphere_extent_scan`'s sphere arm, `SphereCutIn`, closed
groups included), and the op answers its closed form
(`crates/sweep/tests/spheres_crossing_off_every_edge.rs`). The same
circle with crossings elsewhere is untouched and refuses typed. Measured
on that branch with the unit ball and a tool that is a box through the
ball's bottom (`[−0.2, 0.2]² × [−1.5, −0.8]`) united with `ball(0.3)`
at `(0, 0, 0.95)`:

- ∩ in both orders and tool ∖ ball refuse `CurvedPairUnsupported {
  site: InteriorLoopGuard }` on the sphere pair;
- ∪ in both orders and ball ∖ tool stop first at the result gate, on
  the ring the box cuts into the ball's face (`RingOnCurvedFace`).

The cut-in that serves the no-crossings path would serve this one too:
the crossings path would cut the sphere pair's R-loop in before the
join instead of guarding it.

## Evidence (2026-10-10, `germ/radial-hole-through-a-tube`)

The square-wall arm (a cylinder whose axis is square to the torus axis)
certifies two R-loops that refused on reach before:

- the tilted rod's lens (`crates/sweep/tests/germ_tilted_rod.rs`, tilt
  0.5, spin π/2): the rim of the lens it pokes out of the half donut's
  inner equator, on one torus × rod-wall pair, while the rod's crossings
  through the cap are events elsewhere; every op refuses at the
  interior-loop guard
  (`the_rod_that_pokes_the_lens_refuses_every_op_on_its_certified_loop`);
- the grazing cylinder of `crates/sweep/tests/germ_torus_doors.rs`
  `subtract_and_intersect_refuse_where_union_does`: the bite a wall
  sunk `0.05` into the tube takes out of the outer side, with no
  crossing at all, refused by the section pass.

Cutting either in is this row's work; the arm gives each loop a
closed-form point and the run of the wall's meridian trace it lies over
(`section_cert.rs` `torus_square_cylinder`).

## 2026-11-01 — the grazing cylinder's test is renamed (SPLITDOOR, `splitdoor/sided-followups`)

`germ_torus_doors::subtract_and_intersect_refuse_where_union_does` is
now `subtract_and_intersect_reach_the_doors_union_does`. PR 6070 made
its dumbbell row build, so the old name no longer described the test.
The grazing cylinder's row is unchanged: `∩` and both differences
refuse `FallbackExtentUnsupported` with the R-loop sentence ("a closed
loop interior to both faces"), at ε 1e-6, 1e-9 and 1e-12.

Moved from GERMTAIL to GERM on 2026-11-20, by `git mv`, when GERMTAIL merged into GERM: GERMTAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one GERM carries.

## 2026-11-23 — re-banded P0: a ball at a slab's edge or corner (ORBIT)

ORBIT's PR 7602, which cuts every sphere escape along a meridian (no more re-charts), went to two independent reviewers. Both measured this row's refusal on ordinary pip geometry, identically on main (merge-base 62cf6a975) and on the PR (05f03d174).

- **Which poses refuse.** A closed ball poking two or three faces of a 4 × 4 × 1 slab (r 0.4), spun about its own pole in 30° steps, refuses `CurvedPairUnsupported { site: InteriorLoopGuard }` (`boolean::ops`, `interior_loop_verdict`) on roughly half the spins. Those are the spins where the ball's seam crosses one escape circle while another circle lies off every edge. Examples:
  - a y-poled pip at the slab's edge, at every spin;
  - 12 of 14 corner poses;
  - the (1, 1, 1) and odd pole axes.
- **Why the cut-in does not reach them.** It answers only on the no-crossings path (`through_the_join` takes it only when `red.null_pairs` is empty).

A ball sunk at a die's edge or corner is a normal verb on normal geometry, so this row takes P0 (`work/README.md`, Priority). The probes are in the PR 7602 review reports; ORBIT can supply them. (ORBIT orchestrator)

## 2026-11-23 — the cut-in is transient now; the class stays split by path (ORBIT)

Evidence from `orbit/transient-chart-cut`. The re-entered op's output
stage now deletes every piece of a cut-in's meridian
(`topo::boolean::slit::close_cuts`). A sphere face that keeps the region
round a section circle ends holding that circle as a **ring**: the
ringed sphere face this row's 2026-10-05 evidence found nothing reads.
It now passes tier 3, and props measure it at its closed form. The
mesher draws it, except where the ring reader cannot clear the ring
against an outer row whose box does not tighten
(`work/lathe/an-analytic-outer-loops-whole-span-boxes-never-tighten-under-the-ring-reader.md`).

The class is still split by path. The cut-in serves only **sphere**
faces, and only on the **no-crossings** path (`sphere_extent_scan`,
then `apply_cut_ins`). On the crossings path, an R-loop anywhere refuses
the op (`boolean::ops::interior_loop_verdict`), a sphere's included,
however other pairs cross. Whether a certified interior loop is cut in
(and closed) on every path and surface, or stays a refusal off the
sphere case, is a design question: `design: true`.

## Evidence (2026-12-24, `sectarms/a-loop-on-a-spline-chart`): a ball through a spline wall

A loop on a spline wall carries since PR 10281, so a ball driven through a
lofted wall reaches this row. The host is a loft of three squares at
`z = 0, ½, 1`, of half-widths 1, 1.25, 1, fitted at degree 2; the ball is
poled along `z`, so the loop crosses no meridian of it. At ε 1e-9 every op
refuses `FallbackExtentUnsupported` at five poses:

- centre `(1.25, 0, 0.5)`, radius 0.2 and 0.3;
- centre `(1.25, 0.03, 0.5)`, radius 0.2 and 0.3;
- centre `(1.2, 0.03, 0.45)`, radius 0.3.

The same balls poled along `x`, whose meridians the loop crosses, build at
the right volume. The part beyond the wall has a closed form in slices:
the wall stands at `x = 1.25 − (z − ½)²` at every `y`.

## Read 2026-12-26 (nothing run)

- "The cut-in serves only sphere faces, and only on the no-crossings path"
  (2026-11-23) no longer holds in its second half. In `boolean/ops.rs`, where
  `crossings_section_pairs` finds a refusing pair on the first pass, the
  crossings path now asks `interior_cuts::cut_ins`, applies them
  (`apply_cut_ins`) and re-enters once (`reenter_cut_in`, `Pass::CutIn`).
- So the pose that made this P0, a ball at a slab's edge or corner, now has
  an arm: `interior_cuts.rs` cuts a sphere face against a plane, a sphere, a
  torus, a cylinder or a cone. Whether every spin of it builds was not read.
- What is left refused, by that file's `cut_ins`: a pair with no sphere face
  (two tori, a torus and a cylinder); any op where another pair refuses for
  a reason other than the loop, since one such pair drops every cut; and a
  loop that `loop_cut_in` does not read. The guard then raises
  `InteriorLoopGuard` as before.
- The half-donut, tilted-rod and grazing-cylinder rows above have no sphere
  face, so they are likely in that remainder.
- Next step: replay the 2026-11-23 pip poses. If they build, the P0 reason is
  spent, and the design question is about the pairs with no sphere face.

## Evidence (2026-12-26, CPAIR, PR 11526)

On main `3dbc1d86467`, `f64`, ε 1e-9: a donut about `y` (`R` 1.5, `r` 0.5)
against a box 2 tall in `y`, centred with it, that the donut bulges out of.
Every op in both orders refuses. In `x` and `z`:

- `[−1.8, 1.8] × [−3, 3]` (two bulges) and `[−1.8, 1.8]²` (four):
  `CurvedPairUnsupported { site: InteriorLoopGuard, kind: Torus, other_kind: Plane }`;
- the first box turned 30° about `y`: `FallbackExtentUnsupported`, "a closed
  loop interior to both faces … cutting it in is not built".

The first box with its top brought down to `y = 0.2`, so that the top crosses
the donut and the sections are no longer closed loops, builds all six at volumes
that add up.

## Evidence (2026-12-26, SECTARMS): a small ball in the side of a closed spline wall

At ε 1e-6, the solid `topo::test_support::barrel_solid(&wall, (0.05, 0.95),
tol)` with `barrel(1.0, 0.0)` (bulged) or `straight_barrel()` (straight). The
ball stands well inside one of the wall's two faces, 100° round the axis: with
`r` the wall's radius there, radius 0.1 at `0.98·r` out, or 0.3 at `0.95·r`,
z = 0.52. Wall less ball, union and intersection:

| Ball | Poled along z | Poled straight out through the wall |
|---|---|---|
| 0.1, either wall | `FallbackExtentUnsupported`, all three | builds, all three |
| 0.3, straight wall | `FallbackExtentUnsupported`, all three | builds, all three |
| 0.3, bulged wall | builds, all three | builds, all three |

Every body built has its volume against an independent integral, and meshes.
Poled outward, every meridian edge of the ball crosses the loop, so the wall
and the section are sound, and what is missing is the cut of a loop that meets
no edge. Whether it builds is a matter of how the ball is spun.

Run on PR 10966's head with a prototype on top, which reads only edges between
two faces of one wall. On main at `9c4e2be5cbd` the 0.1 ball poled along z
refuses alike at 1e-6, 1e-9 and 1.37e-12. `boolean/ops/interior_cuts.rs` cuts a sphere face
against a plane, a sphere, a torus, a cylinder or a cone, and against no spline.
