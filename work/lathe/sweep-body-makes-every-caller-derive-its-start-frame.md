---
id: sweep-body-makes-every-caller-derive-its-start-frame
kind: issue
title: sweep_places takes a start plane that every caller derives the same way, the world frame at the path's start turned onto its tangent
status: open
opened: 2026-10-03
priority: P3
cost: M
---


Found by SHOW's `long-turn-helix-has-no-demo` (PR 3918), the third
tour scene to spell it.

## What

`sweep::sweep_body(profile, place, path, stations, v_degree, tol)`
takes `place`, the profile's placement at the path's start. Every
demo caller derives it the same way: read the path's domain start, take
`ders1` there, and hand point and tangent to
`geom_core::linalg::frame::path_start_frame`.

- `demos/tour/src/projectbox.rs`, `spring` (the coil);
- `demos/tour/src/klein.rs`, `sweep_loop` (the loop);
- `demos/tour/src/skinned.rs`, the arc duct, the S duct and the
  twisted duct (three times in one file).

The M8-14 tests do it too, through their own `normal_start_place`
helper (`crates/sweep/tests/common`). Five spellings of one
derivation is a door the library does not have: a sweep that places the
profile in the plane normal to the path's start tangent by itself, or a
`place` argument that can say "normal to the path".

## Done when

A caller can sweep a profile normal to its path without deriving the
start frame by hand, and the tour's sweeps use that door. The explicit
`place` argument stays for a profile that is not normal to its path.

## Three hand-written copies after `path_start_frame` retired (FRAME, PR 6465, 2026-11-03)

PR 6465 retired `path_start_frame`. The start-frame derivation is now one recipe written out by hand three times: the world frame at the path's start, turned onto the start tangent by the least turn.

- `crates/sweep/tests/common/mod.rs`, `start_frame` (read by `normal_start_place`);
- `demos/tour/src/scalar.rs`, `frame_across` (the tour's sweeps: skinned, projectbox's spring, klein's loop);
- `crates/pncad/examples/sweep_start_frame_and_roll.rs`, inline.

The door this row asks for should call `RigidMotion::turned_onto` (`crates/geom-core/src/linalg/rigid_motion.rs`) on `RigidMotion::axes_xy(start)`, which refuses across the band around the written frame's `−z`. Interior stations are `sweep::sweep_places`. FRAME's designers left the door itself to STRUT, so PR 6465 adds none.

- 2026-12-23 — moved from STRUT to LATHE by `git mv` when STRUT closed (`docs/doc-ledger/strut-leaves-the-tracker.md`), id and body unchanged.

## The start point and tangent re-enter the caller's scalar by hand (SCALAR, 2026-12-23)

Found by `the-tour-builds-its-frames-at-its-scalar`. `sweep_body` takes its path as `NurbsCurve3<f64>` and its `place` at `T`, so a caller generic over its scalar reads the start point and tangent off the path at `f64` and lifts them itself. They are constants of the model, as the path is (`crates/geom-core/README.md`, DL5.2), and no constant's door takes one: neither is a number the author wrote, an integer or a share. `demos/tour/src/klein.rs` `swept_loop` and `demos/tour/src/projectbox.rs` `spring` lift them through `Real::from_f64`, each marked `owed` to this row. The door this row asks for reads the path itself, so it would place the start frame at `T` and both lifts would go.

## The door is `sweep_places` (LATHE, 2026-12-28)

`sweep_body` is gone, and a caller who wants one section along a curve lofts it on the planes of `sweep_places`, which takes the same start plane. So the finding stands, on that door. The derivation is written out in `crates/sweep/tests/common/mod.rs` (`start_frame`), `demos/tour/src/scalar.rs` (`frame_across`: `skinned.rs`'s duct and tube, `springs.rs`'s coil along a helix, and the tests' `common/rim_tangent_loft.rs`) and `crates/pncad/examples/sweep_start_frame_and_roll.rs`. The one lift through `Real::from_f64` that is left is `rim_tangent_loft.rs`'s.

The whole recipe of such a loft is written out as often, and is `a-loft-along-a-curve-has-no-door-of-its-own`.
