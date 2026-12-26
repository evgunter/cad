---
id: a-conics-curvature-over-a-run-is-read-by-two-functions
kind: issue
title: A conic's curvature over a run is read by two functions, one of them loose
status: open
opened: 2026-12-24
priority: P4
cost: E
---

Two functions in `curve_pair` bound a conic's curvature about a parameter:

- `Side::curvature_near` (`crates/geom-brep/src/curve_pair/pose.rs`) reads `ab/|C'|³` at the least speed over the run (`speeds_within`);
- `Read::curvature_near` (`crates/geom-brep/src/curve_pair/walk.rs`) goes through `geom::carrier_speed::curvature_hi_over`, which reads the whole conic's `a/b²`, looser than the first by up to the cube of the aspect on a thin ellipse. Since PR 10371 it also takes the bound from the speed at the parameter, `4a/|C'|²`, so the difference is at most `4·|C'|/b` there.

**The one home** is `curvature_hi_over`: its conic arm would read the run, with `speeds_within` moved beside it, and `pose.rs` would call it. It was not done in PR 10371 because it tightens every window that the walk opens on an ellipse, and those outcomes need their own look.
