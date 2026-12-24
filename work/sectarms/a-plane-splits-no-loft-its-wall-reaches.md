---
id: a-plane-splits-no-loft-its-wall-reaches
kind: issue
title: The plane split refuses every loft whose wall the plane reaches, where the boolean cuts the same loft with a box
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P0
cost: H
---

`topo::splitting::split` refuses each of these six poses with
`SplitReduceError::CurvedBooleanUnsupported { kind: Nurbs }`, read at
`carrier_gate` (`crates/topo/src/splitting/classify.rs`, `armed`). The
boolean cuts the same bodies with a box whose face lies in the plane. The
volumes are the boolean's, `loft ∩ box` on each side.

| body (sections at z = 0, 1, 2; half-width or radius 1, 1.4, 1) | plane | split | boolean, above | boolean, below |
|---|---|---|---|---|
| square, degree 2 (a barrel) | z = 0.7 | refuses | 8.786657706667 | 4.162675626667 |
| square, degree 2 | x = 0.3 | refuses | 4.954665934888 | 7.994667398446 |
| round, degree 2 | z = 0.7 | refuses | 6.901024816398 | 3.269357787233 |
| round, degree 2 | x = 0.3 | refuses | 3.579665110780 | 6.590717548380 |
| square, degree 1 | z = 0.7 | refuses | 7.969493333333 | 3.657173333333 |
| square, degree 1 | x = 0.3 | refuses | 4.373330729189 | 7.253335937477 |

`verbs::Split` calls the same door (`crates/verbs/src/run.rs`,
`run_split`), and documents and the viewer reach it through that verb
(`crates/editor-core/src/eval/wire.rs`, `viewer/src/session.rs`), so all
of them refuse.

The split has a gate and stages of its own because it cuts one body by a
bare plane. It holds no second body, so it never read the boolean's
section table, which is keyed by two bodies' surfaces; it reads the plane
against a cylinder or a cone as a closed-form conic
(`chord_join::wall_section`). The section value
(`geom_brep::pair_section()`) and the chord lane that carries one
(`chord_join::JoinLane::Carried`) take a plane against a spline wall
already, and neither needs a second body.

## Closed (2026-12-24)

`splitting::wall_runs` reads the plane's section of each spline wall by
`geom_brep::pair_section()` and pairs the wall's crossings along it, and
the join mints the chords on `JoinLane::Carried`. All six poses split,
each half at the volume its clipped cross-sections integrate to
(`sweep` `a_plane_splits_a_loft`). What a plane still refuses on a loft
is in `a-plane-that-holds-a-spline-edge-is-not-read-as-holding-it`,
`a-section-loop-inside-a-spline-wall-is-not-cut`,
`cleavetail/a-pinch-with-a-spline-side-is-not-read-at-the-split` and
`quad/a-two-edge-trim-loop-on-a-spline-face-has-no-volume-lane`.
