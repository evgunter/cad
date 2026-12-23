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
