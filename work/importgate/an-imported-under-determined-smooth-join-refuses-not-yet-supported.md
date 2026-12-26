---
id: an-imported-under-determined-smooth-join-refuses-not-yet-supported
kind: issue
title: An imported smooth join the must-carry rule answers with the pair refuses not-yet-supported
status: open
opened: 2026-11-18
priority: P4
cost: M
---



Found by `importgate/build` (the build that makes every imported edge's
carrier by the kernel's own constructions).

## What

A native body whose smooth join the must-carry rule reads
under-determined stores the join as its conventional pair (D2, C7;
`geom_brep::reask_pair` answering `OnPair`). Before the build, the import
adopted that join by certifying the file's printed curve against the
pair. The build constructs no carrier from the file's curve, and the
kernel has no construction of a tangency its two surfaces under-determine
(the relative normal curvature across it is not certified apart from
zero), so `crates/step-import/src/adopt.rs` (`must_carry_rung`'s
`Some(Ok)` arm in Phase C) refuses the edge as
`StepImportError::NotYetSupported`, naming the lane "the construction of
an under-determined smooth join (D2's conventional pair, C7)".

`crates/step-import/tests/a_smooth_join_imports_by_the_must_carry_rule.rs`
(`a_bore_join_round_trips_as_the_rule_describes_it`) pins it: the torus
ring with a bore at margin ε/2 exports and refuses on re-import, where
the jet-determinate margin round-trips as a `TangentIntersection`. No
file of the wild or own corpus states such a join (the census at that
head: 130 tangent circles and 101 tangent lines, all built and
certified).

## Narrowed, 2026-12-24

A join that is a row of both its walls' charts imports as that row, with no
class asked (`crates/step-import/src/build.rs`, `shared_row`). The ring
above round-trips at every margin, under-determined and in band
(`a_bore_join_round_trips_whatever_its_bend`). The carrier is the printed
one, certified on both walls, and not one that the kernel constructs.

A line in a plane is that plane's row whichever way the file runs the
plane's axes. A file that turned them off the edge was one that refused: the
extrusion of a line into an arc 3 to 10 ε off tangent, exported, with the
reference direction of every `PLANE` turned by 0.3 rad. It imports as the
same body
(`crates/step-import/tests/a_joint_a_hair_off_tangent_round_trips.rs`,
`an_extruded_joint_reads_back_whatever_way_its_planes_axes_run`).

What is left is an under-determined smooth join along a curve that is a row
of neither chart, or that touches a spindle torus, whose chart has no rows
(`a-spindle-chart-has-no-pcurve-lane`). No file is known to hold one of
these: none was found by search, and no body was built to make one.
