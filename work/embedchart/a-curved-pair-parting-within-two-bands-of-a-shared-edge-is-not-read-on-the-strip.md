---
id: a-curved-pair-parting-within-two-bands-of-a-shared-edge-is-not-read-on-the-strip
kind: issue
title: the strip grows only plane faces to line edges: a curved pair parting within 2·K·ε beside a shared edge is routed without it, and refuses where a plane pair certifies
status: open
opened: 2026-12-06
priority: P2
---


## Finding (embed/wedge-clears, 2026-12-06)

`injective::strip` (`crates/topo/src/injective.rs`) grows a piece to
hold the shared edge only on a plane face whose shared edge is a line
(`strip_rect`). On any other pair the routed cells are asked on their
own rectangles, where a piece holding no shared cell is presented with
no zero and signed by the separator's value against the band. So a
curved pair that parts within `2·K·ε` beside the edge it shares, as
the plane sliver does at 19.9ε, would refuse where the plane pair now
certifies: the limit the unit states.

No body measured it. The one tried, a flat cone on its base (the
triangle `(0,0) (R,0) (0,h)` revolved a full turn), does not build in
the range that matters:
- `h = 19.9ε` and `20ε` at `R = 1` and `R = 10`: the profile refuses,
  `LoopOrientation` escalates (the triangle's area is in the band);
- `R = 10`, `h = 25ε`: the revolve refuses,
  `DescriptionUncertified { NoGeneralLane { chart: Cone, carrier: Line } }`.
At `R = 1, h = 25ε` it builds; as built it holds at its root, and
turned it refuses on its budget on main and head alike (see
`main-convicts-a-flat-cone-on-its-base-of-crossing-where-its-faces-part-within-the-band`).
Those two build failures are not this row's.

What a curved strip would need: the shared edge's chart box on each
face (the rows' `chart_box` over the span, on the copy nearest the cell
on a periodic axis; a closed shared curve spans the whole periodic
axis), and a body whose verdict rests on it.
