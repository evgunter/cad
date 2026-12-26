---
id: an-arc-freshly-placed-to-the-start-is-shaped-to-another-point
kind: issue
title: An arc freshly placed to the start is shaped to another point
status: closed
closed: 2026-12-26
priority: P3
cost: E
opened: 2026-12-24
---


`Site::place` (`crates/viewer/src/sketch.rs`) shapes a leg to the
coordinates its closure `point` answers. Where the leg's end is
`Target::Start` and no step's end is kept, that is the point a placed leg
would have run to, not the chain's start. A fresh `Center { p: Start }` is
therefore given a centre midway to that other point, so its two radii
differ and it refuses. This is an arc with no direction bound
before it: off a bound one, the direction and the end give every number
(`Site::determines`), and neither the fault here nor the one below
arises.

Answering the start there makes a fresh centre build, and then
`pane::profile::tests::review_no_form_change_is_refused_where_a_fresh_placing_builds`
fails: an arc whose target is switched from a point to the start keeps the
centre it was written with, which is not level between the new ends, and
that switch refuses where a fresh one builds. So the fix also has to say
when a kept number gives way.

## Closed

Both halves reproduced. A fresh leg is shaped to the end it is given
(`Site::at`). A number that a step keeps gives way only where the step itself
does not build with it, and as few kinds of number as let it build
(`GivesWay`). An argument that an expression drives never does, nor does a
number of an arc that keeps its mode and the form of its end, unless a bound
direction rules it out.
