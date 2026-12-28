---
id: a-mirror-checks-the-box-where-its-source-frame-holds-the-image
kind: issue
title: A mirror checks its image against the session box in its source's frame, refusing an in-box image of a body far from the plane as OutsideSessionBox
status: open
opened: 2026-12-01
priority: P2
cost: M
---


Found by `formwords/chart-past-rounding-reach` while building a far
mirror row.

A `Mirror` computes in its source's frame (`crates/editor-core/src/eval/wire.rs`
`wire_mirror`, near line 3253):
- it reads the plane into that frame (`plane.read_into(body.frame(), …)`);
- it moves what the source holds by the reflection there
  (`body.holding().moved_by(&Isometry::Improper(reflection), tol)`);
- only then does it frame the image with the source's frame
  (`Framed::held(image, body.frame().clone()).asked_where_it_stands`).

`moved_by` refuses `NotFinished { OutsideSessionBox }` on the image as it
stands **in the source's frame**. A body placed `c` out from the mirror
plane reflects there to about `−2c` from its own origin, while the image
stands inside the box in the space.

Probe at ε 1e-9: a world datum (no mates) and a cube of side 100 placed
by values, mirrored across the datum's `yz` (the plane `x = 0`). Every
image is inside the box:

| cube's `x` | mirror |
|---|---|
| [400, 500] | builds |
| [500, 600] | `OutsideSessionBox`, margin −100 |
| [650, 750] | `OutsideSessionBox`, margin −400 |
| [800, 900] | `OutsideSessionBox`, margin −700 |

The margin is `2·(centre) − 1000`.

The fix should ask the box where the image stands
(`asked_where_it_stands` already does), not where the source's frame
holds it. Alternatively, it could compose the reflection into the
frame rather than into the held body.

## Read 2026-12-26 (nothing run)

Can `wire_mirror` just drop `moved_by`'s ask, since `asked_where_it_stands`
asks again? Not alone, for two reasons.
`Framed::asked_where_it_stands` (`eval/framed.rs`) asks only where the frame has
a map; a body in its space's own coordinates (`Frame::Own`) is asked nothing
there, so for it `moved_by`'s ask is the only one.
And `moved_by` goes through `finish::moved_and_asked`, which also completes the
rows a reflection leaves owed (`Owed::Whole`) before it asks
(`asked_after_isometry`). The completion must stay.
So the fix by the box needs a door in `topo` that maps and completes, and takes
the frame's motion to ask under (`FinishedBody::asked_at` is that question for a
finished body), with the identity where there is no map. `FinishedBody::moved_by`
offers no such split today.
