---
id: a-trim-edge-close-beside-a-crease-leaves-it-no-mesh-point
kind: issue
title: a trim edge close beside a crease leaves the crease no point inside, and a curved one refuses its mesh
status: open
opened: 2026-12-23
priority: P2
cost: M
---

A crease's own points are held clear of the trim polygon (`crates/mesh/src/trimmed.rs`, `lay`: a node whose `BOUNDARY_CLEARANCE` box, 1/16 of its step, meets a side is not laid). Where a trim edge runs along the crease inside that box, every point of the crease goes, and the crease is one link from boundary to boundary. If the surface is curved along it, no triangle on the link meets δ, no refinement round lays a point there, and the face refuses `CertificateExceeded`. That is typed, and it is not a wrong mesh.

Driven: a spline barrel closed in `u` (a rounded square 2 m across, bulging 1.15 times at mid-height), cut across its seam, less a half space whose plane runs up the wall `y` off the seam. The seam is a crease of the net the mesher reads (`FaceBounds::lay`).

| y | δ 2e-2 | δ 5e-3 | δ 1e-3 |
| --- | --- | --- | --- |
| 1e-3 | refuses, bound 0.375 | refuses, bound 0.375 | meshes |
| 5e-3, 2e-2, 6e-2 | meshes | meshes | meshes |

A wall's own crease should meet the same limit, read from the code and not driven.

A seam at which the net is C¹ needs no crease at all, if the triangle's bound charged the derivative's rounding jump there; that would retire the case for a seam, and serves `the-crease-arms-retire-once-no-carrier-carries-a-c0-knot`.
