---
id: two-plane-faces-converging-on-the-lying-pyramids-corner-reach-the-depth-floor
kind: issue
title: Two plane faces converging on the lying pyramid's corner reach the distance walk's depth floor once their parts are clipped to their cells; whether they share an edge there, and where their gap enters the band, is not asked
status: open
opened: 2026-12-10
priority: P2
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

## Traced (2026-12-10)

Lane `embedwalk/pyramid-trace`, hosted `probe.yml` on
`embedwalk/pyramid-trace-probe` (MEASUREMENT ONLY). That branch is main
`cfef742a2d` with `embedwalk/budget-remeasure-instrument` merged, plus
three things:

- the test labels each op in the gate log;
- each refusal dumps its two faces' loops, their shared edges and
  vertices, and the walk's last trace lines;
- trace lines at `first_order`'s `Departure` exits, at the walk's depth
  stop, and at every `Local(None)` return in `present_plane`.

Runs 48646209829, 48648947572 and 48651301130 read 585 asks, and the 10
refusals are the same as main's. Run 48653445014 is the same probe with
the gate's ask at depth 90 (`embedwalk/pyramid-trace-probe-depth`). The
closed-form numbers are from the scene's own construction (`lying`,
`along_lying_ray`), not from the stored points.

**1. Which faces.** Both refusals come from one partner at one lift: the
partner *inside the lying pyramid*, against `y` = the plate ∪ the lying
pyramid at `k = +100` (its ray `100ε` off the top at its far end). They
occur at all five poses and at no other partner or `k`.

- **`Budget(Depth)` on `1v1`/`5v5`.** This is the ask on `x − y`, a
  5-face needle from the apex `M = (1.5, 1, 1)` to the partner's base
  0.3 out along bearing 60°. The partner's faces through its ray are
  steeper than the lying pyramid's (slope about 3.8 against 3.65). So
  the part of `x` below the lifted pyramid is a thin dart:
  - its bottom is on the partner's ray, on the top;
  - its top dips to the lying pyramid's ray (`6e-8` above the top at
    0.3);
  - its sides are where the faces cross (`1.35e-6` up at 0.3).

  `1v1` is the partner's face through its ray on the 65° side, the
  triangle `(M, V8, P)` with `P = MEET + bearing(60°, 0.3, 0)`. `5v5`
  is the lying pyramid's face `(M, R, A40)`, clipped to `(M, V7, V10)`.
- **`Uncertified { Departure }` on `9v1`/`13v3`.** This is the ask on
  `y − x`, 8 faces: the lying pyramid's two faces through its ray, each
  notched by `x`. More below.

**2. Adjacency or support.** `1v1` and `5v5` are opposite faces of the
needle. They share the vertex `M` and no edge. Each shares an edge with
both of the two faces between them, `7v3` and `9v3`. The depth-40 cells
are 0.1875 along the ray from `M`, so neither ball reaches `M`.
`Local::of` admits a vertex only where the cell's ball is not clear of
it by the band. So `Near` is empty, and the pair is the distance walk's
by construction. At `M` the pair is read as departure pairs, through
`Near { vertices: [M] }` (`first_order` splits there).

**3. True separation.** Both faces are planar sectors from `M`, so their
gap grows linearly along the needle. Its value is `5.06e-8 · s`, with
`s` the distance along the ray. It is the distance from the dart's top
vertex to `1v1`'s plane, and the perpendicular's foot lies inside
`1v1`.

| `s` (m) | gap (m) | against the band |
|---|---|---|
| 0.3, the base | `1.52e-8` | clear |
| 0.198 | `1e-8` = Kε | enters the band |
| **0.1875, the depth-40 cells** | **`9.49e-9`** | **in band** |
| 0.0198 | `1e-9` = ε | enters the zero |

From 0.0198 down to `M` the two faces are within ε of each other: the
needle is coincident with itself to tolerance over its first 2 cm. The
pair is in band at these cells.

- **No depth can part it.** The strict question discharges a pair only
  where its margin reads positive past Kε. A `9.49e-9` gap reads
  ambiguous on cells of any size.
- **Measured.** At depth 90 the same ask spends the pair budget instead
  (`Budget(Pairs { 65536 })`, 4.2 s; run 48653445014).

**4. Whether the adjacency reading covers the in-band region.** It does
not. The vertex is near only to cells whose ball comes within the band
of `M`, so about 5e-5 m at depth 40. The in-band region runs to 0.198 m
(`Kε / θ` with `θ = 5.06e-8`), two thirds of the needle. Everything
between is the distance walk's, and the distance walk cannot decide
it.

This is `a-grazing-planes-bodies-run-the-distance-walk-to-the-depth-floor`'s
shape: two faces leave a vertex they share alone at a small angle, so
the cells beside the vertex's reach are in band. Here, though, the
in-band gap is the body's true geometry, not rounding. `x − y` is a
sliver that is within ε of itself. The answer owed is a typed in-band
refusal, not `Budget(Depth)`, and no reading of the distance path
gives one. Whether the walk names it, by a reach of `Kε / θ` about a
vertex shared alone or by the exhibit arm's `Zero` within 0.0198 of `M`,
is this row's open question now. It is EMBEDWALK's ground
(`clearance.rs`). Not fixed here: it is not one small arm.

**The 5 `Uncertified { Departure }` on `9v1`/`13v3`.** The two faces
share the lying pyramid's ray edge `16v1`, from `top` (`14v1`, the ray
at 0.3) to its end `R`. It is a convex crease, with an interior
dihedral of 30.6°.

- **Both cells hold two corners.** Each face's depth-40 cell (about
  `5e-4`) holds two vertices and three line edges (`[1, 3, 4]`):
  - `top`, a convex 90° corner;
  - `V7` (`16v1`; `V8`, `18v1`, on `13v3`), `1.38e-6` from `top`, where
    the short edge `24v1` (`27v1`) turns into `20v3` (`29v1`) through a
    reflex 270° corner, the notch's end.
- **Both presentations are `Local(None)`.** So `first_order` splits
  past `let (Ok(px), Ok(py))`, and the walk refuses at the floor.
- **The failing reading.** `present_plane`'s three-edge arm reads the
  strip's end `corner(16v1, 24v1, top, cap = (20v3, V7))`. Its cap
  reading `capped` refuses at the cap's lean
  (`!positive(base, SELF_INTERSECTION_CORNER)`): the far corner is
  reflex, not the convex one a strip's end has. The other corner is
  skipped because its cap, `16v1`, is shared. Every `Local(None)` in
  `present_plane` was tagged, and this is the only one these cells
  reach, on both faces at every pose.
- **Routed** to EMBEDCORNER:
  `work/embedcorner/a-plane-cell-at-a-notchs-end-holding-a-convex-corner-and-its-short-edges-reflex-far-corner-is-read-by-no-presentation.md`.

**Behind it, the same class as question 4.** At depth 90 the cells at
`top` are still `Local`, about `2e-6` across and still holding `V7`. The
ask then refuses `Budget(Depth 90)` on `9v1` against `15v1`, the
groove's end wall, on the distance path.

- **The pair.** `15v1`'s edge `21v7` is the partner's edge `P → Q55`.
  It leaves `V7` at 0.65° to `9v1`'s plane, which is also the angle
  between the partner's face and the lying pyramid's. The gap is
  `0.0113 · t` at `t` from `V7`.
- **The band.** The gap is in band within `8.8e-7` of `V7` and in the
  zero within `8.8e-8`. The refusing cells are at `4.9e-7`, a gap of
  `5.6e-9`.
- **Consequence.** So reading the notch's end would not make `y − x`
  embed: it would move the refusal to this in-band pair.

**Not verified.** Eps rows other than the default. `k = −100`, which
does not refuse. Whether a depth past 90 reads the notch's end, given
that `top` and `V7` part only in cells under about `1.4e-6`.

## Re-banded (2026-12-10, orchestrator)

P1 → P2. The witness row asserts "builds sound or refuses typed", and `Budget(Depth)` is a typed refusal, so nothing here is wrong: the pair is truly within the band near the apex (gap `5.06e-8 · s`, in Kε for `s < 0.198`), and no depth parts it. What is owed is cost and naming: a distance pair whose cells' gap is certified inside the band could refuse typed at once instead of halving to the floor, the distance path's analogue of typing a stuck part early (`a-sphere-sides-row-beside-a-stuck-part-is-not-typed-stuck-so-cylinder-sphere-refusals-still-reach-the-floor`, closed, on the departure path). EMBEDCONE's cell-area floor (`embedcone/cell-floor`) turns this class's refusals from `Depth` to `Pairs` and later; its follow-up rows on early typing should be read beside this one.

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

## Another instance: the tool on a block's corner (EMBEDCORNER, 2026-12-12)

From `embedcorner/strip-middle`, through the gate's ask logged and passed
(`embedcorner/strip-middle-measure`, MEASUREMENT ONLY). With a strip's
middle presented, `topo` `a_corner_reads_only_its_own_sectors::generic_corner_six_runs`
(and `offer_rows::tool_on_a_block_corner_tilted_at_its_arm`, the same
bodies) at `ε = 8.9991e-12` moved two asks from `Budget(Pairs)` to
`Budget(Depth { max_cell_depth: 40 })`: the union's 12-face solids,
`1v1`/`7v7` and `2v1`/`9v5`. The floor's cell pair, logged at the split
that refused (depth 76 over the pair):
- `1v1`, the block's top: chart `u ∈ [−9.999123, −9.999104]`,
  `v ∈ [−9.999924, −9.999905]`, at `z = 0`;
- `7v7`, the tool's top: its points at `x ≈ 9.0e-4`, `y ≈ 9.6e-5`,
  `z ∈ [8.95e-11, 9.07e-11]`.

The two faces converge on the corner at the tool's `1e-7` tilt, and the
cells overlap in `x` and `y`. Few of the walk's exits are planar
presentation refusals (about 1,400 at four or more line edges in a cell).
