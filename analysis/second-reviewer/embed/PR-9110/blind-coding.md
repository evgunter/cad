# Blind coding: PR 9110, reports A and B, under DUAL-REVIEW-PROTOCOL rule 6

Inputs read: `A.md`, `B.md`, and rules 5 and 6 of `docs/DUAL-REVIEW-PROTOCOL.md`. The first 40 lines of `PR-9120/blind-coding.md` were read for format only. The code, the PR, the R1/R2 reports and git history were not consulted.

Disclosure: the read of the protocol overshot rule 6 and also returned rules 7 to 12. Nothing in them was used; they say nothing about this pair or about which reviewer wrote which report.

Coding conventions used here:

- A finding is one underlying defect (rule 6c). Where one report spreads a defect over several labels (a MINOR and a Style bullet, say), it is one row, carried at the highest severity that report gave it.
- A numbered item that bundles separate defects (B N2, B S10, A's "one guard, three spellings" bullet) is split into one row per defect, each inheriting the item's severity.
- "In passing" means the other report states the same fact but does not label it a finding; rule 6 codes that BILATERAL.
- Demonstration: EXEC = a red probe, a surviving or red mutant, or a measured value; INSP = by inspection.
- Style bullets are findings at severity "style"; the report's own confidence word (`sure` / `likely` / `unsure`) is quoted.
- Verdicts (rule 5): both reports read "APPROVE-WITH-FIXES. No MAJOR."
- Rule 6(e), the fair pair, cannot be assessed from the reports alone. Both reports are complete, both give a wall clock (A "about 1 h 30 min", B "~1h55"), and neither reports an interruption.

## 1. Findings table

| # | Finding | In A | In B | Coding | Class | A demo | B demo |
|---|---|---|---|---|---|---|---|
| F1 | The depth's metre conversion (`metres_per_unit`, the chart's speed) is pinned by no committed row; mutant `no_speed` survives | MINOR 1 | M1; Spec deviations. Adds that the `speed[0].max(speed[1])` lever in `leaving` and `leaves_curve` stays unguarded even by B's probe | BILATERAL, no divergence | test-gap | EXEC (mutant green on 483 rows; probe row kills it) | EXEC (mutant green on 5064 rows; probe row kills it) |
| F2 | The far corner's `line_away` negation is pinned by no row; no row reads a far corner at order two; mutant `far_not_negated` survives | MINOR 2; Spec deviations | M2; Spec deviations | BILATERAL, no divergence | test-gap | EXEC (surviving mutant; a slot probe kills it, head `Of`, mutant `Local`) | EXEC (surviving mutant; no killing row built) |
| F3 | `leaving`'s onward (horn) guard is pinned by no row; the mutant dropping the `== Some(toward(..))` conjunct survives | MINOR 3; Spec deviations | M3; Spec deviations | BILATERAL, no divergence | test-gap | EXEC (surviving mutant; a horn probe is read `alone` under it) | EXEC (surviving mutant; consequence at `graph_read`'s fold-back arm not traced) |
| F4 | No invalid (must-refuse) body exercises this reading at the door: the program rule is met at fixture (presentation) level only | MINOR 4; claims 4 and 6; Rubric | in passing, claim 4 ("I could NOT build an invalid body through public construction … Invalid bodies are covered only at presentation level"); claim 4 is marked HELD | BILATERAL, **MINOR vs in passing** | test-gap | EXEC (`flip_side` and `no_depth` at the door: five must-refuse bodies still refuse, four valid rows still `Embedded`) | INSP (an absence, stated; no door-level mutant run) |
| F5 | The three readers' docs (`leaves_line`, `leaving`, `leaves_curve`) still state the first order alone and are false for the order-two arm | MINOR 5; Style bullet, `sure`. Adds `Leaves::Face` (`11699`) and `present_corner`'s step 1 | M4. Adds that `leaves_line`'s new `line_away` parameter is undocumented | BILATERAL, no divergence | doc-or-claim-only | INSP | INSP |
| F6 | The unit row's "Built and measured" section contradicts the head and the PR body (no box at a point; 21 against 50 splits; the reach figures) | MINOR 6; Spec deviations. Adds that `IsoArc` is still listed among the kinds with a second-derivative form | M5 | BILATERAL, no divergence | doc-or-claim-only | INSP | INSP |
| F7 | `rate_rows.rs:977` doc says "the harmonic, rim and iso line"; the filter keeps harmonic and iso line only | claim 11; Style bullet, `sure` | M6 | BILATERAL, **style vs MINOR** | doc-or-claim-only | INSP | INSP |
| F8 | The contract's "not summed with `on_vertex`" is pinned by nothing: every fixture's vertex gap is zero | NOTE d | N3; Spec deviations | BILATERAL, NOTE both | test-gap (stricter direction only, both say) | EXEC (`sum_gap` survives every row) | INSP (mutant not built) |
| F9 | `side_at_order_two` reads the rate's ends before any `is_certified` ask; the census's "behind" holds in effect, not in order | NOTE f | N4 | BILATERAL, NOTE both | doc-or-claim-only (both call it harmless) | INSP | INSP |
| F10 | The filing `an-arc-rims-second-derivative-has-no-reader` is banded P3 and reads as P4 | NOTE g, `unsure` | N5. Adds that the G1 filing's band is unsure too | BILATERAL, NOTE both | doc-or-claim-only | INSP | INSP |
| F11 | `ChartCurve::second_rate` (`injective.rs:9560`) is `rate_from`'s body copied with the box call changed | Style, `sure` | S1, `sure`. Adds `raw` as a third copy | BILATERAL, style both | code (structure) | INSP | INSP |
| F12 | The reading's own sign reads (the bend, τ_a, `line_away`, the horn's `along`) are hand-written off raw `lo()`/`hi()` at no named site, beside `enclosure_sign_as` | Style, `sure` that it is a second spelling, `unsure` whether a site is wanted | S3, `likely`; claim 10. Adds that the PR's class sweep keys on named sites and so cannot see these reads | BILATERAL, style both | code (structure) | INSP | INSP |
| F13 | The straight-angle (horn) guard has three spellings across the three readers | Style, `likely`; claim 3 | S2, `sure`; claim 3. Adds that `onward` is re-derived though `graph_read` holds it | BILATERAL, style both | code (structure) | INSP | INSP |
| F14 | The bend (η′/η″ over the graph) is written more than once: `leaves_curve` re-derives inline what `bends_off_graph` packages | Style (same bullet as F13), `likely` | S4, `likely`; Class note | BILATERAL, style both | code (structure) | INSP | INSP |
| F15 | `side_at_order_two`'s doc (`10408–10418`) does not carry the bound, its direction or its units; they live in `order_two.rs` | Style, `likely` | S8, `likely` | BILATERAL, style both | doc-or-claim-only | INSP | INSP |
| F16 | The tight row: where `steepest` is exactly zero (the iso line) the ratio falls back to an absolute width, so a wide iso-line box stays green | Style, `unsure` | S10 (third point), `likely`; Rubric | BILATERAL, style both | test-gap | INSP | INSP |
| F17 | `order_two.rs`'s doc does not state what the caller must supply | Style, `unsure`: `metres_per_unit` must be an upper bound; the file is on two branches | S7, `unsure`: `first` must be taken at the shared point and checked to hold zero; the doc frames the body's tangency; `metres_per_unit == 0` is accepted and concedes any depth | BILATERAL, style both; the particulars differ (see judgement calls) | doc-or-claim-only, with a contract-API component on B's side | INSP | INSP |
| F18 | `leaves_curve` shares `advance` between two closures through a `Cell`; the control flow is hard to check | Style, `unsure`. Adds that the vertex's rate is recomputed on every piece | S5, `unsure` (also `graph_jet`'s tuple return, called twice and zipped); S11, `unsure` (the side effect sits in a `&&` chain, so correctness rests on evaluation order) | BILATERAL, style both | code (structure) | INSP | INSP |
| F19 | The reading's reach is bit-exact tangency only: a vertex whose rate enclosure excludes zero by 1e−17 is not read at order two and stays a run or unread | NOTE a ("Not unsound"); Spec deviations (not reported by the author) | not raised | UNILATERAL-A, NOTE | code (completeness) | EXEC (measured rates on two probe fixtures) | n/a |
| F20 | The curve readers' bend is enclosed over the cell's whole columns and is not tightened by halving; a radius-0.999 circle in a 0.04 cell is never signed | NOTE b ("Completeness only") | not raised (claim 1 states the same enclosure as a soundness fact, no defect) | UNILATERAL-A, NOTE | code (completeness) | EXEC (measured bend at every halving) | n/a |
| F21 | A probe (unit circle inside a radius-2 circle, sense flipped, arc shared) is let through at order two by `leaves_curve` and the cell is still presented as a run | NOTE c ("Not chased") | not raised | UNILATERAL-A, NOTE | code (an unexplained anomaly) | EXEC (trace) | n/a |
| F22 | `a_depth_past_the_band_is_not_conceded` pins 1.15 zeros where the measured threshold is between 0.99 and 1.01 | NOTE e; Style, `likely` | not raised | UNILATERAL-A, NOTE | test-gap | EXEC (threshold measured from both ends) | n/a |
| F23 | Metres per unit is the held axis's speed in one reader and the larger of both in the other two; the reason is at neither site | Style, `likely` | not raised as a defect (claim 1 states the same fact with no criticism) | UNILATERAL-A, style | doc-or-claim-only | INSP | n/a |
| F24 | `side_at_order_two` returns `Option<Sign>` while every caller asks only `== Some(Positive)`; a bend away still runs the depth's `decide` | Style, `likely` | not raised | UNILATERAL-A, style | code (structure, cost) | EXEC (119,772 `Negative` against 8,406 `Positive` in the barrel row) | n/a |
| F25 | `bends_off_graph` (`10490`): its naming and the order `struct Jet`, the function, then `impl Jet` | Style, `unsure` | not raised | UNILATERAL-A, style | code (structure) | INSP | n/a |
| F26 | `leaving` (`11803–11813`) puts a second reading, with its heaviest call, inside a match guard | Style, `unsure` | not raised | UNILATERAL-A, style | code (structure) | INSP | n/a |
| F27 | In `leaving` and `leaves_curve` the vertex rate uses `slope_v` at the read curve's own vertex parameter, not the other edge's end column; it encloses η′(0) only up to `|g″|·gap·|h_a′|` | not raised | N1 ("not falsifying"; effect second order in the gap) | UNILATERAL-B, NOTE | code | n/a | INSP |
| F28 | `side_at_order_two`'s "rate holds zero" test is pinned by no row; mutant `rate_not_zero_check` survives | not raised | N2 (first bullet, "only a defence") | UNILATERAL-B, NOTE | test-gap | n/a | EXEC (surviving mutant) |
| F29 | `leaves_curve`'s `s == s_v` check is pinned by no row; mutant `sign_check_dropped_curve` survives | not raised | N2 (second bullet, "only a defence") | UNILATERAL-B, NOTE | test-gap | n/a | EXEC (surviving mutant) |
| F30 | `present_wall` (`9975`) builds a `Jet` and threads it to a reader whose onward guard can never pass there: dead plumbing; `Jet`'s doc omits it | not raised (A lists `present_wall` beyond its changed call as not read) | S6, `likely`; claim 3 | UNILATERAL-B, style | code (structure) | n/a | INSP |
| F31 | Unwrapped doc lines at `injective.rs:10413` and `14252` | not raised | S9, `sure` | UNILATERAL-B, style | doc-or-claim-only | n/a | INSP |
| F32 | The tight row compares the widest piece against the span-global steepest f‴, so one piece's degraded box hides under another's steepness | not raised | S10 (first point), `likely` | UNILATERAL-B, style | test-gap | n/a | INSP |
| F33 | The tight row never measures f64 box widths | not raised | S10 (second point), `likely` | UNILATERAL-B, style | test-gap | n/a | INSP |
| F34 | The arc-rim filing is 60 lines spelling a closed form no code carries | not raised | S12, `unsure` | UNILATERAL-B, style | doc-or-claim-only | n/a | INSP |

## 2. Counts

- Distinct findings: **34**.
- BILATERAL: **18**.
  - MINOR on both sides: 5 (F1, F2, F3, F5, F6).
  - MINOR in A, in passing in B: 1 (F4).
  - style in A, MINOR in B: 1 (F7).
  - NOTE on both sides: 3 (F8, F9, F10).
  - style on both sides: 8 (F11 to F18).
  - Severity divergences: 2 (F4, F7).
- UNILATERAL-A: **8**. MAJOR 0, MINOR 0, NOTE 4 (F19 to F22), style 4 (F23 to F26).
- UNILATERAL-B: **8**. MAJOR 0, MINOR 0, NOTE 3 (F27 to F29), style 5 (F30 to F34).

## 3. Rule-6 tally

Neither report raises a MAJOR, so no finding passes criterion (a). **Tally: A 0, B 0.**

Every unilateral finding against each criterion ((e) is the same for all: no interruption reported, item 4 not assessable from the reports):

| # | Side | (a) unilateral and MAJOR | (b) class | (c) dedup | (d) executed | Tallied |
|---|---|---|---|---|---|---|
| F19 | A | unilateral, NOTE: fails | code: passes | one | EXEC: passes | no |
| F20 | A | unilateral, NOTE: fails | code: passes | one | EXEC: passes | no |
| F21 | A | unilateral, NOTE: fails | code: passes | one | EXEC (a trace, not a shown wrong value): arguable | no |
| F22 | A | unilateral, NOTE: fails | test-gap: passes | one | EXEC: passes | no |
| F23 | A | unilateral, style: fails | doc: fails | one | INSP: fails | no |
| F24 | A | unilateral, style: fails | code: passes | one | EXEC (a count): passes | no |
| F25 | A | unilateral, style: fails | code: passes | one | INSP: fails | no |
| F26 | A | unilateral, style: fails | code: passes | one | INSP: fails | no |
| F27 | B | unilateral, NOTE: fails | code: passes | one | INSP: fails | no |
| F28 | B | unilateral, NOTE: fails | test-gap: passes | one | EXEC: passes | no |
| F29 | B | unilateral, NOTE: fails | test-gap: passes | one | EXEC: passes | no |
| F30 | B | unilateral, style: fails | code: passes | one | INSP: fails | no |
| F31 | B | unilateral, style: fails | doc: fails | one | INSP: fails | no |
| F32 | B | unilateral, style: fails | test-gap: passes | one | INSP: fails | no |
| F33 | B | unilateral, style: fails | test-gap: passes | one | INSP: fails | no |
| F34 | B | unilateral, style: fails | doc: fails | one | INSP: fails | no |

Near misses (none would be tallied without a change of severity):

- **F4** (A MINOR 4). Test-gap, executed on A's side, and B does not label it a finding. It fails (a) twice: it is MINOR, and B's claim 4 states the same absence, so it is coded BILATERAL.
- **F1, F2, F3**. Demonstrated test gaps with surviving mutants in the soundness direction; bilateral and MINOR on both sides. B says of F2 that it "did not show it certifying an invalid body, so this is not a MAJOR"; A says none of its mutants "turned a body `Embedded` that is not valid".
- **F27** (B N1). The only unilateral finding that touches the soundness of the bound itself. It is NOTE, by inspection, and B calls it not falsifying.
- **F21** (A NOTE c). A unilateral, executed anomaly in the reader that A did not chase; NOTE.
- **F19, F20, F22, F28, F29**. Unilateral, executed, class code or test-gap; they fail only (a), at NOTE.

## 4. Not coded

Observations that assert no defect:

- A, tour: the tour at ε 1e−12 traced no order-two ask, so it cannot differ with the reading off. B (N6) did not run the tour and notes the hosted tour check is `skipped`. Both are statements of what was run.
- A claim 8: the body says `flip_side` reddens 9 rows, A's mutant 15; A attributes this to its own mutant flipping all three readers.
- A claims 2 and 5: no fat-box mutant built; the witness corner's geometry not measured independently of the reader.
- A claim 10 and B claim 10: the stated blind spots of each sweep (B's is carried in F12). B's remark that `chord_on` is absent from the body's list is judged by B not a side read.
- B Spec deviations: "bend away → one-run reading" delivered in an equivalent form.
- B N5: the G1 filing's counts not re-measured.
- Both reports' rubric scores (3 / 3 / 3 on each side) and "not read" lists.

## 5. Judgement calls that would move a count

1. **F4 as BILATERAL.** B states the absence inside a claim it marks HELD and draws no fix from it. Read as "never mentioned as a defect", F4 is UNILATERAL-A MINOR: bilateral 17, unilateral-A 9 (1 MINOR). The tally stays 0.
2. **F17 merged.** A and B both fault `order_two.rs`'s doc for not stating the caller's obligations, but name different obligations. Split, it is one UNILATERAL-A style and one UNILATERAL-B style (or two on B's side if `metres_per_unit == 0` is taken as a contract finding of its own): distinct 35 or 36, bilateral 17.
3. **F18 merged.** A's `Cell` bullet, B's S5 and B's S11 are coded as one defect (the shared `advance` side effect). Taking S11 (evaluation order) or S5's `graph_jet` tuple as separate adds one or two UNILATERAL-B style rows.
4. **F13 and F14 split.** A gives them in one bullet, B in two (S2, S4). Merged, distinct is 33 and bilateral 17.
5. **B S10 split three ways** (F16 bilateral, F32 and F33 unilateral-B). Kept whole it is one BILATERAL style row: distinct 32, unilateral-B 6.
6. **B N2 split in two** (F28, F29). Kept whole, unilateral-B NOTE is 2.
7. **F23 as UNILATERAL-A.** B states the same fact (held axis for the line, the larger of two for the graph) with no criticism. Under a loose reading of "in passing" it is BILATERAL.
8. **F7's severity on A's side.** A cites it in claim 11 beside MINOR 5 and MINOR 6 as falsifying, but labels it only in Style; coded style. Read as MINOR it is no divergence.
9. **F22 carried at NOTE**, the higher of A's two labels (NOTE e and a Style bullet).
10. **F19 and F28 kept apart.** Both concern the "rate holds zero" test: A that it limits reach, B that no row pins it. Coded as two defects.
11. **Sub-points folded into bilateral rows**, not counted: B's "max lever still unguarded" (F1), B's undocumented `line_away` (F5), A's `IsoArc` line (F6), B's G1 filing band (F10), B's `raw` as a third copy (F11).
