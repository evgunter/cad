# PR-9698: blind coding of A.md against B.md

Inputs read: `A.md`, `B.md`, rules 5-7 of `docs/SECOND-REVIEWER-PROTOCOL.md`, and rules 6-7 of `docs/DUAL-REVIEW-PROTOCOL.md`. For format only, an unrelated unit's coding. Nothing else.
This file records what the reports say. It does not judge whether a finding is correct.

Coding rules used here:
- Each row is one underlying defect. When one labelled finding covers several defects, it is split, and the row says so.
- A row is tallied at the higher of its two severities. The "Agree?" column says whether the two labels match.
- If one report gives a finding a severity label and the other raises it only as a style bullet, the row is BILATERAL (cross-tier). Sev for the style side is written "style", and the labelled side counts as higher.
- A has a `## Claims, in order` section beside its NOTE section, with no severity label. A statement there is coded at NOTE level and written "NOTE (Claims n)". B's NOTE section carries its claim checks, so the two are treated as the same tier.
- An unlabelled statement in a report's `## Executed` or `## Rows pushed` section, or in its verdict line, is coded at NOTE level only when it states a finding or a check of a claim, and is written "NOTE (Executed)", "NOTE (Rows pushed)" or "NOTE (verdict)".
- Evidence: DEM means DEMONSTRATED, INSP means BY-INSPECTION. When a report gives no label, the column describes the support it states, such as a measurement, a run, a pushed row or a read. A report's confidence word (sure / likely / unsure) is quoted where it gives one.
- CONTRADICTED marks a row where the two reports state incompatible facts about the same thing. Both statements are quoted.

## 1. Verdicts and self-labelled counts

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES ("One fix is owed before merge (MAJOR-1)") | NOT-MERGEABLE-AS-IS ("Two must-fix items, both small (M1, m1)") |
| MAJOR | 1 (M-1) | 1 (M1) |
| MINOR | 3 (m-1 to m-3) | 5 (m1 to m5) |
| NOTE | 7 (n-1 to n-7), plus 10 unlabelled `## Claims, in order` entries | 9 (n1 to n9) |
| Style bullets | 12 (S1-S12; Q1, Q3-Q7 and a fresh-instance check exercised, Q2 partly, Q8 not done) | 11 (Q1-Q7 exercised, Q8 partly) |
| Rubric: idiom / tests / doc honesty | 3 / 3 / 3 | 4 / 3 / 3 |
| Spec deviations | Reported: layer cake in place of per-cell clipping (nothing owed); closed chart "sound, not exhibited" (false, M-1). Silent: folds now read (m-3); cost of the still-exempt class (m-1) | Reported: the clip-free layer cake (nothing owed). Silent: none found ("The unit's 'sound lower bound' fails at M1") |
| Hosted CI on the head SHA | Green ("gate ok, test (kernel), slow set, lint: success") | Green ("gate, kernel tests, lint, added slow rows"); `interval` and `demos` jobs skipped |
| Executed anything | Yes (probes, runtime mutants, base vs head sweep slice, three ε) | Yes (one instrumented build, runtime mutants, old path beside new in one process, probes) |
| Rows pushed | 7 topo rows in a new file `spline_trim_review_rows.rs` (one `#[ignore]`d, red at the head: M-1) | 6 rows in `spline_trim_area_rows.rs` (one `#[ignore]`d, red at the head: M1) |

## 2. Findings at MAJOR / MINOR / NOTE, de-duplicated

| # | Finding | Raised as | Coding | Sev A | Sev B | A ev. | B ev. | Agree? |
|---|---|---|---|---|---|---|---|---|
| F1 | The length bound fails where the window reaches past a closed chart's cells (past its seam). `Tiling::floors` takes the sups over the tiles only, and `Tiling::of` makes tiles only where a cell overlaps the window, so boundary in the uncovered part is metered at the covered tiles' speeds (A) or by no speed (B). The uncovered area is still held back. The PR body's "the reading stays sound there" is false. Both: the consequence is bounded, the sign is still A's, no honest body is refused; what breaks is the band posture, so a face thinner than the band can be decided. A's unit: closed in u, 10 cells, region u in [0.5, 1.3], reading 0.277 against true widths 0.240 / 0.0250 / 0.0035. B's unit: a tube closed in u, window [0.4,1.3]x[0,1], decides `Positive` up to 0.0766 against a true width 9.5e-4. On a real face: A says `TrimChart::chain` lets a face across a decided-closed seam get such a window, but no face in A's slice does (2391 reads, 0 with uncovered > 0) and A built no real body. B exhibits one: `spline_region_rows`' square tube, face u in [0.9,1.1], 1 tile, `uncovered` 0.06, reads `Ok(Negative)` at three ε; the tube is uniform so the number happens to hold. B also: pre-existing in kind (`window_arms` read only overlapped cells), and `Trim::read_window` takes the query's principal copy where `chart_side` does not. | A M-1 (also A Claims 2 and 5, A spec deviations, A rubric doc honesty); B M1 (also B spec deviations, B rubric doc honesty) | BILATERAL. Both pushed an `#[ignore]`d row red at the head. The real-face evidence differs (see section 6). | MAJOR | MAJOR | DEM at the unit (`Tiling::of` + `chart_winding`); reach through `chart_side` INSP ("unsure") | DEM at the unit, exhibited on a real face ("sure") | Yes |
| F2 | No cap on tile work. A chart whose element reads zero everywhere quarters every tile to full depth and only then answers `NoLever`; the old path failed fast. A: 0.46 s (1 cell), 1.9 s (2x2), 7.65 s (4x4), per `chart_side` call, and at `Interval` one cell with wide control enclosures costs about 5.7 s per read. B: 0.54 s (1 cell), 1.9 s (4), 7.7 s (16), 33 s (64). Both: other work bounds here have a named cap (`AREA_PIECES`); tiles have none. Both: honest charts are cheap (A corpus max 21 reads, 24 ms; B a collapsed side on 16x16 cells, 27 ms). | A m-1 (also A style S6, A Claims 7, A spec deviations "Silent"); B m3 | BILATERAL | MINOR | MINOR | DEM (probe) | DEM ("sure") | Yes |
| F3 | Five mutants no PR row sees: (a) `t` taken as the largest element with another level's held-back area; (b) sups read over the `>= t` tiles only; (c) uncovered area dropped at `Interval` only; (d) element `hi` for `lo`; (e) sups `lo` for `hi`. Both: the body says no row was built for (d)/(e); one can be, and each pushed rows that turn all five red. | A m-2 (also A Claims 6 and 8, A rubric tests); B m4 (split; also B rubric tests) | BILATERAL | MINOR | MINOR | DEM (mutants) | DEM (mutants, "sure") | Yes |
| F4 | The tiling newly decides a region that contains a fold. The old reader enforced the orientation precondition de facto (a zero arm in any cell exempted the window); the tiling does not. A: chart x = (u − 0.37 − 0.2v)², y = v reads `Ok(Positive)`, was `NoLever` on the base; the `Tiling` doc says this is intended but the PR body does not say it; for a collapsed side at the chart's edge no flip arises (INSP); A did not check whether a folded face is refused elsewhere ("likely"). B: a bilinear bow-tie and `cube_topped_by(folded_top())` were `NoLever`, now `Positive` at three ε; B could build no valid face where chart sign and material side disagree ("unsure whether one exists"). | A m-3 (also A Claims 3, A spec deviations "Silent"); B n3 (split) | BILATERAL. B lists no silent spec deviation (see section 6). | MINOR | NOTE | DEM (probe) | run (three ε) | No, A higher |
| F5 | The PR's own row `spline_trim_area_rows.rs:499` calls `body.face_surface(top)`, which turns the slow-set row `live::tests::the_public_surface_door_is_read_only_outside_the_crate` red, naming this file alone. It is in the slow set (`.config/nextest.toml:1802`), so the hosted per-PR run did not take it; the nightly will. | B m1 (also B rubric tests; one of B's two must-fix items) | UNILATERAL-B. See section 6 on A's "slow set ... success". | - | MINOR | - | DEM ("sure") | - |
| F6 | Quartering is gated on `element > 0`, not on what the margin needs. A tile with a positive but tiny element at depth 0 is never quartered. On B's slice 6 reads go `NoLever -> Undecided` (one cell, one tile, depth 0), and 66 of 147 former `NoLever` reads are `Thin` or `Undecided` at ε 1e-6. A nearly collapsed side still exempts. The body's "every read decided" holds for its slice only. B's taste bullet asks to quarter the tile that costs the margin most. | B m2 (also B style, "Taste") | UNILATERAL-B. A's Executed table records `Undecided` 0 -> 6 at f64 but does not raise it. See section 6 for readings that tie it to A S7 or A n-2. | - | MINOR | - | DEM in the corpus; cause "likely" | - |
| F7 | `topo` had no row that quarters a tile: mutants M7 and M8 were red only under the `sweep` wedge row. B pushed one. | B m4 (split; also B rubric tests "no topo row quartered a tile") | UNILATERAL-B. A's Executed records "M7 (wedge row)" red and A pushed a row red under M7, but A does not raise the gap. | - | MINOR | - | DEM (mutants) | - |
| F8 | Stale text: `crates/topo/src/side_reader.rs:764` still lists "every wall with a collapsed side" among the spline reading's exemptions and cites the row. B's class bullet: this is one of several places that cite an exemption class by row; B checked `side_reader.rs`, `validate.rs`, the two rows and README line 58 only. | B m5 (also B rubric doc honesty, B style "Class") | UNILATERAL-B. A S11 raises stale wording at another site (README:58); see section 6. | - | MINOR | - | read ("sure") | - |
| F9 | The PR body's "point values" for the f64 reading (claim 6). Both say the reading is `chart_stretch_inf`'s hull bound, rounded to nearest, over the tile or restricted cell. | A n-1 (also A rubric doc honesty); B n5 (split) | BILATERAL and **CONTRADICTED** on the wording. A: "The body's 'the scalar's point values' misdescribes it". B: "'Point values' in the body means point brackets." | NOTE | NOTE | INSP + sampling | read | Yes |
| F10 | `element > 0.0` in `Tiling::file` is a raw compare on a nearest-rounded floor. Harmless: a noise-sized t gives a margin inside the band. | A n-2 | UNILATERAL-A (see section 6 for a reading with F6) | NOTE | - | INSP | - | - |
| F11 | A third red row on main, beside the two the dispatch named: `sweep a_lofted_lens_blade_certifies_its_sign::..._and_its_number` (slow set, a bit pin) is red on the merge base and the head alike. Not the PR's. | A n-6 | UNILATERAL-A | NOTE | - | run (base and head) | - | - |
| F12 | The brief names the rows branch `boxfinish/review-csl-weights-seal`; the dispatch's name was used instead. | A n-7; B Rows pushed | BILATERAL | NOTE | NOTE (Rows pushed) | read | read | Yes |
| F13 | The body's counterexample to the old gauge ("the gauge reads 0.5") was not measured on the merged code. The merged arm was `spline_chart_arms`' skew-discounted one, per cell; on B's strip chart it read 9.9e-8, far under the true width 0.019. | B n8 (split) | UNILATERAL-B. A n-4 calls the criticism right; see section 6. | - | NOTE | - | measured | - |
| F14 | The Floater-type bound is loose by up to 1e12 at extreme weights (pre-existing). | B n2 (split) | UNILATERAL-B | - | NOTE | - | measured | - |
| F15 | `window = reach.shifted(ou, ov)` is a plain `f64` add at `Interval` too. | B n5 (split) | UNILATERAL-B | - | NOTE | - | INSP ("unsure") | - |
| F16 | Six topo rows failed in B's single-process run of the whole binary. One is F5. The other five (K-record counts, a seeded search, a tolerance row) make no spline side read and were not chased. | B Executed | UNILATERAL-B | - | NOTE (Executed) | - | run | - |
| F17 | The PR's sweep pattern cannot match a direct `stretch_floor(` read: `crates/geom-brep/src/curve_face/spline_face.rs:423` takes a whole-domain floor ("zero where none certifies"). Neither followed the consumer to a verdict. | A style S12 (also A Claims 10); B n9 (split) | BILATERAL (cross-tier) | style | NOTE | INSP ("unsure") | INSP ("unsure") | No, B higher |
| F18 | Claim 1 holds: tile elements are floors and sups are ceilings over whole tiles; the region lies in the window. A: 521 tiles x 3 charts sampled, 12 regions against quadrature; uncovered area an upper bound and region in window by inspection. B: every tile to depth 4 on seven charts against 13x13 samples, worst gap 2e-10; region in window read only. | A Claims 1; B n1 | BILATERAL (confirmation) | NOTE (Claims 1) | NOTE | measured (sampling, quadrature) + INSP | measured (sampling) + read | Yes |
| F19 | Claim 2, the per-channel speed bound (Floater) holds. A: 8000 random rational Béziers, degree 2-6, weights 1e-3..1e3, max speed/bound 0.898, run/bound 0.62. B: 20,000 pieces, same ranges, worst speed/bound 0.999997; `area_terms` runs under their bound on nine extreme nets. Neither checked the book. | A n-5; B n2 (split) | BILATERAL (confirmation) | NOTE | NOTE | DEM (numeric) | measured | Yes |
| F20 | Claim 3, sign: the decided sign is A's. A: decided positive forces A > B ≥ 0 whatever the winding; the width claim is for one winding only; hole loops are handled. B: twice-wound, figure-eight and holed chains read A's sign. | A n-3, A Claims 3; B n3 (split) | BILATERAL (confirmation; F4 is its defect row) | NOTE | NOTE | INSP | run | Yes |
| F21 | Claim 4: no honest body is refused and no read changed sign. A: 38-row sweep slice, base vs head, all rows green at three ε; f64 `NoLever` 152 -> 0, `Interval` 10 -> 0; reads were not paired, so "no sign changed" rests on the rows passing. B: old path beside new in one process over sweep, step-import and topo; `NoLever` 147 -> 0 and 68 -> 0; no sign flip in 3195 reads at four ε. | A Claims 4, A Executed, A verdict ("nothing flips with ε"); B n4 | BILATERAL (confirmation) | NOTE (Claims 4) | NOTE | run (unpaired) | run (paired, one process) | Yes |
| F22 | Claim 6: element `lo`, sups `hi`, areas and runs outward at `Interval`; at f64 the tile reading uses the same door as the old arms (`spline_chart_arms` / `chart_stretch_inf`), so it reads no less than before. Both say the two "invisible" mutants now have a row. | A n-1 (split), A Claims 6; B n5 (split) | BILATERAL (confirmation) | NOTE | NOTE | INSP + pushed row | read + pushed row | Yes |
| F23 | Claim 7, cost on the corpus. A: `chart_side` total f64 494 -> 613 ms, `Interval` 4.6 -> 28.5 ms. B: reads the old path read, median 83 -> 71 us, total 396 -> 306 ms; former `NoLever` 21 -> 65 ms; step-import medians 98 -> 86 us and 158 -> 692 us; "same direction as the body". | A Executed (A Claims 7 points to F2); B n6 | BILATERAL (confirmation). The totals move in different directions over different slices; see section 6. | NOTE (Executed) | NOTE | measured | measured | Yes |
| F24 | Claim 8: the body's mutants go red as it says. A: M1, M4, M7 (wedge row), M9 red; "−B only" red under `a_tile_with_a_small…`. B: M1, M3, M4, M9 red under the named rows; M7, M8 red under the wedge row; "drop the ±B_t sign" red under the small-element row. | A Executed; B n7 | BILATERAL (confirmation) | NOTE (Executed) | NOTE | DEM (mutants) | DEM (mutants) | Yes |
| F25 | Claim 9: the old gauge can overstate the width. A: A_m ≥ λ²·A and P_m ≤ σ_max·P, so the old 2λA/P overstates by up to σ_max/λ. B: with stretch graded over many cells each arm stays near 1, so the old gauge can overstate; not built. Both: no old `Positive` is shown to rest on it (A: every base Positive stays Positive at three ε; B: none became `Thin` in 3195 reads). No row owed. | A n-4, A Claims 9; B n8 (split) | BILATERAL (confirmation; F13 is B's extra point) | NOTE | NOTE | INSP | INSP + run | Yes |
| F26 | Claim 10: the PR's sweep dispositions hold (A: "sweep agrees"; B: `read_window` and `certified_arms` hold as read), apart from F17. | A Claims 10; B n9 (split) | BILATERAL (confirmation) | NOTE (Claims 10) | NOTE | read | read | Yes |
| F27 | The hosted run is on the head SHA and green. | A verdict line; B Executed (run 50692314388; `interval` and `demos` jobs skipped) | BILATERAL (confirmation). See section 6 on the slow set. | NOTE (verdict) | NOTE (Executed) | read | read | Yes |

How the split labels map:
- A M-1 gives F1, with A Claims 2 and 5 and A's spec-deviation line on the closed chart.
- A m-1 gives F2, with A S6, A Claims 7 and A's silent cost deviation. A m-2 gives F3, with A Claims 6 (its mutant tail) and Claims 8. A m-3 gives F4, with A Claims 3 (its fold tail) and A's silent fold deviation.
- A n-1 is split into F9 (the body's wording) and F22 (f64 reads no less). A n-2 gives F10, n-3 gives F20, n-4 gives F25, n-5 gives F19, n-6 gives F11, n-7 gives F12.
- B M1 gives F1. Its `Trim::read_window` sentence is also B's style bullet on `:1455` against `:929` (section 3).
- B m1 gives F5, m2 gives F6, m3 gives F2, m5 gives F8. B m4 is split into F3 and F7.
- B n1 gives F18. B n2 is split into F19 and F14. B n3 is split into F20 and F4. B n4 gives F21. B n5 is split into F22, F9 and F15. B n6 gives F23. B n7 gives F24. B n8 is split into F25 and F13. B n9 is split into F17 and F26.
- Both reports' "layer cake in place of per-cell clipping" is a reported spec deviation with nothing owed; it is listed in the tally, not as a row.

## 3. Style findings

Bilateral:
- `TILE_DEPTHS` and `CHART_HALVINGS` (`spline_trim.rs:888`, `:964`) are parallel arrays, one per rung, joined at `~:1235` by `position()` and an `unreachable!`. B adds that a sixth rung in one indexes past the other at run time. Both rubric idiom lines cite it too (A S1; B first bullet).
- `rect_area`'s `side` closure repeats `area_terms`' `side` closure (`:967`/`:968` and `~:1160`). A adds that it is undisclosed (A S2; B second bullet).
- `deepen`'s doc "the tiling as it was" (`:1071-1073`) is inaccurate. A: it describes state the only caller discards. B: `depth` and earlier levels have already moved (A S5, second half; B fourth bullet).
- The docs of `NoLever` / `Tiling::of` do not list all their causes. A S4: `NoLever` no longer names its cause (it folds "no positive tile" and "a speed unbounded"). A S5: `Tiling::of`'s doc omits its third `None` (no cell overlaps the window). B: `NoLever`'s doc (`:870-874`, `validate.rs:1679`) omits two causes in `Tiling::of`, a window over no cell with area and a cell that is no surface. A partial match on causes (A S4, S5 first half; B fifth bullet).
- `Tiling::isometric()` is one tile of zero area, so the rows through it never exercise the hold-back (A: B_t) (A S8; B seventh bullet).
- The RESTFRONT row's "0 reads over the `sweep` fast set" is a measurement with nothing that re-takes or guards it (A S10; B ninth bullet).

A-only:
- S3 (fresh instance): one global inf floor became one global sup ceiling; a single fast tile meters the whole boundary and can silently turn a decidable face `Thin` or `Undecided`. A curved rational patch reads 0.0017 against a true 0.97 ("likely").
- S7: tiles deepen in lockstep with piece halving, whichever of the two left the margin undecided.
- S9: `Tile.area: Interval` beside `uncovered: f64`, and `floors()` returning bare `(f64, f64)` pairs ("unsure").
- S11: `crates/topo/README.md:58` still describes the cells as metering "the window's arms" and the area as "metered to a length". "Not false" ("unsure").

B-only:
- `spline_trim.rs:1455` against `:929`: two readers of one window handle a closed channel two ways (principal copy; cover as is) ("sure"). Also stated inside B M1.
- `Thin`'s doc (`:875`, `validate.rs:1682`) says "the region is thinner than the band", but only the bound is. The rational 1 m patch reads `Thin` at ε 1e-3 ("likely").
- `spline_trim_area_rows.rs:487`: the window row checks `Tiling::of`'s numbers but never runs them through a reading; the reading-level uncovered row hand-builds its `Tiling` ("likely").

Absorbed into section 2, not counted here:
- A S6 (no named cap on tiles) goes to F2. A S12 goes to F17.
- B's "Taste" bullet goes to F6. B's "Class" bullet goes to F8.

## 4. Tally

| Level | Bilateral | Unilateral-A | Unilateral-B | Severity agreement |
|---|---|---|---|---|
| MAJOR | 1 (F1) | 0 | 0 | 1 of 1 agrees. |
| MINOR | 3 (F2, F3, F4) | 0 | 4 (F5, F6, F7, F8) | 2 of 3 agree (F2, F3). A is higher on 1 (F4, A MINOR, B NOTE). |
| NOTE | 13 (F9, F12, F17, F18-F27) | 2 (F10, F11) | 4 (F13, F14, F15, F16) | 12 of 13 agree. 1 is cross-tier: F17 (A style, B NOTE). 10 of the 13 are claim or CI confirmations (F18-F27). |
| Spec deviation (no severity) | 1 reported (layer cake, both, nothing owed) | Silent per A: folds (F4) and cost (F2), both counted above | Silent per B: none | - |
| Style | 6 | 4 | 3 | - |

CONTRADICTED: 1 row, F9 (NOTE level, also counted above as bilateral).

DEMONSTRATED counts:
- MAJOR: F1 is DEM on both sides at the unit. A's reach through `chart_side` is INSP ("unsure"); B exhibits it on a real face.
- MINOR: DEM on both sides for F2 and F3. F4 is DEM on A's side (probe); B's side is a run with no DEM label. DEM on B's side for F5, F6 (cause "likely") and F7. F8 is a read only.
- So of the 4 unilateral-B MINOR rows, 3 are DEM (F5, F6, F7). There are no unilateral-A MINOR rows.

## 5. Tally candidates

None. The only MAJOR (F1) is BILATERAL, so no row meets rule 6(a) of the dual-review instrument.

## 6. Contradictions and alternative dedup readings

Coded CONTRADICTED:
- **F9.** A says the body's "the scalar's point values" "misdescribes" the f64 reading. B says "'Point values' in the body means point brackets", which reads the phrase as accurate. Both agree on the code: a hull bound rounded to nearest, read through the same door as the old arms. So the disagreement is over whether the body's wording is right, not over the code.

Possible contradictions not coded (the objects or the corpora are not clearly the same):
- **F1 on a real face.** A: "No face in my slice does (2391 reads, 0 with uncovered > 0)", "I did not build a real body", and the reach through `chart_side` is "unsure". B exhibits a real face with `uncovered` 0.06 in `spline_region_rows`' square tube. A's slice (`pinned_corners*` and the wedge row) does not name that row file, so a null result there does not contradict B's witness.
- **The slow set on the hosted run (F5, F27).** A: hosted gate green with "slow set ... success". B: the row F5 turns red is in the slow set, "so the hosted per-PR run did not take it", and B lists only "added slow rows green". If A's "slow set" means the whole slow set ran and passed, this is incompatible with B m1.
- **Cost totals (F23).** A's f64 `chart_side` total goes up (494 -> 613 ms). B's totals go down for reads the old path read (396 -> 306 ms) and up for former `NoLever` reads (21 -> 65 ms), net down. The slices differ (A 38 rows, B 36 rows plus step-import and topo) and so do the methods (A base and head as separate builds, B both paths in one process).
- **Former `NoLever` counts (F21).** A: 152 (f64) and 10 (`Interval`). B: 147 and 68. Different slices.
- **Zero-element cost per cell (F2).** A 0.46 s, B 0.54 s for one cell; the larger sizes agree (1.9 s, about 7.7 s).
- **Silent spec deviations (F4).** A lists "folds now read" as silent. B reports the same fold behaviour (n3) but writes "Silent: none found". This is a difference in classing, not in the facts reported.
- **Claim 9 (F13, F25).** A: "The old-gauge criticism is right." B: right only for a gauge whose arm is the least singular value, and the body's "the gauge reads 0.5" "was not measured on the merged code". A does not discuss the body's 0.5 figure, so the two are not clearly about the same statement.
- **The verdicts.** A asks for one fix (F1); B asks for two (F1 and F5). B's second is a finding A does not raise, so the verdict gap follows the unilateral F5.

Alternative dedup readings:
- **F6 with A S7.** If "tiles deepen in lockstep with piece halving, whichever of the two left the margin undecided" counts as raising "quartering is not driven by what the margin needs", F6 becomes BILATERAL cross-tier (A style, B MINOR). Unilateral-B MINOR would drop to 3. It is coded unilateral because A S7 is about tiles against pieces, and B m2 is about which tiles are quartered.
- **F6 with A n-2.** Both name the `element > 0` compare. A calls it harmless to soundness (rounding noise); B says it leaves reads `Undecided`. If counted as one defect, F6 becomes BILATERAL (A NOTE, B MINOR) and F10 is folded into it.
- **F8 with A S11.** Both are stale prose left by the change, at different sites (`side_reader.rs:764` against `README.md:58`). B's "Class" bullet says it checked README line 58. If counted as one "stale exemption text" defect, F8 becomes BILATERAL cross-tier (A style, B MINOR).
- **F7 into F3.** If "no topo row quarters a tile" is read as part of "mutants no PR row sees", F7 folds into F3 and unilateral-B MINOR drops to 3.
- **B's `Thin` doc bullet with A S3.** Both report a rational patch that reads `Thin` against a much larger true width. If counted as one defect, that style item becomes bilateral.
- **B's `:1455` against `:929` bullet into F1.** B states it inside M1 as well; if folded, it leaves the style counts.
- **F13 into F25, F14 into F19.** Each fold removes one unilateral-B NOTE row and changes no bilateral count.
- **F11 with F16.** Both report red rows not caused by the PR, but different rows (a sweep slow row on base and head against five topo rows in one process). Kept apart.
- **Unlabelled entries not counted.** If A's `## Claims` entries and both reports' Executed, Rows pushed and verdict-line statements are not counted as findings: F16 drops out (B-only); F12 becomes A-only; F18, F21, F23, F24 and F26 become B-only; F27 drops out. F17 stays BILATERAL cross-tier through A S12. The MAJOR and MINOR rows do not change.
