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

## A measured body (embedchart/lens-cause-a, 2026-12-18)

Twelve refusals are this row's class, on main `b80710906e` through the
census door of `a9195069a8`. They are the cause-A refusals of
`work/embedchart/exits-behind-the-lens-once-its-pencil-reads-it.md`,
whose section "Cause A traced 2026-12-18" has the full trace:
- `bisector_nodes::a_seam_builds_from_twice_root_band_off_a_node`: 8
  `Departure`, at depth 80.
- `bisector_nodes::an_oblique_seam_near_a_node_builds`: 4
  `Departure`, at depths 79 and 80.

Two unit rods cross at right angles. Off their tangency node the walls
open at a sine of about 3e-4. So the walls stay within `K·ε` of each
other out to about 3.3e-5 beside each shared crease arc, which is wider
than any floor cell (3e-6). The refusing pairs are routed. Each cell
lies 2.3e-5 to 6e-5 off the arc's plane and holds no shared feature.
Both faces are presented with no zero. Separator 1 reads the gap by
value, at 1.5e-9 to 1.16e-8, which is in the escalation band, so it
decides no side. The arcs' planes sign both faces to one side, and
`strip_rect` returns `None` (cylinders, ellipse arcs). Read on a cell
holding the arc, the rate, levered at the extent 1.47, would part the
pair by about 4e4 times the band's escalation threshold (1e-8).

The witness pair (`6v3` × `7v3`, depth 80, `6v3`'s cell
`u ∈ [2π − 3e-6, 2π]`) lies beside the arc in space, 3.3e-5 off it. But
on `6v3`'s chart that part of the arc is across the seam, at `u = 0⁺`:
the copy-across-a-periodic-axis case named above. The whole arc runs to
the lens's node, where the pencil answers `Smaller` on a cell that
reaches past its ball. So a strip grown to the whole edge would not
certify here, and growing to the part of the arc beside the cell is
the open choice.
