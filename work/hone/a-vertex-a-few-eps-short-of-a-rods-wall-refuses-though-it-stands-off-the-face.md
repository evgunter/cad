---
id: a-vertex-a-few-eps-short-of-a-rods-wall-refuses-though-it-stands-off-the-face
kind: issue
title: A vertex 3ε or 9ε short of a rod's wall, above the rod's top, refuses VertexFaceRead::Curved though the face does not reach it
status: open
opened: 2026-12-28
priority: P2
cost: M
---

An arc in a wedge that ends 3ε or 9ε short of a rod's wall, **above the rod's top**, so on neither its wall nor any other
face of it. The union and the subtraction both refuse at the vertex, on `VertexFaceRead::Curved`. At 0, 0.5ε and 30ε
short both build. Measured at `f64`, ε 1e-9, on df85d2461ec (PR 11934).

The vertex is read against the wall's whole cylinder and lands in the band's gap. Whether the face reaches the vertex is
not asked, though it settles the matter. The planar twin is
`work/hone/a-vertex-near-a-tilted-faces-carrier-but-w-from-its-face-refuses-vertex-on-face.md`, where the read is traced
and a next step written. A cure there should be held against this pose too.

**Done when** the pose builds at 3ε and 9ε, and a vertex that far from the wall *within* the face's height still refuses.
