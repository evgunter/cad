---
id: a-curved-pair-parting-within-two-bands-of-a-shared-edge-is-not-read-on-the-strip
kind: issue
title: the strip grows only plane faces to line edges: a curved pair parting within 2·K·ε beside a shared edge is routed without it, and refuses where a plane pair certifies
status: closed
opened: 2026-12-06
priority: P2
closed: 2026-12-20
pr: 9676
branch: embedchart/curved-strip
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

## Closed by `embedchart/curved-strip` (2026-12-20)

Taken onto EMBEDCHART's slate on the user's ruling of 2026-12-18. Its
first body was the lens's cause A
(`exits-behind-the-lens-once-its-pencil-reads-it`): twelve routed asks
beside a crease arc of two cylinder walls, about `K·ε` off it.

`injective::strip` now reads a shared edge that is not a line by
presenting each routed piece toward it (`Piece::toward`, read through
`Piece::walls` by `chart_walls`, the plane's walls and
`present_chart`'s line loop), near that edge alone, keeping only a
`Certified` answer. `present_curved`'s step 1 grows the cell to the
part of the edge over its columns, on the copy nearest the cell on the
chart's cover, which is what the note above asked for, and reads the
boundary afresh there. Soundness is by inclusion (that region holds
every point of the face in the cell) and by step 2's vetting of
everything the region reaches. The plane hull for a line edge
(`strip_rect`) is left as it was; one rule for both is
`the-strips-plane-hull-is-a-second-way-to-grow-a-piece-to-a-shared-edge`.

Through the census door (main `51b3e7aa0e`, `f64`), the seam test goes
from 48 `Embedded` and 8 refused to 54 and 2, and the oblique seam test
from 52 and 4 to 56 and 0; no `Crosses` or `Budget` refusal moved. The
two asks left hold on main `bd01af7b21` plus this branch, with PR
9629's walk windows (56 and 56); main alone refuses in all five poses, and the seam witness's `A ∖ B` holds in all five poses at both
scalars (`crates/sweep/tests/a_curved_pair_parting_beside_a_shared_arc.rs`).
