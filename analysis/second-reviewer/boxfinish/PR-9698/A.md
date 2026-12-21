REVIEW · PR 9698 · frozen head 891a4f3e68 · merge base 553da751c4

VERDICT: APPROVE-WITH-FIXES. One fix is owed before merge (MAJOR-1); the rest is recorded. The core claim holds where I could test it: tile floors and ceilings hold over whole tiles, in-domain readings are under the true width, the sign is A's, no honest body is refused in my slice, nothing flips with ε. Hosted gate verified green ON this SHA (gate ok, test (kernel), slow set, lint: success).

## MAJOR
M-1 · DEMONSTRATED at `Tiling::of` + `chart_winding`; reachability through `chart_side` BY-INSPECTION (unsure) · `crates/topo/src/spline_trim.rs` `Tiling::floors` (sup fold, ~1104) and `Tiling::of` (~1002).
  The length bound fails where the window reaches past the chart's cells. The sups are folded over the tiles only, so boundary lying in the uncovered part is metered at the covered tiles' speeds. The PR body's "the reading stays sound there" is false.
  - Fixture: a chart closed in u (10 linear cells), isometric over [0.5, 1], running 2·leg along u over [0.1, 0.3] with an area element a thousandth of that. Region u∈[0.5, 1.3], so the last 0.3 of the window is the copy of [0, 0.3].
  - Reading (widest band that reads Positive) vs 2·A_m/P_m by quadrature: leg 1: 0.277 vs 0.240 · leg 20: 0.277 vs 0.0250 · leg 200: 0.277 vs 0.0035.
  - Consequence is bounded: the area floor is still held back, the decided sign is still A's, no honest body is refused. What breaks is the band posture: a face thinner than the band can read a side.
  - Reach: `TrimChart::chain` builds iso pieces from the lift's joint points and only refuses a moved row where the channel has no period, so a face across a decided-closed chart's seam gets such a window. No face in my slice does (2391 reads, 0 with uncovered > 0). I did not build a real body (claim 5 stays unexhibited on a body).

## MINOR
m-1 · DEMONSTRATED (probe, not committed) · no cap on tile reads, `Tiling::deepen` ~1074.
  - A chart reading no element anywhere quarters every tile to depth 6: 5461 reads per cell. f64, opt-1: 0.46 s (1 cell), 1.9 s (2×2), 7.65 s (4×4), linear in cells, per `chart_side` call. It answers `NoLever` only after the work; the old path failed fast.
  - At `Interval`, one cell with wide control enclosures (±0.02) costs about 5.7 s per read, also ending `NoLever`.
  - A fold costs little (16 reads at 4×4, 64 at 8×8). Corpus max in my slice: 21 reads, 24 ms.
m-2 · DEMONSTRATED · five mutants no row of the PR sees (topo `spline_trim::` rows and all of `pinned_corners*` stay green under each):
  (a) the largest element taken as t with another level's held-back area; (b) sups read over the ≥ t tiles only; (c) uncovered area dropped at `Interval` only; (d) element `hi` for `lo`; (e) sups `lo` for `hi`.
  The body says of (d)/(e) "none was built". It can be built, and is: all five are red under the rows below.
m-3 · DEMONSTRATED (probe) · the tiling newly decides a region that contains a fold. Chart x = (u − 0.37 − 0.2v)², y = v, region the whole chart: `Ok(Positive)` at the witness band after 5 tile reads. On the base this was `NoLever` (a zero arm in any cell exempted the window). So "S_u × S_v keeps its direction over the region" was enforced de facto by 9650's gate and is not now. `Tiling`'s doc says a fold "costs only the tiles that touch it", so it is intended, but the PR body does not say it. For a collapsed side at the chart's edge the region is on one side of the apex and no flip arises (BY-INSPECTION). I did not check whether a folded face is refused elsewhere. likely.

## NOTE
n-1 · BY-INSPECTION + sampling · claim 6, f64. The body's "the scalar's point values" misdescribes it: `chart_stretch_inf` reads hull floors per dyadic piece over the whole tile, rounded to nearest. The old arms read the same call (`spline_chart_arms`), so the new reading reads no less at f64.
n-2 · BY-INSPECTION · `element > 0.0` (`Tiling::file`) is a raw compare on a nearest-rounded floor. Harmless: a noise-sized t gives a margin inside the band.
n-3 · BY-INSPECTION · claim 3, sign. The fed interval is t·[A − B, A + B]; decided positive forces A > B ≥ 0, whatever the winding. The width claim is for one winding only, as the doc says. Hole loops: |A| is the region's area, P takes every loop.
n-4 · BY-INSPECTION · claim 9. The old-gauge criticism is right: A_m ≥ λ²·A and P_m ≤ σ_max·P, so the old 2λA/P overstates by up to σ_max/λ. No merged Positive is shown to rest on it: every base Positive in my slice stays Positive at three ε. No row owed.
n-5 · DEMONSTRATED (numeric) · Floater per channel: 8000 random rational Béziers, degree 2–6, weights 1e-3..1e3 including alternating extremes: max speed/bound 0.898, max run/bound 0.62. `references/` is absent in this container, so not checked against the book.
n-6 · main's, not the PR's: `sweep a_lofted_lens_blade_certifies_its_sign::a_lofted_lens_blade_certifies_its_sign_and_its_number` (slow set, a bit pin) is red on the merge base and the head alike here. A third main red beside the two you named.
n-7 · dispatch correction: the brief names the rows branch `boxfinish/review-csl-weights-seal`; I used the dispatch's `boxfinish/review-collapsed-side-lever-A`.

## Claims, in order
1 area floor: holds (521 tiles × 3 charts sampled; 12 regions vs quadrature). Uncovered area is an upper bound (BY-INSPECTION, outward interval). Region ⊂ window by the control hull (BY-INSPECTION).
2 length: FAILS past the cells (M-1); holds in-domain.
3 sign: holds; fold reach newly opened (m-3).
4 no honest refusal: holds on my slice. 5 not exhibited on a body; unsound at the unit (M-1).
6 Interval directions correct in code (lo / hi / outward sums); the two "invisible" mutants now have a row.
7 no cap (m-1). 8 see m-2. 9 right (n-4). 10 sweep agrees, one site its pattern could not match (Style S12).

## Spec deviations
Reported: layer cake instead of per-cell clipping (an improvement, nothing owed). Closed chart "sound, not exhibited" (false, M-1).
Silent: folds now read (m-3); the cost of the still-exempt class (m-1; the cost table is corpus-only).

## Rubric
Idiom/structure 3 — two parallel rung arrays joined by `position()` and an `unreachable!`; one closure deepens tiles, cuts pieces and assembles the margin.
Test quality 3 — the f64 single-level terms are pinned well (M1, M4, M7, M9 re-run red); five mutants unseen, nothing at `Interval`, nothing against a truth.
Doc/comment honesty 3 — the argument in `chart_winding`'s doc is accurate in-domain; "stays sound" past the cells and "point values" are not.

## Style
Exercised: Q1 (prose and constants greps), Q3, Q4 (cites of `NoLever` / `window_arms` / "least arm"), Q5, Q6, Q7, and the fresh-instance check. Q2 partly (no blame of comment vs code). Q8 NOT done: I read `spline_trim.rs` 100–330, 405–500, 660–1310 and 1700–1810, not end to end.
S1 `spline_trim.rs:888, 964, ~1236` — `CHART_HALVINGS` and `TILE_DEPTHS` are parallel arrays; the margin closure maps a rung's value back to its index and indexes the other, behind an `unreachable!`. sure.
S2 `:967` and `~:1160` — `rect_area`'s `side` closure is `area_terms`' `side` closure again, undisclosed. sure.
S3 Fresh instance of the defect closed: one global inf floor became one global sup ceiling. A single fast tile meters the whole boundary, which silently turns a decidable face Thin or Undecided. The curved rational patch reads 0.0017 against a true 0.97. likely. I would look at any face with one stretched cell.
S4 `:868` — `NoLever` no longer names its cause (there is no lever; it folds "no positive tile" and "a speed unbounded"). likely.
S5 `:1000–1019`, `:1072` — `Tiling::of`'s doc omits its third `None` (no cell overlaps the window); `deepen`'s "the tiling as it was" describes state the only caller discards. sure.
S6 `:896` vs `:1074` — every other work bound here is a named cap read as an exemption (`AREA_PIECES`, `PIECE_VISITS`); tiles have none. likely.
S7 Tiles deepen in lockstep with piece halving, whichever of the two left the margin undecided. likely.
S8 `Tiling::isometric()` is one tile of area zero: a tiling that does not tile its window, so the 12 rows through it never exercise B_t. likely.
S9 `Tile.area: Interval` beside `uncovered: f64`, and `floors()` returning bare `(f64, f64)` pairs. Not how I'd do it. unsure.
S10 RESTFRONT row edit: "0 reads over the `sweep` fast set after it" is a measurement with no guard or register at the claim site. likely.
S11 `crates/topo/README.md:58` still describes the cells as metering "the window's arms" and the area as "metered to a length". Not false. unsure.
S12 The author's sweep pattern cannot match a direct `stretch_floor(` read: `crates/geom-brep/src/curve_face/spline_face.rs:423` takes a whole-domain floor, "zero where none certifies". Consumer not traced. unsure.

## Executed
- Head: topo `spline_trim | validate` 196/196.
- Sweep `pinned_corners*` + `a_wall_against_itself_at_its_collapsed_side` (38 rows), head at ε default / 1e-6 / 1e-12: green, and the read distribution is identical at all three (2391 reads).
- Same slice, base vs head, default ε (base has the wedge row ignored):
  | | f64 base → head | Interval base → head |
  |---|---|---|
  | NoLever | 152 → 0 | 10 → 0 |
  | Positive | 2202 → 2359 | 8 → 16 |
  | Negative | 2 → 5 | 2 → 4 |
  | Undecided | 0 → 6 | 0 → 0 |
  Reads were not paired one to one (threads share the log), so "no sign changed" rests on all 38 rows passing.
- Cost on that slice, `chart_side` total: f64 494 → 613 ms, Interval 4.6 → 28.5 ms (20 reads, 10 of them fail-fast before).
- Mutants by a runtime switch (temporary, not committed): M1, M4, M7 (wedge row), M9 red as the body says (my M9 zeroes `uncovered` in `Tiling::of` and is red under `a_window_past…`); "−B only" red under `a_tile_with_a_small…`; the five of m-2 green.
- NOT done: step-import / editor-core / tour slices (each topo-dependent build is ~8 min here), a real closed-chart body, the author's whole-fast-set table.

## Rows pushed — `boxfinish/review-collapsed-side-lever-A` @ 75fc929ae8 (head + `crates/topo/src/spline_trim_review_rows.rs`; 7 rows, 0.9 s together, verified on the pristine head)
- `a_tiles_element_and_sups_bound_dense_samples_of_it` — red under an element read at a point of the tile, or a sup read short.
- `a_reading_is_under_the_true_width_by_quadrature` — red under speeds dropped, or no quartering (M7).
- `a_floor_is_its_levels_element_times_its_levels_area` — red under (a).
- `the_length_is_metered_at_the_speeds_of_the_tiles_held_back_too` — red under (b) and M4.
- `a_window_past_the_cells_holds_back_what_no_tile_covers_at_interval` — red under (c) and M9.
- `an_interval_tile_is_read_at_its_elements_floor_and_its_speeds_ceilings` — red under (d), (e) and M4. Self-calibrating: it reads the cell's brackets through `chart_stretch_inf` and bands between them.
- `a_window_past_a_closed_charts_cells_reads_under_its_true_width` — `#[ignore]`d, RED at 891a4f3e68: M-1. Un-ignore with the fix.

Holding for the delta read.
