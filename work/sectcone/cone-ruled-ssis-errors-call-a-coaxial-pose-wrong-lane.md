---
id: cone-ruled-ssis-errors-call-a-coaxial-pose-wrong-lane
kind: issue
title: cone_ruled_ssi's doc says a coaxial pose is WrongLane, where a coaxial wall's or cone pair's pose is read there as any other
status: open
opened: 2026-12-28
priority: P3
cost: E
---

Filed by `sectcone/coaxial-cones-circle` (PR 12016's review, a style note).

`crates/geom-brep/src/ssi.rs:4143-4145`, `cone_ruled_ssi`'s `# Errors`, says
"a coaxial or common-apex pose, the closed forms', is `SsiError::WrongLane`".
That holds for the poses the cone pair reads elsewhere (`ConeRead::Elsewhere`:
a sphere centred on the cone's axis, two cones through one apex, two of one
aperture on parallel axes). A cylinder on the cone's axis (on main), and since
PR 12016 two cones of two apertures on one axis, are `ConeRead::Pose`s whose
circles are the pose's own closed form (`ConeRuledPose`'s `coaxial_circles`),
and the door goes on to `cone_ruled` and `past_the_gap` for them as for any
other pose.

The fix is the one sentence. It was left out of PR 12016 because an edit to
`ssi.rs` puts every test in `ssi` and its submodules under the speed bar for
tests a diff edits (`scripts/check-fast-set-times.py`, 0.25 s), and three of
them stand over it on main (CI 52375242853: `a_section_on_shorter_spans_is_proved_again`
0.35 s, `the_chain_covers_joins_and_grades_each_window_over_random_polylines`
0.53 s, `a_branch_on_shorter_spans_is_banked_with_its_own_tube` 0.62 s). Fold
it into the next PR that edits `ssi.rs` for its own reasons.
