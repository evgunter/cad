---
id: a-union-of-a-grooved-plate-and-a-frame-on-it-refuses-its-names
kind: issue
title: A union of a plate whose groove just reaches its top and a frame standing on it refuses its names in both orders
status: open
opened: 2026-12-26
priority: P1
cost: M
---

## What a user meets

- The plate `[0,8] × [0,6] × [0,1]` less a groove from below whose tip just reaches its
  top along `x = 3`: the section `(2,-1) (4,-1) (3,1)` in x and z, over all of y.
- The frame `[0,8] × [0,6] × [1,3]` less the hole `[1,7] × [1,5]`, standing on the
  plate.

Their union refuses in both orders: the names stop at a vertex that "lies on a seam
between two faces of one operand" (`SeamVertexShape::OneOperandSeam`). The same body
made as one block with a pocket, met with the groove's outside or cut by the groove,
names once
`a-groove-that-reaches-a-pockets-floor-refuses-its-names` is cured.

Found while measuring that cure: it refuses so in all 180 scenes of the family (square
and round holes, four widths, grooves askew by 0°, 20° and −35°, three poses of the
scene), before the cure and after it alike.

P1: plain blocks, and no order of the members gets round it.

## Why

Read off the shape, and not traced. Beside the hole the frame closes the groove's roof
from above, so the tip there is an edge between the plate's two slants, a seam of one
operand. Inside the hole the plate's top is parted along the tip. The seam ends where the
hole's rim crosses the tip, and the naming reads such an end only where the boolean
classified something of the seam or a cut fused its tool there
(`name_boolean_vertices`, `crates/editor-core/src/names/emit_topo.rs`). N2 says that a
seam through such a vertex is one of its lines.

## Done when

Both orders name, with one table, over the family above.
