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

Rows: `presentation_rows/rim_read_on_rows.rs`, and on bodies `crates/sweep/tests/a_cap_is_parted_from_a_wall_its_rim_is_tangent_to.rs`.

## Not covered

- **A valid partner that comes into the part between the straight edge and the rim read on** is off the face and not off what is presented. It splits, as before.
- **A corner of two curved edges**, one of them tangent to the wall, and one on a face that is no plane. No body has been traced to either.
- **A straight edge that goes on along the rim's tangent**, as a slot's end does into its side: `a-slots-end-against-a-wall-that-touches-it-there-is-read-by-no-presentation`.
- **One pair of the tangent rods' union** at tilts (0.45, 0.5), the plane 1v5 against the cylinder 8v7 at 10v1, is refused with the reading as without it. The rim is read on and bends off the wall, its sine across 1. What stops it is that no fact holds the side (`injective::held_to_facts`): tier 3 keeps none there of the plane's rim 12v1. The rim leaves 0.05 rad, the difference of the tilts, from the wall's own edges 16v3 and 19v1, which run straight through the vertex. The two cylinder walls at that vertex are refused too, at every tilt tried.
