---
id: three-cone-poses-have-no-section
kind: issue
title: Three cone poses have no section: two cones through one apex, two of one aperture on parallel axes, and an apex touching a torus off its axis
status: open
opened: 2026-12-23
priority: P3
cost: H
refs: [the-cone-poses-read-elsewhere-have-no-germ-frame]
---

## What

`crates/geom-brep/README.md:298` lists them as not built.
`intersect::route`'s cone × cone note
(`crates/geom-brep/src/intersect.rs:334`) says the same of the first
two. Their germ frame is
`the-cone-poses-read-elsewhere-have-no-germ-frame`, and a crossing
tangency with a sphere is
`a-cone-sphere-tangency-beside-a-crossing-refuses-at-the-pose`.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

Each pose has its section in closed form or by the march, or the page
says why it cannot.

- 2026-12-23 (`sectcone/elsewhere-cone-poses`): the second pose has its
  section. Two cones of one aperture on parallel axes meet in one
  plane's conic (`pair_section/cones.rs` `parallel_plane`), which the
  value reads elsewhere (`ClosedDoor::ConeConeParallel`) and its door
  lists for the Boolean (`ClosedDoor::on_the_value`): an ellipse or a
  circle a loop, a parabola or a hyperbola with no carrier. The README
  line drops it. Two remain here: two cones through one apex, and an apex
  touching a torus off its axis. The parallel pose's Boolean stops are
  `a-cone-seam-parallel-to-the-partners-generator-pierces-unsettled` and
  `two-cones-of-one-aperture-meet-in-an-open-conic-that-carries-nothing`.

## Evidence: import meets the first pose (2026-12-24, branch `importgate/polygon-bends`)

A bend of a polygonal bar out of the first bend's plane can turn a side
into two cones through one apex, tangent along it. No body of ours states
it; a hand-written file does. STEP import reads the ruling itself, before
it asks the section (`geom_brep::shared_ruling`), and only for a printed
straight edge.
