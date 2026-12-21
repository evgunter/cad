REVIEW of PR 9698 (boxfinish/collapsed-side-lever) at frozen head 891a4f3e68, merge base 553da751c4.

VERDICT: NOT-MERGEABLE-AS-IS. Two must-fix items, both small (M1, m1). The layer-cake area floor, the tile bounds, Floater's bound, the sign argument and the no-honest-refusal claim all held under execution.

## MAJOR
M1. The length bound reads no speed where the window passes a closed chart's seam. DEMONSTRATED (unit level), exhibited on a real face. sure.
  `spline_trim.rs` `Tiling::floors` takes the sups over the tiles alone, and `Tiling::of` makes tiles only where a cell overlaps the window. On a closed chart the loops' window is in the cover, so the part past the knot domain has no tile. Its AREA is held back (`uncovered`), but the boundary running there is bounded by no speed. The body's "the reading stays sound there" is false for the length.
  - Unit: a tube closed in `u`, ten cells, window `[0.4,1.3]x[0,1]`. True A_m 1.913, P_m 4007 (quadrature over the wrapped window), true width 9.5e-4. Tiles' sup|S_u| 10.95 against 2.0e4 past the seam. The reading decides `Positive` up to a band zero of 0.0766: 80 times the width.
  - Real face: `spline_region_rows`' square tube, face `u in [0.9,1.1]`, through `chart_side`: period on one channel, window u (0.9,1.1) against domain (0,1), 1 tile, `uncovered` 0.06 (half the window), reads `Ok(Negative)` at eps 1e-9, 1e-6 and 1e-12. That tube is uniform, so the number happens to hold there. This is claim 5's face: it reads.
  - Consequence is bounded: the sign is still A's, so no honest body is refused and no wrong bit newly passes. What breaks is "a sound lower bound on the metric mean width": a face thinner than the band can be decided instead of `Thin`.
  - Pre-existing in kind (`window_arms` also read only overlapped cells), but this PR states the soundness. `Trim::read_window` in the same file takes the query's principal copy; `chart_side` does not.

## MINOR
m1. The PR's own row turns a slow-set row red. DEMONSTRATED. sure. `spline_trim_area_rows.rs:499` (`a_window_past_the_charts_cells_holds_back_what_no_tile_covers`) calls `body.face_surface(top)`. `live::tests::the_public_surface_door_is_read_only_outside_the_crate` scans the crate for that door and fails naming this file alone. It is in the slow set (`.config/nextest.toml:1802`), so the hosted per-PR run did not take it; the nightly will.
m2. Quartering is gated on `element > 0`, not on what the margin needs. DEMONSTRATED in the corpus. likely (cause). A tile that reads a positive but tiny element at depth 0 is never quartered. On my sweep slice 6 reads go `NoLever -> Undecided` at the run's eps, each one cell, one tile, depth 0 (`tiles=(1,0,0)`); 66 of the 147 former `NoLever` reads are `Thin` or `Undecided` at eps 1e-6. A nearly collapsed side still exempts. The body's "every read decided" is its slice's, not mine.
m3. No cap on tile work. DEMONSTRATED. sure. A chart whose element reads zero everywhere costs 0.54 s per cell at CI's opt level (1 cell 0.54 s, 4 cells 1.9 s, 16 cells 7.7 s, 64 cells 33 s), then `NoLever`. The old path failed fast. PR 9650 restored a total cap on the ladder's work (`AREA_PIECES`); tiles have none. Honest charts are cheap: a collapsed side on 16x16 cells, sliver loop, 27 ms.
m4. Five mutants no PR row sees. DEMONSTRATED. sure. Each is red only under a row I pushed:
  - `t` taken as the largest element with another level's hold-back;
  - sups read over the `>= t` tiles only;
  - uncovered area skipped at `Interval` only;
  - element `hi` for `lo`; sups `lo` for `hi`. The body says no row was built for these two; one can be, and is pushed.
  Also M7 and M8 were red only under the `sweep` wedge row: `topo` had no row that quarters a tile. Pushed one.
m5. Stale text. sure. `crates/topo/src/side_reader.rs:764` still lists "every wall with a collapsed side" among the spline reading's exemptions and cites the row.

## NOTE
n1. Claim 1, executed. Every tile to depth 4 on seven charts (triangle, lune, rational weights 0.05 to 20, sphere octant, bow-tie, dome, `folded_top`) against 13x13 samples: no element above the sampled minimum, no sup below the sampled maximum (worst gap 2e-10, finite-difference noise). The region lies in the window: read only.
n2. Claim 2, Floater. 20,000 random rational pieces, degree 2 to 6, weights 1e-3 to 1e3: worst speed/bound 0.999997. `area_terms` on nine extreme nets: every measured run under its bound. The bound is loose by up to 1e12 at such weights (pre-existing). NURBS Book not consulted.
n3. Claim 3. Twice-wound, figure-eight and holed chains read A's sign (run). The orientation assumption is PR 9650's, but the old reader enforced it: arms gated positive over the whole window meant no vanishing normal there. Tiling newly decides such faces. A bilinear bow-tie (`S_u x S_v` reverses across an interior collapsed line) was `NoLever`, now `Positive` at all three eps; `cube_topped_by(folded_top())` was `NoLever`, now `Positive`. I could build no valid face where chart sign and material side disagree (the bow-tie's 3-D loop is a figure-eight). unsure whether one exists.
n4. Claim 4. Differential in one process, old path beside new: sweep `pinned_corners*` + `a_lone_flipped_spline` (36 rows, 2466 reads), step-import `all` (340 rows, 716 reads), topo (13 reads). No read changed sign. `NoLever` 147 -> 0 and 68 -> 0. All rows green. At eps 1e-3, 1e-6, 1e-12 beside the run's: no sign flip in 3195 reads; reads move between a side, `Undecided` and `Thin` only.
n5. Claim 6. Element `lo`, sups `hi`, areas and runs outward: read, and pinned by the pushed row. At `f64` the tile reading is `chart_stretch_inf`'s hull bound in round-to-nearest over the restricted cell, the same door the old arms read; it reads no less than before. "Point values" in the body means point brackets. By inspection, unsure: `window = reach.shifted(ou, ov)` is a plain `f64` add at `Interval` too.
n6. Claim 7, cost re-take (opt 1). Reads the old path read (2319): median 83 -> 71 us, total 396 -> 306 ms. Former `NoLever` (147): 64 -> 255 us, max 8.4 ms, total 21 -> 65 ms. Step-import: 98 -> 86 us and 158 -> 692 us. Same direction as the body.
n7. Claim 8. Re-ran M1, M3, M4, M9 (red under the rows the body names) and M7, M8 (red under the wedge row). "Drop the +-B_t sign" is red under the PR's small-element row.
n8. Claim 9. The counterexample is right for a gauge whose arm is the least singular value. The merged arm was `spline_chart_arms`' skew-discounted one, per cell. On my strip chart (one transition cell) it read 9.9e-8, far under the true width 0.019, not 0.5; "the gauge reads 0.5" was not measured on the merged code. With the stretch graded over many cells each arm stays near 1, so the old gauge can overstate; I did not build that. No old `Positive` became `Thin` in 3195 reads. No row owed.
n9. Claim 10. `read_window` and `certified_arms` dispositions hold as read. The sweep's grep cannot see `stretch_floor(` read directly: `geom-brep/src/curve_face/spline_face.rs:423` takes a whole-sheet floor ("zero where none certifies") beside a windowed sup. Not followed to a verdict. unsure.

## Spec deviations
- Reported: the clip-free layer cake in place of per-cell clipping. An improvement; nothing owed.
- Silent: none found. The unit's "sound lower bound" fails at M1.

## Rubric
- Idiom/structure 4: small generic `Tiling`, one predicate; two ladders tied by a value lookup.
- Test quality 3: no topo row quartered a tile, five mutants unseen, one new row trips a scan row.
- Doc/comment honesty 3: soundness past the seam asserted, `Thin` text, one stale citation.

## Style
Exercised Q1 (prose grep and constants grep on `spline_trim.rs`), Q2, Q3, Q4, Q5, Q6, Q7. Q8 partly: I read `spline_trim.rs` lines 1-500, 660-800, 850-1310, 1365-1505, 1770-1810 and all of `spline_trim_area_rows.rs`, not the whole file.
- `spline_trim.rs:964` and `:888`. `TILE_DEPTHS` and `CHART_HALVINGS` are two arrays "one per rung", joined at `:1235` by `position(|&r| r == rounds)` and an `unreachable!`. A sixth rung in one indexes past the other at run time. sure.
- `spline_trim.rs:968` and `:1160`. The same `side` closure twice, one added here. sure.
- `spline_trim.rs:1455` against `:929`. Two readers of one window handle a closed channel two ways (principal copy; cover as is). sure.
- `spline_trim.rs:1071-1073`. `deepen`'s doc says the tiling is "as it was" where a quarter does not read; `depth` and earlier levels have already moved. sure.
- `spline_trim.rs:870-874`, `validate.rs:1679`. `NoLever`'s doc omits two causes in `Tiling::of`: a window over no cell with area, and a cell that is no surface. likely.
- `spline_trim.rs:875` (`Thin`), `validate.rs:1682`. "The region is thinner than the band", but only the bound is. The rational 1 m patch reads `Thin` at eps 1e-3. Older wording, wider gap now. likely.
- `spline_trim.rs:1062-1070`. `Tiling::isometric` is one tile of zero area holding any region: every row through `signed_area_sign` runs with the hold-back switched off. likely.
- `spline_trim_area_rows.rs:487`. The window row checks `Tiling::of`'s numbers but never runs them through a reading; the reading-level uncovered row hand-builds its `Tiling`. likely.
- RESTFRONT row line 48, "0 reads over the `sweep` fast set": a measurement in a tracker row with nothing that re-takes it. likely.
- Taste: I would quarter the tile that costs the margin most, not only tiles that read zero (m2). unsure.
- Class: m5 is one of several places that cite an exemption class by row; I checked `side_reader.rs`, `validate.rs`, the two rows and README line 58 only.

## Executed
- One instrumented build of the head (opt 1, line tables): runtime mutant switches, the merge base's `chart_winding` and `area_terms` beside the new ones, a per-read log. Probes as above.
- Hosted run 50692314388 is on the head SHA: gate, kernel tests, lint, added slow rows green; its `interval` and `demos` jobs are skipped.
- Not run: clippy on my rows; the tour; an editor-core slice; the merge base as its own build.
- Six topo rows failed in my single-process run of the whole binary. One is m1. The other five (K-record counts, a seeded search, a tolerance row) make no spline side read and I did not chase them.

## Rows pushed
`boxfinish/review-collapsed-side-lever-B` @ ba3da7e3d9 (the dispatch's name; the brief's text says `boxfinish/review-csl-weights-seal`). All in `spline_trim_area_rows.rs`, green on the head but the last:
- `a_floor_reads_the_element_its_hold_back_was_taken_at`: red under largest-`t`, and M3.
- `a_tile_held_back_from_the_area_still_bounds_the_boundarys_speed`: red under sups over `>= t` tiles, M3, M4.
- `an_enclosures_tile_reads_its_elements_floor_and_its_speeds_ceilings`: red under element `hi`, sups `lo`, M4.
- `window_no_tile_covers_is_held_back_at_an_enclosure_scalar`: red under Interval-only skip, M1, M9.
- `a_one_cell_wall_with_a_collapsed_side_reads_its_side_off_its_quartered_tiles`: red under M7, M8.
- `a_window_past_a_closed_charts_seam_reads_no_width_its_boundary_does_not_have`: `#[ignore]`d, red on the head (M1).

Holding for the delta read.
