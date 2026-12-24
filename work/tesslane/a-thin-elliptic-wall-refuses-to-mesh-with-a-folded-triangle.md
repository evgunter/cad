---
id: a-thin-elliptic-wall-refuses-to-mesh-with-a-folded-triangle
kind: issue
title: A leaning arc's wall refuses to mesh as a folded triangle where its section's sharpest radius is well under the target
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `lathe/oblique-arcs`, which let an arc extrude along any vector;
the condition measured by PR 10812's review.

`mesh::tessellate` refuses `FoldedTriangle` on an elliptic cylinder's wall
where the target is much coarser than the section's sharpest radius of
curvature, `b²/a`. An obround of radius 0.5 extruded along `(10, 4, 0.1)`,
half a degree above its sketch plane, has a section of 0.5 by 0.0046 and a
sharpest radius of 4.3e-5. It refuses at targets of 1e-2 and 1e-3, and
meshes closed at 1e-4, 3e-5, 1e-5 and 3e-6
(`a_round_section_is_read_by_how_the_file_writes_it`,
`a_thin_leaning_wall_meshes_at_a_target_near_its_sharpest_end`). The body is
finished, its census is clean and its volume is its closed form throughout,
at ε 1e-6, 1e-9 and 1.37e-12.

The sharpest radius is the arc's own by the square of the sine of the
vector's angle to the plane, so a coarse target meets it at quite ordinary
leans: the obround refuses from 4.6° above the plane at a target of 1e-2 and
from 1.4° at 1e-3, and a plate whose corners have a radius of 0.05 refuses
from 10° at 1e-2.

`an-ellipses-chord-step-is-finer-than-its-sag-needs` reads the same end of
the section.

## Done when

The obround along `(10, 4, 0.1)` meshes closed within a target of 1e-2, or
the refusal names the target as the thing to change.
