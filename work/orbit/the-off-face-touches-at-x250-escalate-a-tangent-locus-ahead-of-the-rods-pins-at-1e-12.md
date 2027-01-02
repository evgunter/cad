---
id: the-off-face-touches-at-x250-escalate-a-tangent-locus-ahead-of-the-rods-pins-at-1e-12
kind: issue
title: At ε 1e-12 the off-face touches at ×250 stop on a union that escalates Coincidence(TangentLocus) at st_critical_gap (earlier: the ball refusing FallbackExtentUnsupported), ahead of the rod's pins
status: open
opened: 2026-12-02
priority: P2
cost: E
---

Moved here from GREEN's main-red row
(`main-red-a-ball-touching-a-donut-at-x250-refuses-its-union-at-1e-12`,
closed by PR 8085). ONEHOME's frames lane filed that row on 2026-12-01.

## Measured

At `CAD_TOLERANCE_EPS=1e-12`, `sweep`'s
`torus_touch_off_faces::the_off_face_touches_build_at_every_scale`
(`crates/sweep/tests/torus_touch_off_faces.rs`, slow set) stops in
`assert_every_op`, at `built` (`crates/sweep/tests/extent_scan_off_face_tangency.rs`).
The default ε and 1e-6 pass.

- **On 12-01** (main `17b0e68dcb`, PR 7659's head `3c6c8e9d6e`): the
  ball at ×250, `Union refused: FallbackExtentUnsupported { operand: A,
  face: FaceKey(4v1), … tangent or near-tangent carriers and no crossing
  layer saw an event … }`. That is the extent-scan stop this program's
  rod row (`a-rod-touching-a-big-donut-off-its-face-stops-at-the-extent-scan-at-1e-12`)
  records for the rod.
- **On main `d21a7a0eb7`** (GREEN U27's probe run 47049820759):
  `Union refused: Escalated { decision: Coincidence(TangentLocus, Moot),
  diag: Indeterminate { margin: MarginDiag(Value(2.6645352591003757e-12, …)),
  band: Band { zero: 1e-12, escalate: 1e-11 }, predicate: Some("st_critical_gap") } }`.
  The panic does not name the pose. The ball is the likely one, since
  it comes before the rod and the brick at ×250 built before.

The stop moved between those two commits. `st_critical_gap`'s torus
arm (`crates/geom-brep/src/pair_section/torus.rs`) changed in that
window in TANG's PR 7987 (`tang/circle-locus-arm`), GERM's 7998 and
8015, and ONEHOME's 7986. 7987, which reads a circle's tangent locus,
is the likely mover. Not bisected.

## Held

Since PR 8085 the whole row is `test_utils::pinned_red::row` at 1e-12
on the escalation. That hides the rod's two pins (`ROD_FRAME_COST`,
`ROD_SCAN_STOPS`), which are not read at 1e-12 until the touch ahead of
them builds or is pinned on its own.

## Owed

Name the pose (print its label in `assert_every_op`). Decide whether a
touch at ×250 should build at ε 1e-12 (the row says so) or refuse, and
which refusal. Then fix it, or pin it inside the row the way the rod's
is pinned, and lift the whole-row pin so the rod's pins are read again.

P2: red only at ε 1e-12, at a scale of `2.5e14` ε.

## Read 2026-12-26 (nothing run)

Which pose? Likely the ball. The predicate is now spelled
`geom_brep::TorusPairRead::SphereGap` (the pin in `torus_touch_off_faces.rs`
names it so), and by its name and its chain (`off_the_core`,
`pair_section/torus.rs`) it is the torus × sphere gap; of the three partners
only the ball (`top_ball`) is a sphere. The row tries brick, ball, rod in that
order, so the brick built first and the rod was not reached.
`assert_every_op` puts its label in the checks on a built body, and not in the
refusal: `built` (`extent_scan_off_face_tangency.rs`) panics with the op alone.
Next step for the label: hand it to `built`. The whole-row pin still stands.

## 2027-01-02, at the least ε (IMPORTGATE)

On main `00023a7daf5` and alike on `f4e1aa9ab2c`, the main before PR 12424, the brick and the ball at ×250 build every op in both orders
and hold their closed forms, so the whole-row pin on `SphereGap` is stale. The row now
reaches the rod and is red there: `donut ×2.5e2, rod Union A·B: built across a tangency
on both faces`, where `ROD_SCAN_STOPS` wants a refusal at the extent scan
(`work/orbit/a-rod-touching-a-big-donut-off-its-face-stops-at-the-extent-scan-at-1e-12.md`).
That body's volume is not read there, nor are the rod's other five ops.
