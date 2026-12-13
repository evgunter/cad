# Delta read of PR 9167 at 3184f7c6 (reviewer probes)

`delta-instrumentation.patch` applies to 3184f7c6: environment switches for the
re-run mutants (`REVIEW_MUT`), the coordinate jets' bound scale
(`REVIEW_JET_SCALE`) and the reach door (`REVIEW_NO_REACH`). With
`crates/geom-brep/src/review_verdicts.rs` mounted beside it, the band-edge
probe is `cargo nextest run -p geom-brep review_9167_circle --no-capture`.

Measured (f64 circle x torus, 756 poses, against polynomial 22aebcc8):
scale 1: 24 answers lost, 0 gained, 0 wrong; scale 0.054: 0 lost, 7 gained,
0 wrong; scale 0.01: 9 wrong.

`REVIEW_NO_REACH=1` turns
`curve_face::circle_torus::meridian_rows::the_meridian_rung_at_any_pose_scale_and_band`
(slow set) green; it is red on 3184f7c6.
