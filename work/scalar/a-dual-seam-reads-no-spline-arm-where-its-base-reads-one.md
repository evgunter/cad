---
id: a-dual-seam-reads-no-spline-arm-where-its-base-reads-one
kind: issue
title: A dual's seam class reads no spline face's arm (classify_seam through T::nurbs_lane), so it reads smooth or escalates where its base reads transverse
status: open
opened: 2026-12-13
priority: P2
---


Found by `a-dual-pierces-a-spline-face-on-the-value-channel`'s sweep,
2026-12-13 (the shape: a reading reached through `T::nurbs_lane()` at
the build's scalar, so a dual refuses or reads less where its value
would decide).

## The finding

`topo/src/pcurves/mint.rs` `seam_reading` hands `T::nurbs_lane()` to
`geom_brep::classify_seam` (`dihedral.rs`), whose `seam_face_reading`
reads a spline face's lower arm through
`curvature_arm.rs` `chart_curvature_arm(lane, ..)`: the lane's `f64`
arm, entered by `T::from_computed`, or poison where there is no lane.
At a dual the holder is empty, so the arm is poison and, as
`props.rs`' `AtRestPolicy::nurbs_lane` says, the seam "reads smooth or
escalates, never transverse". The seam's class is a selection (smooth,
transverse, knife), which DL5.3 gives a dual on its value: where the
base build reads a spline seam transverse, its dual escalates or reads
otherwise (DL1).

The pierce's arm now has a value-channel door,
`geom_brep::ScalarLanes::chart_arm`, which a dual forwards to its base.
`chart_curvature_arm`'s `from_computed` is also on
`lever-arms-read-as-f64-bounds-still-enter-lever-t`.

## What is owed

Read the seam's spline arm (and the wedge it decides) on the value
channel, so a dual's seam class is its base's; then `seam_reading`
takes no lane. `SeamFace::Spline`'s `uv` is held at `T` (`dihedral.rs`
`SeamFace`): whether that chart point is a place (DL5.2) is to be read
too. Not measured: no row was run that shows a dual's seam class
differing from its base's.
