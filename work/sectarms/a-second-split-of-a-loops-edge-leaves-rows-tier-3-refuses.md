---
id: a-second-split-of-a-loops-edge-leaves-rows-tier-3-refuses
kind: issue
title: splitting an edge on a periodic carrier leaves each part the whole edge's image, which tier 3 refuses
status: closed
opened: 2026-12-24
priority: P1
cost: E
closed: 2026-12-24
refs: [a-loop-on-a-spline-chart-has-no-carrier]
pr: 10281
---

## What

An edge on a closed loop is read through a clamped view of its own span
(C11, `crates/geom-brep/README.md`), and an image drawn on a spline spans
the net it was made on. `split_edge` gave each part of such an edge the
whole edge's image (`crates/topo/src/pcurves/site.rs`, `split_cache`), so a
part's image spanned a net that the part's own view does not have.

On a cylinder drilled across by a cylinder, splitting an edge of the rim
returns a body whose rows tier 3's pcurve phase refuses: `Certify`, its
cause `ImageMismatch`, "the stored net's knots or weights are not the
carrier's". On a lofted wall, whose image of the loop is a fit, a second
split of the same edge refuses `CrossingInsertion`.

**Main had it without a loop on a spline's chart**, since the pair of
cylinders' loop was carried already. It was measured by putting the old
`split_cache` back on PR 10281's branch; main's is that code, unchanged,
and main itself was not run. Ten cuts by a boolean of the drilled cylinder
all built, so no boolean is known to reach it: a caller of `split_edge` does.

## Closed (2026-12-24, PR 10281)

A split of an edge on a loop makes each part's image on the part's own view
and certifies it there. Row:
`crates/sweep/tests/a_rod_through_a_lofted_wall.rs`,
`an_edge_on_a_drilled_rim_splits_twice`, over both bodies; with the old
behaviour it is red on the cylinder, the first of the two.
