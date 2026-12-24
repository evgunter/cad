---
id: a-caps-corner-of-a-straight-edge-and-a-tangent-rim-leans-out-of-the-wall
kind: issue
title: A flat cap's corner of a straight edge and a rim tangent to the other face's wall is read as a quadrant that leans out of the wall, so no cell parts them
status: open
branch: embedgate/cap-rim-read-on
opened: 2026-12-24
---


## Finding

Two unit rods crossed at right angles, each cut off flat at the node. `A ∖ B` leaves half of `B`'s cap: its corner at the node is a straight edge going into `A` and a rim tangent to `A`'s wall, bending inward. The two faces meet at the node alone.

`present` reads that corner as a quadrant, and beside a curved edge a quadrant's axis leans past the edge's tangent by 1/16 of the other axis (`injective::LEANS`). The tangent lies in the wall, so the leaned axis leaves it, by a sine of 0.062 at every width of cell from 1e-9 to 0.6. Order one reads the two axes on two sides of the wall, order two asks the edge's bend along an axis that is not the edge, and the pair splits to its depth floor.

Diagnosed on `origin/embedgate/reflex-measure`, `probes/reflex-corners-at-the-gate/` (reading F).

## Fixed (`embedgate/cap-rim-read-on`)

Where the quadrant does not part the pair, the rim is read on past the corner along its own form (`injective::rim_read_on`), and at order two by its bend (`tangent_at`), held to tier 3's side of the rim. The straight edge has to be decided onto the face's side of the rim read on, all over the rectangle, so the presentation holds the whole of the face's part of the cell.

Rows: `presentation_rows/rim_read_on_rows.rs`.

## Not covered

- **A valid partner that comes into the part between the straight edge and the rim read on** is off the face and not off what is presented. It splits, as before.
- **A corner of two curved edges**, one of them tangent to the wall, and one on a face that is no plane. No body has been traced to either.
