# Blind correspondence coding: embedwalk/radial-depth (PR 8948) at 2f7c18cc1b, reports A and B

- **Instrument:** rules 6 (pre-registered adjudication) and 7 (blinded adjudication) of the dual-review protocol, as given in `rules.md`.
- **Inputs:** `/home/evan/.local/share/cad-work/sr-8948-coder/A.md`, `/home/evan/.local/share/cad-work/sr-8948-coder/B.md`, `/home/evan/.local/share/cad-work/sr-8948-coder/rules.md`. The PR source was not read: no correspondence needed it.
- **Verdicts:**
  - A: APPROVE-WITH-FIXES. MAJOR 0, MINOR 3, NOTE 4 (numbered 4 to 7), style 8.
  - B: APPROVE-WITH-FIXES. MAJOR 0, MINOR 3, NOTE 7 (numbered 4 to 10), style 9. B's tenth style bullet ("Q8 not exercised") is a coverage statement, not a finding.
- **Coding grain:** one row per underlying defect. A report finding that bundles two separable defects is split across rows, and the split is noted.
- **Evidence codes:** DEM = demonstrated by execution (a mutant run, red or surviving, or a measured value); INSP = by inspection.
- **Not coded as findings:** each report's confirmations of the PR's claims (A's claims 1 to 7; B's NOTEs 4, 6 (main part), 9 and 10), "no foreign comments", and coverage or cleanup statements. Neither report found a counterexample to soundness: A's 9000-pair fuzz run and B's roughly 1900-pair review rows are both DEM and both negative.

## BILATERAL

| # | defect | A | B | severity diverges? |
|---|---|---|---|---|
| 1 | `radial_rows::a_polygons_least_distance_from_a_line_is_read_on_its_edge` cannot tell min from max: every corner reads the same value along `n`. The unsound mutant `least_off` `.reduce(Interval::min)` to `max` survives every PR row (`crates/topo/src/clearance.rs`, `least_off`, about line 5520) | MINOR 3, DEM (48749817408; only two existing `self_intersection_proves_injectivity` sweep rows go red) | MINOR 1, DEM (48754436626; all PR rows green, only B's own review rows go red) | no |
| 2 | The cone write-up `work/embedwalk/coaxial-cone-walls-a-thin-gap-apart-have-no-depth-that-parts-them.md` cites `level_of`, a symbol that does not exist (the code has `lies_at_a_level` and `level_over`) | MINOR 1, INSP | MINOR 3, INSP | no |
| 3 | No PR or unit row pins how `hull_points` reads non-chart hulls (the `Hull::Part` arm): an unsound mutant of the part reading survives every PR row | NOTE 5, DEM (48749867933: box read at its midpoint plus part read at one corner; caught only by three existing sweep rows) | MINOR 2, DEM (48754565306: part's first piece only; 16/16 green) | **yes** (NOTE vs MINOR) |
| 4 | `parted_about_loci`'s `hull` closure repeats `parted_on_faces`'s, and the two treat an empty part differently | style, INSP | style (Q1), INSP | no |
| 5 | `Surface::lies_at_a_level` and `level_over` are two kind matches that must agree by hand (`crates/geom/src/cover/readings.rs`) | style, INSP | style (Q1), INSP | no |
| 6 | `least_off` is O(n²) in hull points per site per pair, which is costly for a large spline net or part; the PR's cost section does not mention it | style (unsure), INSP | NOTE 8 (second half), INSP | **yes** (style vs NOTE) |
| 7 | "A cell's level cover is not memoised" is disclosed in the PR but has no row or schedule | style, INSP | style (Q6, first item), INSP | no |
| 8 | A plane partner cell read whole (`Hull::Chart`) never gets `least_off`'s raise and still reads its near end off the ball. The PR discloses this but schedules no row | MINOR 2 (the consequence half), INSP | style (Q6, second item), INSP | **yes** (MINOR vs style) |

## UNILATERAL A

| # | finding | severity | evidence | notes |
|---|---|---|---|---|
| A1 | `least_off` is a tightening written at the reader, against DESIGN `[one-way.places]` ("written into the arm, never at a reader"); the arm is `Piece::Net` in `crates/geom/src/cover.rs` (about line 2140) | MINOR 2 (spec-deviation half) | INSP | Split from A's MINOR 2; its consequence is bilateral row 8. B reports "Spec deviations: none beyond finding 3 and the disclosed items under Q6" and never names `[one-way.places]`. |
| A2 | Dropping `least_off`'s raise in `range_from` turns nothing red: nothing pins what the raise buys | NOTE 4 | DEM (48749790288) | A power gap, not a soundness gap. Adjacent to bilateral row 1 (a different mutant on the same function) but distinct. |
| A3 | The doc of `lies_at_a_level` and `level_over` says a spindle sheet lies "at its minor radius", but the cover gives it [0, r] (`crates/geom/src/cover/readings.rs`, about lines 132 to 172) | NOTE 6 | INSP | B checks the spindle (`shell_inner` is 0) and finds it sound; B does not raise the wording. |
| A4 | `boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section` looks nondeterministic, and it is in the "identical lists" comparison | NOTE 7 | DEM-ish (observed red on some runs and absent on others), judgement unsure | B did not run the slow-set comparison. |
| A5 | `locus_cover` takes both `hull` and the `points` derived from it, and needs an `unreachable!` to reconcile them | style | INSP | Adjacent to B's style item on `locus_cover`'s doc (B6): same function, but A's point is redundant parameters and B's is an incomplete doc. Coded as distinct. |
| A6 | `least_off` is a third reading of "least distance of a planar thing from a line", beside `face_nearest` and the net's ball | style (likely) | INSP | Same class as A1. Adjacent to B's style item B3 (`hull_points` against `part_support`), which concerns a different pair of readings. |
| A7 | `radial_rows::best_support_gap` hand-copies `support_separation`'s directions without 8945's search, so its premise tests the copy | style (likely) | INSP | |
| A8 | The rows' soundness edge resolves only overestimates above about half a band | style | INSP | Adjacent to B's style item B5 (the carrier rows hold only on coaxial fixtures): both weaken the carrier rows' check, but one is a matter of tolerance and the other of fixture generality. Distinct. |

## UNILATERAL B

| # | finding | severity | evidence | notes |
|---|---|---|---|---|
| B1 | The cell reading's exposure to the plane part's ε concessions is unmeasured: a radial far end read at the part's corners leans on in-plane concessions more directly than a support along a normal | NOTE 5 (residual) | INSP | A's claim 3 names the same concessions but finds them covered by DESIGN's band argument and does not raise them. Coded unilateral. |
| B2 | The upper-bound call passes `self.injective` for `parts` although `parted_on_faces` is not asked there. B judges it harmless if injectivity has no upper bound, and did not confirm that | NOTE 6 (sub-point) | INSP | |
| B3 | The gap between the root and cell readings stays open (the 20ε drum): the cell reading parts it where the root reading refuses | NOTE 7 | INSP | The PR discloses it and an open row covers it. |
| B4 | `least_off`'s direction search reads points and segments only, so it loses power when the nearest point lies inside the face | NOTE 8 (first half) | INSP | Split from NOTE 8, whose second half is bilateral row 6. |
| B5 | `hull_points` takes every quad corner of every piece of a part, where `part_support` takes the meet of a piece's quads: two readings of one structure, the new one looser | style (Q1, likely) | INSP | Adjacent to A6. |
| B6 | The `let mid = \|i: Interval\| …` closure has five production spellings in `clearance.rs` (lines 2872, 2980, 2986, 5537, 5723) and three in tests | style (Q1) | INSP | |
| B7 | The module doc says "three lower bounds of the separation" after naming five sites | style (Q2/Q5, likely) | INSP | doc |
| B8 | The carrier rows' "never parts past the closed-form gap" holds only on coaxial or axis-aligned fixtures; widening them would have been cheap | style (Q3, likely) | INSP, informed by B's general-frame rows | Adjacent to A8. |
| B9 | `locus_cover`'s doc omits that it also returns `None` when `Cover::net` gets no points (unreachable today) | style (Q5, unsure) | INSP | Adjacent to A5. |
| B10 | The level cover for a sphere or torus ignores `within`, though the signature promises "over what `within` holds" | style (Q7, unsure) | INSP | Adjacent to A3 (same readings file), but a different defect. |

## Tally

Rule 6's tests, applied to each finding:

- **(a) Unilateral, and raised as MAJOR.** Neither report raises any MAJOR, so no finding passes (a) and there are no tally candidates.
  - The closest are the DEM test-gap findings, all MINOR or NOTE. All fail (a):
    - bilateral row 1 (MINOR/MINOR): bilateral, not MAJOR;
    - bilateral row 3 (NOTE/MINOR): bilateral, not MAJOR;
    - A2 (NOTE, DEM): unilateral, not MAJOR;
    - A4 (NOTE): unilateral, not MAJOR.
- **(b) Defect class, (c) dedup, (d) demonstrated by execution:** not reached, since nothing passes (a). For the record:
  - (b): A1 is a spec deviation and bilateral row 2 is doc-only, so the doc-only exclusion would remove row 2.
  - (c): dedup was applied at the coding grain. A's MINOR 2 and B's NOTE 8 were each split into two rows.
  - (d): the DEM findings are bilateral rows 1 and 3, A2 and A4.
- **(e) Fair pair: fails.** Both reports say they were interrupted by a machine crash mid-task.
  - A: the crash wiped its scratch notes, so its `clearance.rs` line numbers are approximate. Its clone never finished, so it worked through the API. Separately, and not because of the crash, it did not re-run the `sweep` slow set.
  - B: the crash left its clone unfinished, so it worked through the API, and its review rows were never run at ε 1e-6.
  - Both reports still give complete verdicts and run tables. Even so, rule (e) excludes a pair where either review was interrupted, and here both were. The pair is therefore excluded.

**Final tally: n/a / n/a (A-only tallied / B-only tallied).** The pair is excluded under (e), so it enters as missing data. The candidate count would have been 0 / 0 even without (e), because neither report raises a unilateral MAJOR. Under rule (e) that 0 / 0 must not be entered as zeros.

Unilateral MINORs, recorded in both directions as rule 6 asks: A has 1 (A1); B has none (B's three MINORs are all bilateral).

## Notes

- **Bilateral row 3 (part-hull reading unpinned).** The two mutants differ:
  - A mutated both the box and the part readings at once, and found three existing `self_intersection_proves_injectivity` sweep rows that catch it.
  - B mutated only the part reading (first piece only), and its 16 tests stay green. B's 16 tests did not include those sweep rows, so its result neither confirms nor contradicts A's.
  - I coded the two as one defect: the `Hull::Part` reading in `hull_points` is pinned by no PR or unit row. An argument for splitting them is that A's finding is mainly about box hulls ("covers chart hulls only"). If they were split, a "box hull unpinned" row would go to A-only (NOTE, DEM), and the "part" row would stay bilateral or become B-only at MINOR. Neither choice affects the tally.
- **Bilateral row 1, detail.** The reports differ on whether anything at all catches the mutant: A found two existing sweep rows that go red, and B reports that the three new sweep gate rows stay green. These are different row sets, so the reports do not contradict each other. Both agree that the PR's own rows miss it.
- **A's MINOR 2 is split** into the `[one-way.places]` deviation (A1, unilateral) and its unscheduled consequence (bilateral row 8). B raises only the consequence, as a disclosed and unscheduled item. Coding all of MINOR 2 as unilateral A would turn row 8 into a unilateral B style item. The tally is unaffected either way.
- **B's NOTE 8 is split** into the power loss on a face-interior nearest point (B4) and the O(n²) cost (bilateral row 6).
- **A4 (flaky test) evidence.** A observed it across executions, but only incidentally and not as a targeted probe. A rates it "unsure". I coded the evidence as DEM-ish and not as a clean DEM.
- **Claim confirmations** were left uncoded (see the header). Both reports confirm claims 1 to 3 (arm placement, soundness, no pads). B adds a by-inspection walk through the carriers (NOTE 4) that has no counterpart finding in A.
