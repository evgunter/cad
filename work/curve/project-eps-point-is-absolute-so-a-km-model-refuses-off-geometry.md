---
id: project-eps-point-is-absolute-so-a-km-model-refuses-off-geometry
kind: issue
title: PROJECT_EPS_POINT = 1e-13 m is absolute and below ulp(2048), so NurbsSurface::project refuses inconclusive on a km-scale model for a reason that is not geometric
status: closed
opened: 2026-10-01
closed: 2026-12-24
priority: P2
cost: M
---


(SSI measurement lane, from `work/ssiedge/plane-nurbs-certificate-bound-does-not-refine-with-eps.md`,
2026-10-01. Measured.)

`crates/geom/src/projection_policy.rs`'s `PROJECT_EPS_POINT` = 1e-13 m
is an absolute tolerance, and it lies below ulp(2048) ≈ 4.5e-13. On the
m8_4 seam fixture scaled to 1024 m, `NurbsSurface::project` returns
`SurfaceProjectionInconclusive` at 9 of 32 off-schedule points (u pinned
at 1.0, last `orthogonality_v` 2.3e-10, `last_distance` 1.1e-13). With
`PXN_FIT_SAMPLES` ≥ 65 the plane×NURBS lane itself refuses
`FootPointInconclusive` (sample 27, 2.27e-13) on a seam that is
geometrically exact. A kilometre-scale model therefore refuses for
f64 resolution, not geometry. The stopping test wants a scale-relative
term (ulps of the point's coordinates), or the refusal should name the
resolution.

## The SSI plane × NURBS lane reaches it too (PR 3707, 2026-10-01)

Measured by the PR 3707 review and its fix pass. `ssi::plane_nurbs_ssi` on
`tests/m5_pr7_ssi.rs`'s cutting plane × certifiable wall, both
translated along x, refuses `FootPointInconclusive` in limb 1's
certified foot points (`ssi/certify.rs` `nurbs_limbs`, through
`NurbsSurface::project_from_seed`):

- a km-scale pair at the default ε refuses with `last_distance`
  1.27e-13, on the merge base and on the PR head alike;
- at ε = 1e-9 every translation from 1e4 m to 3e5 m refuses this way
  on the PR head. On the merge base the march lost its branch first
  (`StepRefinementFailed`) from 3e4 m, which hid it.

The march no longer answers first at these scales, so the absolute
`PROJECT_EPS_POINT` is now the first refusal a far plane × wall pair
meets.

## Re-homed from FLUX to KNOT (2026-10-10)

(FLUX orchestrator) FLUX measured 125.5 budget points against 30 and was cut on its priority seam: FLUX kept the curved closed-form arms. KNOT collects the spline, net and fit doors in `geom-core` and `geom`: refinement inside an enclosure, the net-state reads, the NURBS derivative and projection doors, and the fit's refusals and solves. The id and the body above are unchanged; the move may have set `priority`, `cost` or `status` in the header.

## A model-scale witness (plane × spline rim fork, 2026-10-16)

The plane × spline rim fork's designers met this at ordinary scale.
They filed it here rather than as a new item, because the mechanism
is this one.
- With the loft door switched to `OnPair` or `Intersection`, f64 rows
  refuse `PlaneNurbs(FootPointInconclusive { last_distance ≈ 1e-13 })`
  through limb 1's certified feet (`crates/geom-brep/src/ssi/certify.rs:644`,
  `NurbsSurface::project_from_seed`): the strip loft and the translated
  arc prism (3 rows in the other designer's run; also listed in
  `work/ssiedge/plane-nurbs-certificate-refuses-at-rest-rows-of-lofts-and-sweeps.md`).
- A foot coincident to ~1e-13 m is four orders inside ε. The Newton
  loop (`crates/geom/src/surfaces/projection.rs`) accepts it only at
  `dist <= PROJECT_EPS_POINT` (1e-13, `crates/geom/src/projection_policy.rs:137`)
  or on the cosine test. At that distance the residual direction is
  rounding noise, so the cosine test cannot pass, and the 32-iteration
  budget expires on a converged foot.
- So the refusal is the stop criterion's, not a miss. A residual
  already decided Zero against the band at that distance needs no
  orthogonality.

## 2026-12-15 — deleted by ONEROUND's `oneround/loop-stops`

`PROJECT_EPS_POINT` is gone with both of its exits (coincidence and
stagnation). A projection settles on the cosine or where an iterate
repeats, and otherwise stops short at its budget, naming the stop
(`geom::ProjectionStop`) and carrying its best iterate
(`NurbsSurface::stopped_at`, `NurbsCurve3::stopped_at`). Each consumer
reads that at its band, listed in the unit's PR. The sectarms foot rows
record what moved (a kilometre-scale sphere × strip and plane × bump now
certify where they refused). The m8_4 seam fixture scaled to 1024 m in
this row was not re-run. Left open for KNOT to close.

## 2026-12-18 — the review's design round (ONEROUND `oneround/loop-stops`, PR 9446)

The state the 2026-12-15 section described changed after the review: a
repeat no longer settles and the cosine test is gone. The projectors now
form the residual locally (on the control net translated by `−P`), hold
no tolerance, stop on their own progress (a zero step, a repeat, the
budget, a degenerate step) and hand back their best iterate with its
distance and the residual along the curve or surface; one reading door,
`geom_brep::stopped_foot`, reads that at the caller's band. Local forming
is what carries the kilometre poses now: on the head the guard row
(`implicit_chart_section::a_sphere_cuts_the_strip_a_kilometre_out_in_the_same_two_arcs`)
and the frontier row
(`plane_nurbs_readings::the_plane_reads_the_kilometre_poses_through_its_foots_own_stop`,
1000 to 4000 m) pass, and the sphere-and-strip seed a micron off the
strip reads a branch at 300 and 1000 m. Left open for its program.

## Closed (2026-12-24, tracker clean-up): fixed

`PROJECT_EPS_POINT` is gone from the tree. `crates/geom/src/projection_policy.rs` holds no absolute tolerance: the foot search stops on its own progress and the residual is read at the caller's band (`geom_brep::stopped_foot`, PR 9446). The section above records the km rows passing; what it left open went to the programs it names.
