---
id: offset-axial-classify-reads-a-stored-origin-against-the-body-axis
kind: issue
title: offset_axial's classify reads a stored origin against the body's axis, and decides tilt and centre one at a time
status: open
opened: 2026-10-07
priority: P2
cost: M
refs: [cylinder-offsets-read-at-a-stored-origin-off-the-reach]
---


## What

`classify` (`crates/topo/src/offset_axial.rs`) admits a carrier as axial on
two separate decisions, both read at the carrier's STORED origin: the
sine of its axis against the frame's (`offset_axial_alignment`), and the
origin's distance from the frame's axis (`centre_on_axis`).

The sine is levered at the reach of the scope from that origin
(`frame.region.reach_from(origin)`), with a straddle row, so a carrier
that stands off the axis at the body is no longer accepted because its
origin happens to sit on it. Two things are left.

- **A coaxial wall whose origin is stored far along the axis refuses.**
  A tilt far under the band at the body is levered at the origin's whole
  distance, and `on_axis(origin)` moves by the same amount, so the wall
  reads `TogetherNotAxial` or escalates. The stored origin is any point
  of the axis, so it should not matter.
- **Two readings in the band add up.** Tilt and centre can each sit just
  inside the zero band, so the `Wall`, `Generator`, `Ball` or `Torus`
  served stands up to about 2ε off. `latitude_posture` does the same with
  `centre_on_axis` and `OffsetAxialRead::LatitudeTilt`, and
  `latitude_circle` mints from it.

`mint_carrier`'s cylinder seam line reads `frame.radial(*origin)`, the
seam line's stored origin again, for the direction it is translated
along.

## The shape of a fix

Read each carrier at the foot of the scope's own points on its axis
(`geom_brep::Reach::foot_on`), never at the stored origin. Decide the
served verdict on one margin with both terms, as `decide_across`
(`crates/geom-brep/src/intersect.rs`) and `carrier_cyl_reach`
(`crates/topo/src/boolean/carrier_eq.rs`) do: the zero side on
`|datum| + tilt·lever`, a definite side on the datum shrunk toward zero
by the tilt, and the tilt row kept only to route. A cone's apex and a
sphere's centre are fixed points, so for them only the second half
applies.

Read, not probed: no row has been built for either half.

## Merged from offset-axial-decides-alignment-and-centre-one-at-a-time

The second half above, found by the sweep of the TANG unit that closed
`cylinder-axis-rows-decide-tilt-and-gap-one-at-a-time`.
