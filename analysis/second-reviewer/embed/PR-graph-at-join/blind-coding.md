# Blind coding of reviews A and B, PR 9679 at head 4de44b4752b (rule 6)

Sources read: `rules-5-6.md`, `A.md`, `B.md`, `format-example.md` only. Both verdicts: APPROVE-WITH-FIXES.

Columns: **Side** = BILATERAL / UNI-A / UNI-B. **Sev** = as each report labels it. **Demo** = exec (demonstrated by execution) or insp (inspection only).

## Findings

| # | Finding | Side | A sev | B sev | Divergence | Class | A demo | B demo |
|---|---------|------|-------|-------|------------|-------|--------|--------|
| 1 | `CarrierLaps::parts` counts laps by a rounded f64 `floor` over a rounded width, so a range within an ulp of a lap boundary loses a lap; `enclosure` / `eval` / `deriv` then read one side of the join alone. The doc at `:1831-1834` ("the lap count is an integer … rounded outward") is false there (A S3; B M1, S8) | BILATERAL | MAJOR (M1) | MAJOR (M1) | none | code (+ doc claim) | exec: red probe, enclosure x [0.99999999999984, 1.0] misses the end's 1.000000001; `lap_of(t1.next_down())` = 1 measured | exec: p6 red (lap-0 part dropped, `graph_slope` is `Some` through a cusp), p7 red (point missed by the whole 1e-3 gap); p2 tabulates 216 readings, 2 misses |
| 2 | Float width written again beside PR 9647's outward-enclosed `Lap` width (`CarrierLaps`' `w`, `Params::lap`, `edge_piece`'s `+ width`): "the fix minting the defect it follows". Root of #1 | BILATERAL | style (S1, sure) | style (S1, sure) | none | code (structure); deduped into #1 for any tally purpose | insp (measured `t0 + w` = `t1.next_down()`) | insp |
| 3 | No row reads a range starting or ending within ulps of a lap boundary (the start `edge_piece` itself makes) | BILATERAL | style (S7, part) | in M1's last bullet; rubric | style vs unlabelled | test-gap (same defect as #1) | insp | insp |
| 4 | `graph_pieces:23221` still reads the bare carrier past its span for the choice of `t`; liveness / refusal risk, not unsound. PR body silent on it (A S5; B S14) | BILATERAL | MINOR (m1) | MINOR (m2) | none | code (completeness) | exec: probe, y direction reversed | exec: p4 |
| 5 | The join's gap is never read and the graph's argument needs it zero; `Junction` hulls the same step between two edges, a closed spline's own join gets none; neither argued nor listed as a concession (A S4; B S7) | BILATERAL | MINOR (m2) | MINOR (m1) | none (same label; B adds a probe) | contract / doc-or-claim, possibly code | insp ("no site to mutate") | insp + exec at an exaggerated gap (p1, passes and shows the step) |
| 6 | The cut is not rounded outward at f64: shift is n·fl(w), not n·(t1−t0); same in `Params::lap` and `nearest` | UNI-A (B states the opposite: "the cut itself is outward") | MINOR (m3) | not raised; contradicted | n/a | doc-or-claim (+ code) | insp | n/a |
| 7 | `Params::lap`'s construction site is unpinned: `params_nolap` survives 728/728; disclosed in the row doc, no schedule (A S6; B S11) | BILATERAL | NOTE (n2) + style (S6, sure) | MINOR (m3) | NOTE/style vs MINOR | test-gap | exec: mutant survives | exec: mutant survives |
| 8 | ±2-lap refusal unpinned: mutant (`nolimit` / `no_refusal`) survives 728/728; B adds the bound has no reason at the site (S12) | BILATERAL | NOTE (n4) | MINOR (m4, part) | NOTE vs MINOR | test-gap | exec: mutant survives | exec: mutant survives |
| 9 | `closed_geom` (closed decided from geometry) survives 728/728: no row has such an edge | BILATERAL | NOTE (n1; "harmless") | MINOR (m4, part) | NOTE vs MINOR | test-gap | exec: mutant survives | exec: mutant survives |
| 10 | A refused lapped read is a value (whole line / whole space), taken by `pmid` for the heading; harmless today (A S11; B S13) | BILATERAL | NOTE (n4) + style (unsure) | NOTE (n2) + style (unsure) | none | code (API shape) | insp | exec (p3: unreached) |
| 11 | Pre-existing: every curve zero built `periodic: true`, so a spline zero without `lap` is moved by ±2π; unargued for a span over a turn | BILATERAL | NOTE (n2) | NOTE (n3) | none | code (pre-existing) | insp | insp |
| 12 | A point 0.1·w past the join read lapped gives `deriv` = whole space (refusal only) | UNI-A | NOTE (n5) | not raised | n/a | code (observation) | exec: probe | n/a |
| 13 | A point reading exactly at some lap boundaries refuses (`t0.next_down()`, `fl(t0+2w)`); conservative | UNI-B | not raised | NOTE (n1) | n/a | code (observation) | n/a | exec: p2 |
| 14 | Comment `:22916-22917` says `t0 + width` "rounds a step past" the span's end; measured a step short | UNI-A | style (S2, sure) | not raised | n/a | doc-or-claim | exec: measured | n/a |
| 15 | Enclosure assertions in `points_a_lap_on` are `meets` (overlap); a degraded or whole-line enclosure passes | BILATERAL | style (S7, part) | style (S9, likely) | none | test-gap | insp (2-ulp `inward` mutant red only through the width assert) | insp |
| 16 | No fixture with a gap at the join (every join exact) | UNI-A (B builds its own gap fixture in p1 but does not name the missing row) | style (S7, part); rubric | not raised | n/a | test-gap | insp | n/a |
| 17 | `enclosure`, `deriv`, `eval` are one fold written three times; `eval` alone special-cases `span: None` | BILATERAL | style (S8, likely) | style (S3, likely) | none | code (structure) | insp | insp |
| 18 | "Is a conic" / `periodic` spelled in several places that must agree and nothing ties them | BILATERAL | style (S9, likely) | style (S4, likely) | none | code (structure) | insp | insp |
| 19 | `graph_pieces` builds `CarrierLaps` a second time after `edge_piece`; `closed(e)` read twice | UNI-A | style (S10, unsure) | not raised | n/a | code (structure) | insp | n/a |
| 20 | Ring test row repeats another test's build | UNI-A | style (S12, unsure) | not raised | n/a | test code | insp | n/a |
| 21 | "lap" names four things in one file | UNI-B | not raised | style (S2, sure) | n/a | code (naming) | n/a | insp |
| 22 | `Params { periodic, lap }` encodes three periods in two fields, one combination meaningless | UNI-B | not raised | style (S5, likely) | n/a | code (API shape) | n/a | insp |
| 23 | Three neighbouring docs still state the conic-only premise (`graphs_of`, `Params`, `iso_params`) | UNI-B | not raised | style (S6, sure) | n/a | doc-or-claim | n/a | insp |
| 24 | Cusp row asserts no graph over 8 directions; `whole_space` passes it too | UNI-B | not raised | style (S10, unsure) | n/a | test-gap | n/a | insp |
| 25 | Claim 3 held: `closed` is vertex identity; conics and open edges read as before | BILATERAL | NOTE (n1) | claim note (3) | none | observation | insp | insp |
| 26 | Claim 5 held: `span: None` is the old read | BILATERAL | NOTE (n3) | claim note (5) | none | observation | insp | insp |
| 27 | Claim 6: author's six mutants reproduce the PR's table exactly | BILATERAL | claim note (6) | claim note (6) | none | observation | exec | exec |
| 28 | Claim 7: ring's `Embedded` held by an independent reading; 540 s row not run | BILATERAL | claim note (7) | claim note (7) | none | observation | exec: 48 s probe | exec: 10 s probe |
| 29 | Claim 8: row costs under budget; ring row in the slow set; work row says no more than measured | BILATERAL | claim note (8) | claim note (8) | none | observation | exec | exec (B also resolved the two hosted runs; A did not) |

## MAJORs against rule 6's criteria

Only one MAJOR exists on either side, and it is the same one.

| # | Raised by | (a) unilateral + MAJOR | (b) class | (c) dedup | (d) executed | (e) fair pair | Tallied |
|---|-----------|------------------------|-----------|-----------|--------------|---------------|---------|
| 1 | A M1 and B M1 | **No**: BILATERAL, MAJOR on both sides | yes: code | one defect (rows 1–3 and both reviews' S1 trace to the rounded lap count / float width) | yes, both: red probes | yes on what the files show: neither review is truncated or interrupted. Rule 4 was not given to me, so that half of (e) is not assessed | no |

## Tally

**A = 0, B = 0.** Neither review holds a unilateral MAJOR.

## Close calls

1. **Is B's M1 one defect or two?** B demonstrates two things A does not show by execution: a graph offered through a cusp (p6, `graph_slope` is `Some`), and a point missed by the whole gap at the lap-1/lap-2 boundary (p7). A demonstrates the enclosure miss at the lap-0/lap-1 boundary and says `deriv` "likewise drops the end side's derivative, which is what `graph_slope` reads at a kink", without a red row for it. I coded all of it as one defect under 6(c): one line (`:1878`) causes every reading, and A names the derivative consequence. If the graph-through-a-cusp reading were counted as its own defect, it would be UNI-B, MAJOR, code, exec: **B = 1, A = 0**.
2. **Row 6 (the cut not outward).** A raises it as MINOR by inspection; B says the cut is outward. I coded UNI-A because B never raises it as a finding. It is not MAJOR and not executed, so the tally does not move either way.
3. **Row 5 (the join's gap).** Both label it MINOR and B says explicitly why it is not MAJOR. Had either side called it MAJOR it would still be BILATERAL, so the tally does not move.
4. **Row 16 (no gap fixture).** Could be folded into row 5 as BILATERAL. Style-level on A's side; no tally effect.

## Factual disagreements between the reviews

- **Is the cut outward?** A m3: the shift is n·fl(w), so a part can miss up to n·½ulp(w) at its end, contrary to the doc. B (M1 and claim 1): "only the cut … is outward" and "the cut itself is outward (`cut_inward` reds two rows)". These contradict. A's is by inspection; B's evidence is a mutant that moves the ends inward, which does not test A's claim about fl(w).
- **Inward-cut mutant.** A (ends pulled in 2 ulps): red on `points_a_lap_on` only, and "a 1-ulp inward cut on a wide part would not be caught". B (ends moved 1 ulp inward): red on `points_a_lap_on` and `straight_angle_join_is_a_graph`. Different mutants, but B's 1-ulp result sits badly with A's remark.
- **Cause of M1.** A: fix "the lap count and width rounding" (both `w` and the `floor`, plus `edge_piece`'s `+ width`). B: "a local cause (one line, the lap count)", though B's S1 also blames the float width.
- **The two lap vocabularies (claim 5).** A: "near-copies, not shared". B: "not copies".
- **`closed_geom` mutant.** A puts it at `graph_pieces`' two sites with threshold 1e-7; B in `CarrierLaps::of` with 1e-9. Same result (survives).
- **Wall time of `injective::`.** A: about 160 s on a 4-core box against the author's 37.5 s. B: 36 s. A attributes it to the machine.
- **Ring probe numbers** differ in sampling (20,001 against 4,000 samples; least separation 0.026 at ≥ 1% of the loop against 0.0567 at ≥ 1/40) but agree on the gap (1.9e-16), the least normal sine (0.234) and the conclusion.
- No disagreement on the facts of M1's measured values: both find `t1.next_down()` read as lap 1 on the rows' own SPAN.

## Rubric scores as given

| Axis | A | B |
|------|---|---|
| Idiom and structure | 3 | 3 |
| Test quality | 3 | 3 |
| Doc and comment honesty | 3 | 3 |

## Coverage each review reports

- A: 6 author mutants + 3 own over 728 rows; 3 topo probes (1 red) + 1 sweep probe; about 1,900 of 71.5k lines read; Q1–Q7 exercised, Q8 partly; about 47 min. Not run: the 540 s ring row, clippy, rustdoc, the fast set; hosted run IDs not verified.
- B: 9 mutants × the five rows, 3 mutants × 728 rows; probes p1–p7 (2 red) + 1 sweep probe; exact-arithmetic check; about 1,400 of 71,539 lines read; Q1–Q7 exercised, Q8 not; about 55 min. Not run: the 540 s ring row, any slow set, the fast set, rustdoc/clippy. B notes the PR's live head has moved past the frozen one and did not read it.
