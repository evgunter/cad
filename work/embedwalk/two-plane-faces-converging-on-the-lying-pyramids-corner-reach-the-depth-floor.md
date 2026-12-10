---
id: two-plane-faces-converging-on-the-lying-pyramids-corner-reach-the-depth-floor
kind: issue
title: Two plane faces converging on the lying pyramid's corner reach the distance walk's depth floor once their parts are clipped to their cells; whether they share an edge there, and where their gap enters the band, is not asked
status: open
opened: 2026-12-10
priority: P1
cost: M
refs: [a-plane-cells-part-at-a-corner-is-read-out-to-the-vertex, a-grazing-planes-bodies-run-the-distance-walk-to-the-depth-floor]
---


## Finding

This is measured with `a-plane-cells-part-at-a-corner-is-read-out-to-the-vertex` fixed: on `embedwalk/corner-clip` (PR 8910) each piece of a plane cell's part is clipped to the cell (`injective::clip_to_cell`). The witness is `topo` `a_vertex_read_by_two_sector_passes::a_partner_tipped_off_the_face_builds_sound_or_refuses_typed_at_every_pose` (its file near line 1932, `Tol::witness()`): a plate and a pyramid lying `k·ε` off its top, with `ε = 1e-9` and `k ∈ {±0.5, ±3, ±5, ±100}`. It still refuses five asks.

- **What changed.** The `Budget(Pairs)` refusals the gate's line names `7v3`/`9v3` became `Budget(Depth { max_cell_depth: 40 })`, which the gate's line names `1v1`/`5v5`. 575 asks embed, as on main (probe runs 48600815388 and 48607361821).
- **What did not change.** The `Uncertified { Departure }` refusals on `9v1`/`13v3`.

The distance-path trace (`embedwalk/corner-clip-probe-trace2`, MEASUREMENT ONLY, runs 48592573458 and 48603046555) keys faces differently from the gate's line. It catches the pair that reaches depth 40 as the trace's `1v1`/`5v5`, the same cells in both runs.

- **The cells.** Each is a plane cell about `5e-5 × 7e-5` in the chart, holding two line edges of its face and no vertex (`Local { edges: [0, 2], vertices: [] }`).
- **The trace's `1v1`.** Its clipped part spans:
  - `x ∈ [1.593750, 1.593787]`;
  - `y ∈ [1.162379, 1.162443]`;
  - `z ∈ [1.0, 1.00000085]`.

  The face is tilted and reaches `z = 1` in the cell.
- **The trace's `5v5`.** Its clipped part spans:
  - `x ∈ [1.593715, 1.593758]`;
  - `y ∈ [1.162320, 1.162394]`;
  - `z ∈ [1.0000000336, 1.0000000831]`.

**The two parts overlap in every coordinate.** `1v1`'s `z`-range contains `5v5`'s. So nothing here measures a separation. The `3.4e-8` between the lower ends of the two `z`-ranges is a difference of readings, not a gap.

Both faces' corners run to the vertex `(1.5, 1, 1)`, and the faces converge toward it. So whatever gap they have narrows on the approach and enters the band nearer the vertex. The 115 pairs at depth 39 between the trace's `7v3`/`9v3` are the same shape.

## Asked first

1. **Which faces these are by the gate's keys.** Which operand and which face (the plate's top, a pyramid face), at which `k`, and which poses.
2. **Adjacency or support.** Do the two faces share an edge or a vertex in or near these cells? If they do, the pair is the departure arm's, read by adjacency, and the distance walk's support reading is the wrong instrument.
3. **Their true separation.** The closed-form distance between the two faces along the approach to `(1.5, 1, 1)`, against the band: where it enters the band, and what it is at these cells.
4. **Whether the adjacency reading covers the in-band region.** If it covers the cells where the gap is within the band, the distance walk should never be asked there.

Only after those: the depth a support reading would need, a per-pair plane separation of two convex plane parts (a small LP rather than a support along a fixed direction), or `parted_in_depth` read below the root. Refusing this pair as in band at once is not the answer: whether it is in band at these cells is question 3.

## 2026-12-10 — re-measured under the per-cell depth floor (EMBEDCONE, PR 8930)

Evidence only; the status is EMBEDWALK's. The witness test, with the
gate-log harness, main `e64620a035` (run 48661181440) against PR 8930's
head (run 48663055686); it passes on both.

- **Main:** 585 asks, 10 refused. Five are `Budget(Depth)` on `1v1`/`5v5`
  (plane/plane, about 28,000 splits each). Five are
  `Uncertified { Departure }` at an edge on `9v1`/`13v3` (about 510 splits).
- **Under the cell floor:** the same 10 asks refuse. The five on
  `1v1`/`5v5` are now `Budget(Pairs)` (65,521 splits each): the pair
  does not converge as each cell narrows further. The five departures
  split on past forty halvings of the pair, and a different pair,
  `9v1`/`15v1`, reaches the per-cell floor (`Budget(Depth)`, about 975
  splits).

So the floor does not decide this row's pair. It turns the depth stop
into a pair-budget stop and moves the departure stop to a neighbouring
pair.
