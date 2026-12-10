---
id: two-plane-faces-4e-8-apart-beside-a-lying-pyramids-corner-are-not-parted-by-depth-40
kind: issue
title: Two plane faces some 4e-8 apart beside the lying pyramid's corner are not parted by depth 40, so the tipped-partner witness refuses Budget(Depth) once their parts are clipped to their cells
status: open
opened: 2026-12-10
priority: P1
cost: M
refs: [a-plane-cells-part-at-a-corner-is-read-out-to-the-vertex, a-grazing-planes-bodies-run-the-distance-walk-to-the-depth-floor]
---


## Finding

With `a-plane-cells-part-at-a-corner-is-read-out-to-the-vertex` fixed
(`embedwalk/corner-clip`: each piece of a plane cell's part clipped to
the cell, `injective::in_cell`), `topo`
`a_vertex_read_by_two_sector_passes::a_partner_tipped_off_the_face_builds_sound_or_refuses_typed_at_every_pose`
still refuses five asks: `Budget(Pairs)` on `7v3`/`9v3` became
`Budget(Depth { max_cell_depth: 40 })` naming `1v1`/`5v5` (the gate's
ask logged and passed, probe run 48600815388; 575 asks embed, as on
main). The `Uncertified { Departure }` refusals on `9v1`/`13v3` are
unchanged.

The distance-path trace (`embedwalk/corner-clip-probe-trace2`, MEASUREMENT
ONLY, `embedwalk/junction-trace-probe` merged; runs 48592573458 and
48603046555) catches the pair that reaches depth 40, the same cells in
both runs. It is two plane faces, each cell holding two line edges of
its face and no vertex (`Local { edges: [0, 2], vertices: [] }`), about
`5e-5 × 7e-5` in the chart. Their parts, now clipped, are:

- the trace's `1v1`: `x ∈ [1.593750, 1.593787]`, `y ∈ [1.162379,
  1.162443]`, `z ∈ [1.0, 1.00000085]`. The face is tilted and meets
  `z = 1` along an edge in the cell.
- the trace's `5v5`: `x ∈ [1.593715, 1.593758]`, `y ∈ [1.162320,
  1.162394]`, `z ∈ [1.0000000336, 1.0000000831]`. That is the lying
  pyramid's face just above the plate's top.

They overlap in `x` and `y`. Along `z`, the gap is about `3.4e-8`
against a `1v1` rise of `8.5e-7` across the cell. So no direction
parts them until the cells are some 25 times smaller on each axis, about
18 more splits than the budget's 40. The 115 pairs at depth 39 between
the trace's `7v3`/`9v3` are the same shape. The vertex both faces'
corners run to is `(1.5, 1, 1)`. The gate's line and the trace key the
faces differently, so the names do not match from one to the other.

## What a fix needs

This is a true near-contact, not a loose reading. Whether the faces are
apart by more than the ask's bound here is a question of the order of
`3e-8` at cells `1e-4` wide. Possible ways in, none measured:

- the depth read off the two faces' carriers (`parted_in_depth`, which
  reads only at the root);
- a per-pair plane separation of two plane parts. Each part is a
  convex polygon in its plane, so the gap between the two is a small
  LP, not a support along a fixed direction;
- refusing such a pair as in band at once, where the gap is within the
  band.
