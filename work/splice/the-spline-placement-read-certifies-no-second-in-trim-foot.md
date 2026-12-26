---
id: the-spline-placement-read-certifies-no-second-in-trim-foot
kind: issue
title: The spline placement read certifies no second in-trim foot within the band: a point placed In on a spline face may lie within the band of another sheet of the face, and every reader of its foot reads the first
status: open
opened: 2026-10-31
priority: P3
cost: H
---


Filed by `splice/a-vertex-piercing-a-spline-face-reads-no-outward-normal`'s
lane, on the SPLICE orchestrator's ruling (2026-10-31). Latent: no
fixture reaches it.

## What

`topo::spline_region::read` (`read_capped`) walks a spline
chart's Bézier cells breadth first and returns `Reading::In` at the
FIRST cell centre decided within the band of the point and placed in
the trim. It certifies nothing about any other kept cell: a second
sheet of the same face (a fold back over the face, a span that comes
round) that also passes within the band of the point, inside the trim,
is never looked for. `spline_chart_placement` places a chart point a
meeting was found at, and the curve × chart isolation behind it sees a
second sheet only where the span crosses it.

So "the point lies on the face at this chart point" is a claim about
one sheet. Where the point is within the band of two in-trim sheets,
the face nearly touches itself there, and a reader that takes the
placement's chart point reads that sheet's data (its normal, its side)
as the face's.

Readers that rely on it:
- `topo::face_normal::spline_outward_normal_at`, through
  `boolean::vtxfac::classify_vertex_on_face`: the pierce reads the
  pierced spline face's outward normal at the chart point the sweep
  placed the pierce at (`reduce::spline_interior`'s meeting, or
  `contain::curved_face_placement_decided`'s in-trim foot), recorded
  in `reduce::ContactAcc::charts`.
- the same pass's curvature lever on the pierced spline face
  (`PierceLever::Within`, `T::spline_chart_arm` at the pierce point): it
  bounds the bend of the sheet the normal was read on, and the side
  verdicts charge it as that sheet's;
- `boolean::reduce::spline_interior` and `vertex_on_curved_face_at`,
  which record a vertex-on-face contact on that placement.
- `boolean::vtxfac::held_reads`, through
  `contain::curved_face_placement_decided`, once it reads a spline wall
  that holds a pierce point
  (`a-spline-wall-cannot-say-whether-it-holds-a-pierce-point`).
- `boolean::join::holding_face_normal`, through
  `contain::face_placement_charted`'s in-trim foot and
  `join::spline_held_normal`: a section chord's holding spline face is
  read at that foot, and the chord ladder reads the loop's side by
  that normal.

## What it needs

A certificate that the in-trim foot is the only one within the band.
A narrow cone of normals does not give it: a helicoid-like stack of
sheets has normals all near one direction. The shape that does:
continue the cell walk past the first In, and require every kept cell
(hull within the band of the point, subdivided) to be either decided
past the band, or inside a chart neighbourhood of the foot over which
the sheet is certified a single graph (a curvature bound from
`offset_meters::chart_arm`'s cells over a neighbourhood whose spatial
extent is decided small against that radius, and whose boundary is
decided past the band of the point). Where neither holds, the read
refuses by name rather than placing the point In. It is one predicate
for the uniqueness fact: no reader adds a weaker check of its own
(`[one-way.readings]`).

## A form for the certificate, not built (2026-12-25)

From ATTEMPTS, by reading the code at 342e06b371. Nothing here is built or
measured. It differs from the neighbourhood round the foot above, which moves
with the foot: a member of a box may take another foot, and so another
neighbourhood.

**The walk goes level by level.** At each level it holds the open cells: not
decided past the band, and not wholly outside the trim. Let `H` be the
smallest chart rectangle that holds them all. `In` is answered when a foot in
the trim is decided within the band, as today, and **the sheet over `H` is one
graph**: for some direction `n`, `n·(a×b)` is shown positive for every `a` in
the box of `S_u` over `H` and every `b` in the box of `S_v`. Otherwise the open
cells are quartered and it is asked again. At the walk's floor or its caps it
refuses under a name of its own, and never answers `In`.

**Why that is enough.** `H` is convex, so for two points of it
`S(p) − S(q) = a·Δu + b·Δv` with `a` and `b` in those boxes: the mean of a
derivative along a segment lies in its box, across a crease too. Projected
along `n` the map is then one-to-one, so `H` holds one sheet, and every other
cell is past the band or outside the trim. It bounds the two partials apart and
is no cone of normals: sheets stacked as a helicoid's share an `H` that fails.

- **`n` comes from a fixed list**, the normals at the middles of the chart's own
  Bézier cells, and not from `H`, which a member has its own of.
- **The margin** is the sine `n·(a×b)/(|a||b|)`, levered by the reach that
  `face_normal::placed_normal` uses, and not by `H`'s size, which shrinks to the
  band.
- **A rational chart**: the box of `S_u` is `(N_u − (S−c)·w_u)/w`, `c` the
  chart's fixed centre, so that a smaller rectangle's box lies in a larger's.
- **The bend is charged.** A box and its member may take different feet where a
  cell's middle is undecided over the box. Both stand within the band of the
  point, so each reader of a normal charges the sheet's bend between them.
  `boolean::vtxfac` has a lever for it (`spline_chart_arm`); `slit` and `join`
  charge nothing, by reading.

**What it must still answer.** A member's open cells are not simply among its
box's. A member may stop on a cell that its box quarters, because its cell is
the smaller or its ball the larger, and then refuse where the box shows the
children clear. So "`H` of a member lies in `H` of its box" holds above the
walk's floor and is not shown at it. A draw has to aim at that stop.

**Rows it needs.** A closed wall whose own seam passes the point; a sheet that
folds back within the band, in the trim and out of it; a helicoid's stack; a
crease through `H`; a collapsed side near the point; boxes against members, a
member's refusal counted. And the operations at `f64` that it loses, each named.

Moved from SPLICEFACE to SPLICE on 2026-11-02, by `git mv`, when SPLICEFACE merged back into SPLICE: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so the four tracks of SPLICE's 2026-10-28 split came in under one budget.
