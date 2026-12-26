---
id: a-reader-of-a-pose-is-told-in-prose-when-apart-and-a-rootless-isolated-may-differ
kind: issue
title: A reader of a pose has only prose to say when Apart and an Isolated with no root on the run may be told apart
status: open
opened: 2026-12-26
priority: P3
cost: M
---


Found by the review of PR 11260 (S1). `Pose`'s doc (`crates/geom-brep/src/curve_face/pose.rs`) says
that the two are one answer, and takes a paragraph to say why topo's planar lane and its curved arm
may yet branch on which. Nothing stops the next reader from doing it wrongly.

**Looked at**: one accessor on `Crossings`, "the run is off the surface", true of `Apart` and of an
`Isolated` with no meeting. The planar lane's conic arm (`crates/topo/src/boolean/reduce.rs`) could
take it. The shared face reading (`crates/topo/src/boolean/face_reading.rs`, `face_crossings`) cannot
as it is: it hands `Apart` on as `SpanVerdict::Miss`, which the planar lane refuses as a class that
its answer was checked against, and a spline reaches it with no root on the run. So the verdicts
below it have to say one thing first (`Miss` and `NoInterior`), and the record of the ends that the
second way reads goes with it.

**Closes when** no reader outside `curve_face` matches `Pose::Apart` to tell it from an `Isolated`
with no meeting, and the paragraph is gone.
