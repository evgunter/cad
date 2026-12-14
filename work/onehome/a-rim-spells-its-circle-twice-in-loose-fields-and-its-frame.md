---
id: a-rim-spells-its-circle-twice-in-loose-fields-and-its-frame
kind: issue
title: A Rim spells its circle twice: public centre, axis, radius and seam beside the frame it holds
status: review
pr: 8873
branch: onehome/one-spelling-chores
opened: 2026-12-01
priority: P2
cost: C
refs: [curve3-circle-squares-its-callers-frame]
---

## What

`topo::rim_wedge::Rim` (`crates/topo/src/rim_wedge.rs:63`) keeps its circle twice. Its public fields `center`, `axis`, `radius` and `u_ref` (`:65`–`:71`) sit beside the private `frame` it was read from, and `Rim::circle` builds on the frame. A reader of `rim.center` or `rim.u_ref` reads the same circle by a second spelling. Nothing keeps the two in step but the two constructors, `Rim::on_frame` and `Rim::about`, which fill both.

Found in review of PR 7986 (Q7).

## Shape

One spelling: the frame and the radius. The centre, axis and seam are read off the frame where a reader needs them (`frame.origin()`, `frame.axis_unit()`, `frame.u_ref()`), and the public fields go.
