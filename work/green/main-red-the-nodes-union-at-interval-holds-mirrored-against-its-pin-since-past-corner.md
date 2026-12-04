---
id: main-red-the-nodes-union-at-interval-holds-mirrored-against-its-pin-since-past-corner
kind: issue
title: Main red in the slow set since past-corner: a_nodes_corners_hold_and_its_lens_refuses reads the on-the-grid union, mirrored, Holds at Interval against its pin of a refusal off the nodes
status: closed
opened: 2026-12-03
closed: 2026-12-03
branch: embedchart/nodes-union-repin
priority: P0
cost: E
refs: [a-crosss-cap-and-wall-refuse-across-their-rim-at-interval]
---


Filed by `embedchart/both-shared` (PR 8129) on 2026-12-03.

`sweep::all self_intersection_proves_injectivity::a_nodes_corners_hold_and_its_lens_refuses`
(slow set) panics: "on the grid, ∪, mirrored across a generic plane at
Interval: refuses off the nodes: Holds". The row pins `∪` at `Interval`
refusing (`Budget` or `Uncertified { Departure }`) away from the nodes
(EMBEDCHART's `a-crosss-cap-and-wall-refuse-across-their-rim-at-interval`).

Run on main's tip `6d15c45ca` itself, dev profile at opt-level 1, on a lane's
box: red, the same message, in 49 s. On main `2e381f385` with PR 8129's
change it passed (265 s, the census door on), so the move came in with PR
8075 (`embedcorner/past-corner`, merged `94dde70c9`), which changed
`injective.rs`; its PR run did not take this slow test. Seen on PR 8129's
hosted `test (kernel)` job too. Not traced: which pair now holds, and
whether the holding is the cap-and-wall row's reading (then that row closes
and the pin moves to `Holds` for that leg).

## Closed (2026-12-03, `embedchart/nodes-union-repin`)

The `Holds` is a true certificate, and the leg is re-pinned to it.

- **The pair.** Before PR 8075 the walk stopped at `Budget { Depth 40 }`
  between `3v1` (`A`'s wall, the half `z ≤ −|y|` over azimuths
  `[0.4, π + 0.4]`) and `10v5` (`B`'s wall, `y ≤ −|z|`). The two faces
  meet only at the vertex `V = (−0.921, −0.389, −0.389)` (before the
  mirror), where `A`'s seam line meets `B`'s on the section ellipse
  `y = z`. They do not meet at the node `N₋`. Read on past the first
  refusal, every on-grid pose refused at the four symmetric pairs of
  that shape: `3v1 × 10v5`, `4v3 × 11v3`, `5v3 × 16v1` and `8v3 × 9v3`.
- **The cells.** At depth 40 the cells are `3v1`'s at `u ∈ [3.2827,
  3.2888]`, `v ∈ [3.750, 3.754]`, on the arc `29v1` (`3v1 | 4v3`), and
  `10v5`'s at `u ∈ [3.2888, 3.2950]`, `v ∈ [4.246, 4.250]`. The second
  is `B`'s carrier past `V`, off its face. The carriers cross there, so
  no distance read can part the two cells.
- **The reading.** No presentation, separator or sign changed. All 43
  pair decisions that moved (same cells, `TMP_NOWALK` against main)
  went from a distance split to `Outside`. `cell_region`'s
  boundary-free step (`clear_of_boundary_as`) now clears the cell of
  the face's elliptic arcs through `arc_distance_floor`'s piece walk
  (PR 8075). The station is then placed, and the cell discharged as
  `Outside`.
- **The oracles.** In the mirrored pose at `Interval`, all 406
  distinct wall cells placed `Outside` were sampled 41 × 41 against the
  analytic faces. Every one lies off its face by at least 0.047. The
  chart's other handedness fails 254 of them, so the check can tell the
  two apart. Then `3v1` and `10v5` were sampled densely on their faces
  near `V` and the old cells. Their distance is about
  `0.73·|p − V|` (the review's samples read 0.736; a sampled minimum
  can only overestimate) at every sampled `|p − V|` from `2.5e-3` to 1, so they
  meet at `V` alone: no crossing, and no contact within the band.
- **Why this leg alone.** The f64 legs held before PR 8075 too. Without
  the piece walk the f64 walk on `3v1 × 10v5` ends by depth 18, the
  ellipse's cover alone placing its cells. At `Interval` the corner
  presentation at `V` certifies only from depth 13, and the walk runs
  on into cells the cover holds. Every other `Interval` leg also
  refuses on other pairs, which PR 8075 did not move (each leg's
  refusals read on are those before, less the four pairs). Only on
  the grid, mirrored, were the four pairs all there was.

Mutant: with the ellipse piece walk off (`TMP_NOWALK`, measurement
only), the re-pinned leg refuses `Budget { Depth 40 }` at `3v1 × 10v5`
again. Evidence and harness: `embedchart/nodes-union-repin-measure`
(`measure/nodes-union/`).
