---
id: a-plane-cell-at-a-notchs-end-holding-a-convex-corner-and-its-short-edges-reflex-far-corner-is-read-by-no-presentation
kind: issue
title: A plane cell at a notch's end, holding a convex corner whose short other edge turns reflex at its far end, is read by no presentation: the three-edge arm's strip end refuses at its cap's lean, Local at every depth to the floor
status: open
opened: 2026-12-10
priority: P1
cost: M
refs: [two-plane-faces-converging-on-the-lying-pyramids-corner-reach-the-depth-floor, three-corner-readings-admit-no-far-end-of-their-other-edge, a-plane-face-whose-every-vertex-lies-in-one-cell-is-read-by-no-presentation]
---

## Finding

Traced by EMBEDWALK's lane `embedwalk/pyramid-trace` (2026-12-10) on
hosted probes of `embedwalk/pyramid-trace-probe` (main `cfef742a2d`
with `embedwalk/budget-remeasure-instrument` merged: the gate's ask
logged and passed, plus trace lines; MEASUREMENT ONLY; runs
48646209829, 48648947572, 48651301130).

**Witness.** `topo` `a_vertex_read_by_two_sector_passes::a_partner_tipped_off_the_face_builds_sound_or_refuses_typed_at_every_pose`,
the partner *inside the lying pyramid* against the plate and the lying
pyramid `100ε` off the top, `y − x`, at all five poses: the gate's ask
on the 8-face result refuses `Uncertified { Departure }` at
`SharedCell::Edge(16v1)`, faces `9v1`/`13v3` (Plane/Plane), in about
0.04 s.

- **The faces.** `9v1` and `13v3` are the lying pyramid's two faces
  through its ray (bearings 40° and 80°), each notched by the partner:
  `9v1` runs `M → V7 → top → R → A40`, where `M` is the apex
  `(1.5, 1, 1)`, `top` (`14v1`) is the ray at `0.3` from `M`, `6e-8`
  above the plate, `R` is the ray's end and `V7` is where the
  partner's face meets this one, `1.38e-6` from `top`. `13v3` is the
  mirror, with `V8` (`18v1`).
- **The shared cell.** They share the ray edge `16v1` (`top → R`), a
  convex crease with an interior dihedral of 30.6°, and its end
  `top`.
- **The corner.** At `top` each face has a convex 90° corner between
  `16v1` and the short edge `24v1` (`27v1` on `13v3`), `1.38e-6` long.
  At `V7` the short edge turns into `20v3` (`M → V7`) through a
  **reflex** 270° corner: the notch's end.

**The failing reading.** At the depth floor both cells are about
`5e-4` square in their charts and hold `top`, the reflex vertex `V7`
(`V8`), and three line edges: `16v1`, `24v1`, `20v3`
(`Local { edges: [1, 3, 4], vertices: [14v1, 16v1] }`). Both faces'
presentations are `Local(None)`, so `first_order` splits
(`Outcome::Split { arm: Departure }` past `let (Ok(px), Ok(py))`), and
the walk's split refuses at depth 40 as `Uncertified { Departure }`.
Each presentation goes:

- `present_plane`'s three-edge arm (`[e1, e2, e3]`) takes `m = 24v1`,
  the edge whose two ends the cell holds;
- of `m`'s two corners, the one capped by `16v1` is skipped, since
  that cap is near (shared);
- the other is `corner(16v1, 24v1, top, (20v3, V7))`, the strip's end;
- its cap reading `capped` refuses `Local(None)` at
  `!positive(base, SELF_INTERSECTION_CORNER)`.

The strip's end needs the cap to stand across the face from `e1`, with
the far corner convex. Here the far corner is reflex: the base line
lies on the cap's non-face side, so the lean is negative. The trace
line tagged every `Local(None)` return in `present_plane`. The only
one these cells reached was the cap lean, on both faces, at every
pose.

**Why no depth before the floor reads it.** Separating `top` from `V7`
needs a cell under about `1.4e-6`. That is about 9 more halvings per
axis of each cell than the depth floor reaches. Below that size, the
cell at `top` holds a plain two-line convex corner, which `pieces`
reads. A cell at `V7` holds no shared cell.

## What is open

- A reading for a convex corner whose short other edge ends at a reflex
  corner (a notch's end). The face's part of the cell is not convex
  there, so it needs two pieces: the corner's quadrant, and the
  half-plane of the far edge beyond the short edge. Or the type
  `Structural`, if no reading is owed, so the pair refuses at once
  rather than at the floor.
- `three-corner-readings-admit-no-far-end-of-their-other-edge` is the
  same shape at `pieces` (a convex far corner, no third edge); this is
  the three-edge arm's.
- `a-plane-face-whose-every-vertex-lies-in-one-cell-is-read-by-no-presentation`
  is a slab notched by a needle's sliver too. There the needle face's
  cell holds every vertex; here neither face's does.

- Reading it does not make the witness embed. At depth 90 (run
  48653445014) the cells at `top` are still `Local`, about `2e-6`
  across, and the ask refuses `Budget(Depth)` first on `9v1` against
  the groove's end wall `15v1`. That wall's edge leaves `V7` at 0.65°
  to `9v1`, so the pair is in band within `8.8e-7` of `V7`. This is
  EMBEDWALK's in-band class (the referring row's `## Traced
  (2026-12-10)`). A body whose notch's end has no grazing neighbour is
  still owed for a measurement of what this reading buys.

## It holds one gate test at 1e-12, and only there (2026-12-24, `embedgate/flat-wall-by-its-vertices`)

Asked on a trial merge of the at-rest gate, with two flat faces on one
shared edge now read at one's vertices (`injective.rs`,
`flat_walls_part`). The witness passes at ε = 1e-9 and 1e-6 at every pose.
At 1e-12 it is refused at this row's own pair and edge, `9v1` against
`13v3` across `16v1`. No other gate test is known to need this reading.

- **The pair in this row's last bullet is read.** `9v1` against the
  groove's end wall is parted at that wall's vertices.
- **Why this pair is not.** The two faces also share the apex `M`, which
  lies on their shared edge's own line. It is a third vertex on both
  planes, and that reading refuses one.
