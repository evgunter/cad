# Blind coding of reviews A and B, PR 9703 at head e510a51dd3 (rule 6)

Sources read: `rules-5-6.md`, `A.md`, `B.md`, `format-example.md` only. Both verdicts: APPROVE-WITH-FIXES (A adds: read as NOT-MERGEABLE-AS-IS if a false tracker item blocks on its own).

Columns: **Side** = BILATERAL / UNI-A / UNI-B. **Sev** = as each report labels it. **Demo** = exec (demonstrated by execution) or insp (inspection only).

## Findings

| # | Finding | Side | A sev | B sev | Divergence | Class | A demo | B demo |
|---|---------|------|-------|-------|------------|-------|--------|--------|
| 1 | Nothing pins that the upper end of the gap's enclosure is what is decided: a middle-value mutant survives every committed row and the strut row | BILATERAL | MINOR (m1) | MAJOR (MAJOR 1) | MINOR vs MAJOR | test-gap | exec: mutant `mid` survives, 758/758 green, strut green | exec: mutants 3 (partials' middles) and 7 (norm's middle) survive; own probe red on both |
| 2 | The filed P2 item (and the P1 item's closing section, the PR body's "Filed, P2", `departure_floor.rs`'s module doc) reports a `review_curved` departure refusal that does not exist at head: all four verdicts read `Embedded` | UNI-A (B addresses the filing and affirms it: claim 6 HELD, "says what was measured and no more") | MAJOR (M1) | not raised; contradicted | n/a | doc-or-claim (A's own label) | exec: verdict probe at head, also under `sum` and `rootsq` | n/a (B did not run the row) |
| 3 | The `review_curved` refusal pin is red at head (pre-existing); the PR body's "its pin is unchanged" omits that. B adds: the refusal shape has no green sweep pin | BILATERAL | part of M1 (MAJOR) | unlabelled (claims 4 and 6) | MAJOR-part vs unlabelled | doc-or-claim (+ test observation) | exec: ran the row, red | insp: "I did not run that row" |
| 4 | `present_walls`' widening of the cell to the vertex is pinned by no row; pre-existing | BILATERAL | MINOR (m2) | MINOR (MINOR 2) | none | test-gap | exec: mutant `unwidened` survives | exec: mutant 4 survives |
| 5 | "Exact on a constant-speed chart (a plane's, a cylinder's)" / "sharp on every chart" is false for a cylinder over a rectangle; costs depth, not correctness | BILATERAL | MINOR (m3) | MINOR (MINOR 1) | none | doc-or-claim | exec: strut trace, bounds 1.147–1.396, 38 of 272 readings | exec: strut trace, 1.020e-9 against 8.548e-10 |
| 6 | `docs/predicate-dimension-audit.md:832` still gives the cross-term-dropped formula; stale before and after (A adds, as style: audit rows are not swept as a class) | BILATERAL | MINOR (m4) | MINOR (MINOR 4) | none | doc-or-claim | insp | insp |
| 7 | The PR body and brief say the module doc's concessions paragraph was edited; the hunk is in `chart_regular`'s doc, and the module section is unchanged and still true | BILATERAL | MINOR (m5) | NOTE (NOTE 2) | MINOR vs NOTE | doc-or-claim | insp | insp |
| 8 | Unreported behaviour change: an exactly zero gap under an unread spline jet now reads one point (old: two); `rect_jet`'s doc says the whole line "decides nothing". Sound | UNI-B | not raised | MINOR (MINOR 3) | n/a | doc-or-claim (behaviour change, per B's label) | n/a | exec: probe under mutants 0 and 1 |
| 9 | `each_solid_is_embedded` passes on a union with no solids: `verdicts` asserts no record, not a non-empty list | UNI-B (A states the opposite, see disagreements) | not raised; contradicted | MINOR (MINOR 5) | n/a | test-gap | n/a | insp |
| 10 | The concession that the other edge's end may lie past `R` is stated, not bounded, and not new; unbounded on a creased spline net. B adds, as style: "which no reading bounds" asserts a limit nothing pins | BILATERAL | NOTE (N2) | NOTE (NOTE 1) + style (`sure`) | none on severity | contract-API | insp ("by inspection only") | exec: kinked-net probe reads one point at 10ε; 24 of 160 strut readings in the conceded case |
| 11 | The tilt −0.4 pose has a true gap 0.962ε and passes only once the cell is narrow enough for the over-read of row 5 to fall under the band | BILATERAL | NOTE (N1) | inside MINOR 1 | NOTE vs MINOR-part | observation | exec: trace | exec: trace, passes at 0.985ε |
| 12 | On a skewed chart the measure no longer bounds each axis's levered gap by the band (`(d, −d)` passes up to 5ε); argument checked, module bullet stays true | UNI-A | NOTE (N3) | not raised | n/a | contract-API (observation, declared no defect) | insp | n/a |
| 13 | "Decide `Zero` at `SELF_INTERSECTION_CORNER_VERTEX`" is spelled three times (`on_vertex`, `chord_on`'s `one`, the new row helper `within_band`); A: premises test a copy; B: the constant's doc describes only `on_vertex`'s quantity. A's N4 (`chord_on` decides the same site on a 3-D distance) folded in | BILATERAL | style (`sure`) + NOTE (N4) | style (`sure`) | none | code (structure) | insp | insp |
| 14 | A's `diag` spelling reds 9 rows where the author's "G read diagonal only" reds 1; untraced | UNI-A | NOTE (N5) | not raised | n/a | observation | exec: mutant | n/a |
| 15 | `on_vertex`'s doc never says which end of the enclosure is decided (same underlying gap as row 1, on the prose side) | UNI-A | style (`likely`) | not raised | n/a | doc-or-claim | insp | n/a |
| 16 | The jet travels as a bare triple of `Vec3<Interval>`; `on_vertex` discards its third member | BILATERAL | style (`likely`) | style (`likely`) | none | code (structure) | insp | insp |
| 17 | The triple is `rect` in `leaves_curve` and `jet` elsewhere; B adds a shadow of the curve's `Jet` in `graph_read` | BILATERAL | style (`likely`) | style (`sure`) | none | code (naming) | insp | insp |
| 18 | The gap enters by `Margin::of`, whose door contract excludes a quantity needing a lever / names other doors; not new | BILATERAL | style (`unsure`) | style (`likely`) | none | contract-API | insp | insp |
| 19 | "The callers hand `R`'s jet" is loose for `present_walls` | UNI-A | style (`likely`) | not raised | n/a | doc-or-claim | insp | n/a |
| 20 | Cross-crate citations by name and prose numbers (`0.78ε`–`0.96ε`, `1.02ε`–`1.12ε`) in the strut row's doc that nothing recomputes | UNI-A | style (`sure` / `unsure`) | not raised (B confirms the numbers are right) | n/a | doc-or-claim | insp | n/a |
| 21 | PR body's "at 1e-6 and 1e-12" not found or run; the row runs at `Tol::witness()` | UNI-A | style (`unsure`) | not raised (B ran both: 6/6 `Embedded`) | n/a | doc-or-claim | insp | n/a |
| 22 | The P1 item stays `dispatched`; A: nothing it names still refuses; B: stale title and line numbers | BILATERAL | style (`likely`) | style (`likely`) | none | doc-or-claim | insp | insp |
| 23 | Does the fix mint the defect it closes? No fresh instance found | UNI-A | style (`likely`, no finding) | not raised | n/a | observation | insp | n/a |
| 24 | `on_vertex` bounds the image distance through the rectangle's partials instead of evaluating the surface at the two points, which is what needs the "segment in `R`" premise | UNI-B | not raised | style (`unsure`) | n/a | code (design) | n/a | insp |
| 25 | Thirty-five lines of doc for a one-line body; the cone sentence describes `rect_jet` | UNI-B | not raised | style (`likely`) | n/a | doc-or-claim | n/a | insp |
| 26 | `graph_read` reads `rect_jet` again for a rectangle `leaves_curve` already read | UNI-B | not raised | style (`unsure`) | n/a | code | n/a | insp |
| 27 | `span_rows.rs` row doc tells history and cites an embedded row for a refusal (A reads the same edit as forced by the rename, no finding) | UNI-B | not raised | style (`likely`) | n/a | doc-or-claim | n/a | insp |
| 28 | `#[track_caller]` on `verdicts`, whose panics are in closures and an `assert!` | UNI-B | not raised | style (`unsure`) | n/a | test code | n/a | insp |
| 29 | Untouched `injective::` rows at or over the 0.25 s bar (A: two, 0.21–0.24 s alone; B: eight, 0.41–29.3 s under load, all already in the slow set) | BILATERAL | claim note (6) | claim note (6) | none | observation | exec | exec |
| 30 | Cited hosted runs resolve to `success` on the head; the head's other checks were still in progress | BILATERAL | claim note (6) | NOTE (NOTE 3) | none | observation | exec | exec |
| 31 | The affine-frame path was read, not probed | BILATERAL | claim note (1) | claim note (1) | none | observation (coverage) | insp | insp |

Counts: 31 findings; 16 BILATERAL, 8 UNI-A, 7 UNI-B.

## Factual disagreements

1. **The P2 filing (row 2).** A: claim 6 falsified; the item reports `A ∪ B: Refused(… Departure)` and at head all four verdicts are `Embedded`, measured. B: claim 6 HELD; "the filing says what was measured and no more". B did not run the row. A's side is the executed one.
2. **Whether `verdicts` checks non-emptiness (row 9).** A: "the build, non-empty and no-record checks moved into `verdicts`, which both helpers call". B: "`verdicts` asserts no record, not a non-empty list". Both by inspection; neither executed.
3. **What the author reported as not run.** A: author-reported deviations "none" (and lists "not run: geom-brep's tests" under not-reported while calling it disclosed). B: author reported the full slow set and geom-brep's tests as not run.
4. **Claim 5's label, not its facts.** A: "held for the measure, not for m1 and m2". B: "FALSIFIED for two mutants". The surviving mutants are the same (rows 1 and 4).

Not contradictions: row 21 (A doubts the ε sweep, B ran it green); strut row time (A 4.5 s, B 2.8 s alone); rubric (A: test 4, doc 2; B: test 3, doc 3).

## Tally (rule 6 a–e)

**0 for A, 0 for B.**

- Row 2 is the only unilateral MAJOR. It is demonstrated by execution, and fails (b): doc-or-claim, by A's own label.
- Row 1 is B's only MAJOR. It is test-gap and executed, and fails (a): A raised the same gap as MINOR m1, so it is BILATERAL with a severity divergence.
- (e): neither report says it was interrupted or truncated. A discloses one stash-and-restore during a build. Item 4 is not in the files read, so it is not assessed here.

## Close calls that could change the tally

1. **Row 2's class.** If a false tracker item, or the red pin it sits beside, is read as contract-API or test-gap, row 2 would count: tally 1 for A. Against: A labels it "doc or claim only" and "no code change is asked for", and the red pin predates the unit.
2. **Row 2's side.** B mentions the filing, to affirm it. Coded UNI-A because B never raises the defect. Coding it BILATERAL would not change the tally.
3. **Row 1's dedup.** B's mutant 3 (partials at their enclosures' middles) is not literally A's `mid` (the decision handed the gap's middle, which is B's mutant 7). Split into two defects, mutant 3 would be a UNI-B MAJOR, test-gap, executed: tally 1 for B. Coded as one under (c): both say that no row reds when the bound degrades to a middle value.
4. **Rows 2 and 3.** Split here because B mentions the red pin but not the stale item. Merged, the whole would be BILATERAL and still excluded.
