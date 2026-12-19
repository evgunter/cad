---
id: main-red-the-bottles-wall-3-now-stops-on-an-unsettled-spline-crossing
kind: issue
title: Main red (tour walk): the bottle's wall 3 now stops on an unsettled spline crossing, not its pinned germ frame
status: open
opened: 2026-12-19
---


Found by the admission-floor implementer (PR 9580). The demo `demos/tour` stops in the Klein bottle scene (`demos/tour/src/klein.rs`, `wall3_pinned`, the probe at `demos/tour/src/walls.rs:85`):

```
wall 3 (join the loop to the bulb (annular mate)) still refuses, but NOT with the refusal it pins (SplineCrossingUnsettled { operand: A, edge: EdgeKey(14v1), face: FaceKey(3v3), face_of: B, why: Floor }) — the wall MOVED.
```

The pin is `GermFrameUnsupported` between the bulb's cone face 6v1 and the loop's NURBS face 3v3.

Where it shows:
- **Main `02e8b146d`, alone, at ε = 1e-12** (main's own row): `cargo build --profile ci-tour --bin demo-tour` in `demos/tour`, then `CAD_TOLERANCE_EPS=0.000000000001 demo-tour <outdir>`. It stops as above.
- PR 9580's head `6f6995510` stops the same way at its least ε (1.37e-12), in hosted job `demos (tour walk at the least eps)` of run 50454838302.
- So does PR 9580's earlier head `20ff6a4ca` merged locally with `02e8b146d`, while `20ff6a4ca` alone was green in that job (run 50441565163).

The move entered main between `20ff6a4ca^2` and `02e8b146d`. Those commits rewrote the spline projection (`crates/geom/src/projection_policy.rs`, `crates/geom/src/surfaces/projection.rs`), added `crates/geom-brep/src/stopped_foot.rs`, and changed `crates/geom-brep/src/curve_face/spline_face.rs`, `crates/geom-brep/src/edge_nurbs.rs` and the SSI files. Main's push CI skips the demo jobs, so no hosted run on main shows it.

Owed:
- Bisect to the commit.
- Read whether the `Floor` stop is the honest answer at the annular mate.
- Then re-derive the probe, its findings-list entry and `work/splice/curved-demo-joins-build.md`'s row, as the panic asks. Wall 4 shares wall 3's pin (`wall4_pinned`).
