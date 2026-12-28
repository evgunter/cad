---
id: an-operands-cusp-corner-on-a-face-of-the-others-refuses-as-a-spike
kind: issue
title: A corner of no angle, where a round wall touches a flat one, refuses every operation whose other solid comes to it
status: open
opened: 2026-12-28
priority: P1
cost: H
refs: [a-material-crescent-tangent-line-builds-two-coincident-cusp-edges, subtracting-a-slit-tool-resting-its-floor-on-a-face-escalates-sector-straight]
---

A round peg in a pocket touches one wall along a line. Where the line ends, the pocket's floor has a corner of no
angle: the wall's side and the peg's arc leave it along one direction. The body is valid. An operation that reads that
corner refuses, whatever the answer would be:

    Escalated { decision: Corner(Straight { full_circle: false }), predicate: SectorRead::Straight }

with a margin of the size of the arm (0.7 m), so no smaller tolerance and no smaller box helps. `sector_shape`
(`crates/geom-brep/src/sector_shape.rs`, rung 3) takes an angle near 0 or 2π between two distinct edges as a spike.
Which of the two it is, is decided by how the edges bend, which it is not handed.

**Measured** (`crates/sweep/examples/touch_after.rs` on `boxfinish/probe-cusp-corner-operand`): a
frame `[-2,2]²` with the hole `[-1,1]²`, z 1 to 2, a lid over it to z 3, and a peg of radius ½ about (0.1, 0.5) in the
hole. With the peg about (0.1, 0.1), touching nothing, all 17 build.

| then | |
|---|---|
| united with a block that fills the hole; or fills it and more; or with a plate flush under the lid | refuses |
| in common with, or less, a slab that ends in the lid's underside | refuses |
| less a half space that ends in the line of touch, or in the wall | refuses |
| a slab less it, and a plate less it | refuses |
| any that crosses the peg between floor and lid, or goes past both | builds |

With the peg's seam on the line of touch, or a peg that touches two walls, the slabs that cross it between floor and
lid refuse as well, at `Coincidence(Sectors)`.

The cuts leave material in the crescents and need
`a-material-crescent-tangent-line-builds-two-coincident-cusp-edges` too. The first and the third row of the table do
not: their answers have no crescent, or a void one.

**Done when** the block that fills the hole builds, and the slab that ends in the lid's underside, by a corner that is
read with its edges' bends.
