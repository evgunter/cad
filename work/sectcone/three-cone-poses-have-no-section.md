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

## Evidence: the second pose is a swept bar's joint (2026-12-24, branch `importgate/polygon-bends`)

Two bends of a polygonal bar turn on parallel axes, so a slanted side
sweeps two cones of one aperture there, tangent along the side. STEP
import needed that ruling, and the first pose's for a bend out of the
first one's plane. It reads the ruling itself, before it asks the section
(`geom_brep::shared_ruling`), and only for a printed straight edge. The
section still answers neither pose.
