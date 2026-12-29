---
id: a-flare-that-runs-into-a-bend-refuses-to-import
kind: issue
title: A pipe's bend that opens on a flare, united by our own Boolean, refuses to re-import: two tori tangent along one's meridian circle and the other's parallel
status: closed
opened: 2026-12-24
closed: 2026-12-24
pr: 10659
branch: importgate/flared-bends
priority: P0
cost: M
---


Found by the lane that made a taper into a bend re-import (branch
`importgate/tapered-bends`), and on a body of ours by the review of PR 10476
(`review/PR-10476/report.md` on `importgate/review-pipe-bends`, MINOR 4).

## A body of ours that does not come back

`path_sweep` of a tube of 0.25 m, 1 rad on a ring of 1 m, united with a
revolved flare: about the pipe's line at its start, the half profile
(0, -0.1), (0.35, -0.1), a quarter fillet of 0.1 m to (0.25, 0), (0, 0),
tangent to the pipe where it leaves it. The union finishes in under a second
at ε 1e-9 and exports. Import refuses at once at the circle where the two
meet:

```
edge #41: a tangency of its torus and its torus along no circle of theirs
```

The probe is `r76_flare` in the review's `import-probes.patch`.
`[tolerance.boundary]` promises that such a file imports, and it is a plain
shape at no tolerance's edge, so it is P0 as the taper's row was.

A hand-written STEP file of the same pipe, its flare turned 1 rad or a full
quarter, refuses the same way.

## The locus

The circle is the bend's section and the flare's innermost parallel: the
bend's spine touches the flare's axis where the flare is as wide as the
tube. `geom_brep::shared_section_circle` reads two tori as two bends joined
end to end, which these are not, and `geom_brep::coaxial_tangent` needs one
axis. The reading that serves a cylinder beside a bend (`on_the_axis` in
`crates/geom-brep/src/section_circle.rs`) serves it with the flare's width,
its ring less its tube at the station of its centre, for the cylinder's. A
ring's outermost parallel is the same with its ring plus its tube, and at
any other station the two cross, which is
`geom_brep::crossing_section_circles`'s to answer.

## Done when

The united body and the written file import with their volumes, and the
row's link in `docs/DESIGN.md` is gone.
