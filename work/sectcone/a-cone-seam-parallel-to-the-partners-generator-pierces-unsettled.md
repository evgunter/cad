---
id: a-cone-seam-parallel-to-the-partners-generator-pierces-unsettled
kind: issue
title: A cone's seam parallel to a generator of the partner cone pierces it unsettled: two cones of one aperture on parallel axes refuse CurvedPierceUnsupported
status: closed
opened: 2026-12-23
priority: P2
cost: M
refs: [the-cone-poses-read-elsewhere-have-no-germ-frame, three-cone-poses-have-no-section]
closed: 2026-12-27
pr: 11982
branch: boxfinish/a-line-parallel-to-a-cones-generator-has-its-root
---



Filed by `the-cone-poses-read-elsewhere-have-no-germ-frame` (branch
`sectcone/elsewhere-cone-poses`).

Two cones of one aperture on parallel axes (or antiparallel ones) have the
same set of generator directions, up to sign, so every ruling of one is
parallel to a generator of the other. A cone face's seam is such a ruling,
and where it crosses the other cone's wall the line × cone pose reads it
parallel to a generator (`geom_brep::curve_face::pose::line_cone_read`,
`ConeRead::Parallel`): the quadratic's lead coefficient is zero, one root
of a linear equation, and the root lane does not answer it
(`crates/geom-brep/src/curve_face/line_quadric.rs:929`,
`Unsettled::Degenerate`). The edge's pierce of the face then refuses at
the curved lane's frontier (`crates/topo/src/boolean/reduce.rs:3337`,
`BooleanError::CurvedPierceUnsupported`).

Since that unit the section value lists the pair's plane conic through its
door (`geom_brep::ClosedDoor::on_the_value`, `ConeConeParallel`), so the
join would order the germs of an ellipse by foot; the pierce refuses
first. Measured on the unit's head at the default ε, in place and moved off
every frame, both orders, ∪ ∩ ∖: two 45° cones facing each other, one's
apex `(0.3, 0, 0)` off the other's axis and both inside the other (their
walls meet in an ellipse), and two countersinks of one 45° tool `1.2`
apart in one plate (a hyperbola): every run refuses
`CurvedPierceUnsupported`. Pinned by sweep
`the_cone_poses_read_elsewhere_build_through_their_door::two_cones_of_one_aperture_on_parallel_axes_refuse_at_a_seams_pierce`.

The line × cone lanes are GERM's ground (the cone's operand root lanes);
the fix is the linear root of a line parallel to a generator, its
crossing read where the residual's slope along the line is decided.

## Done when

A seam parallel to a generator of the partner cone pierces its wall at
the linear root, and the facing cones of the row above build every op in
either order, held to an oracle; the countersinks then stop at their
hyperbola (`two-cones-of-one-aperture-meet-in-an-open-conic-that-carries-nothing`).

## Closed 2026-12-27

A line that goes one way across a cone has its root there, parallel to a generator or not
(`a-line-parallel-to-a-cone-generator-has-no-root-lane`). The two facing cones build every op in both orders, in
place and moved (`two_facing_cones_on_parallel_axes_build_every_op_in_either_order`). The two countersinks get past
the pierce and refuse `GermSectionOpenConic` at their hyperbola, which is
`two-cones-of-one-aperture-meet-in-an-open-conic-that-carries-nothing`.
