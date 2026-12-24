---
id: a-thin-elliptic-wall-refuses-to-mesh-with-a-folded-triangle
kind: issue
title: An elliptic cylinder's wall a hundred times wider than it is thick refuses to mesh as a folded triangle, at any target
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `lathe/oblique-arcs`, which let an arc extrude along any vector.

`mesh::tessellate` refuses `FoldedTriangle` on the wall of an arc of radius
1 extruded along `(10, 4, 0.1)`, half a degree above its sketch plane: the
wall's section has the semi-axes 1 and 0.0093. The body is finished, its
census is clean and its volume is its closed form. Seen on every arc of an
obround, a rounded rectangle, a plate with a side drawn in and a disc, on
either side of the plane, at targets of 1e-2 and 1e-3 and at ε 1e-6, 1e-9
and 1e-12. The same shapes along `(-3, 2, 0.65)`, a section of 1 by 0.18,
mesh.

A finer target does not help, so the target being wider than the section is
not the cause. The section's sharpest radius of curvature, `b²/a`, is 9e-5
there; `an-ellipses-chord-step-is-finer-than-its-sag-needs` reads the same
end of the section.

## Done when

The obround along `(10, 4, 0.1)` meshes closed within its target.
