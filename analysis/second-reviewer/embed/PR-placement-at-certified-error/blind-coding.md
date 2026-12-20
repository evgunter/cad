# Blind coding: PR 9642, reports A and B, under DUAL-REVIEW-PROTOCOL rule 6

Inputs read: `A.md`, `B.md`, and rules 5 and 6 of `docs/DUAL-REVIEW-PROTOCOL.md`. The first 40 lines of `PR-9120/blind-coding.md` were read for format only. Nothing else was read; the code was not consulted.

Coding conventions used here:

- A finding is one underlying defect (rule 6c). Where one report spreads a defect over several labels (a MINOR, a claim paragraph and a Style bullet, say), it is one row, carried at the highest severity that report gave it.
- A numbered item that bundles separate defects (A m4, m7 and m8; B MINOR 2 and NOTE 5; A's `margin_rows` and `slot_rows` Style bullets; B's `:263-264` Style bullet) is split into one row per defect, each inheriting the item's severity.
- "In passing" means the other report states the same fact but does not label it a finding; rule 6 codes that BILATERAL.
- A statement made only in a report's Claims or Spec deviations section, with no severity label, is recorded at severity "remark (unlabelled)".
- Demonstration: EXEC = a red probe, a surviving or red mutant, or a measured value; INSP = by inspection. Where a report gives its own word (A's "BY-INSPECTION" / "DEMONSTRATED"), that word decides.
- Style bullets are findings at severity "style"; the report's own confidence word (`sure` / `likely` / `unsure`) is quoted.
- Verdicts (rule 5): A reads "APPROVE-WITH-FIXES", with one MAJOR; B reads "APPROVE-WITH-FIXES. No MAJOR." Rubrics (not findings): A 3 / 2 / 2, B 3 / 3 / 3.
- Statements of what a reviewer did not run are coverage, not findings, and are not coded.
- Rule 6(e), the fair pair, cannot be assessed from the reports alone. Both reports are complete, both give a wall clock (A "about 70 minutes", B "about 1 h 05 min"), and neither reports an interruption.

## 1. Findings table

| # | Finding | In A | In B | Coding | Class | A demo | B demo |
|---|---|---|---|---|---|---|---|
| F1 | No row pins that a crossing within a band of a certified trim still refuses, though the unit's row orders that pin and the PR body does not report the omission | MAJOR M1; claim 5; Spec deviations | MINOR 1; claim 5; Spec deviations | BILATERAL, **MAJOR vs MINOR** | test-gap | INSP (A's own label "BY-INSPECTION"; P5 measured the property holding on 70 asks, and identically with the mend off) | INSP (the absence; P4 measured the property holding on 72 cases per scalar) |
| F2 | The argument at `Trim::of` bounds the stored carrier's distance (limb 2); a line edge is read as the chord between its vertices, so the bound needed is the endpoint residual. Sound today only because both are decided Zero at one band; the PR body's follow-up (keep limb 2's measured miss as m) would break it | MINOR m1; claim 1; rubric | MINOR 3; claim 1; Style bullet `:452-461`, `sure`; Spec deviations | BILATERAL, no divergence | doc-or-claim-only (A "doc or claim"; B "doc or claim; contract") | EXEC (P3: the strip measured about the vertex chord) | EXEC (P2 measured margins; m halved or a tenth places cells wrong) |
| F3 | A moved body loses every certified trim: `carried` keeps the pre-move support and the gate compares by bits, so the mend is silently off after a move, and the PR's census does not say so | MINOR m2; claims 1, 4; Spec deviations | MINOR 4; Spec deviations | BILATERAL, no divergence | contract-API | EXEC (P1: 24/24 → 0/24; zero translation 24/24) | EXEC (P1: 8/8 → 0/8, also after `geometric()`) |
| F4 | The mend is off at `Sym<f64>` and by the same rule at Probe, because `same_value` is always false there; placement now differs by scalar | MINOR m3; Spec deviations | not raised (claim 4 names `same_value` for parameterisation and sense only) | UNILATERAL-A, MINOR | contract-API | EXEC for `Sym<f64>` (P7); INSP for Probe | n/a |
| F5 | The vertex term (`max_residual` in `pinned`) is pinned by no row | MINOR m4 (first half); claim 6 mutant 5 | MINOR 2, first bullet; claims 2, 6; Style bullet `:606-616`, `sure` (no row reads a vertex stop's trim) | BILATERAL, no divergence | test-gap | EXEC (surviving mutant) | EXEC (surviving mutant, 15/15 green; P3 clean without the term) |
| F6 | A vertex stop takes the residual of the edge that starts there only; the written argument does not cover the edge ending there | MINOR m4 (second half); Style bullet `:422-425` | Style bullet `:421-424`, `likely`; in passing, claim 2 | BILATERAL, **MINOR vs style** | doc-or-claim-only (neither could build a wrong placement) | INSP ("Could not falsify") | INSP (P3: 0 wrong) |
| F7 | The pair gate (`shares_content_by`) is pinned by no row | MINOR m5; claim 6 mutant 8 | MINOR 2, third bullet; claims 4, 6 | BILATERAL, no divergence | test-gap | EXEC (surviving mutant) | EXEC (surviving mutant) |
| F8 | The author's rows pin m's value only by the literal `Trim::Certified(eps)`; their behavioural assertions pass at m/2 (the test points sit at ε/2 and 0.4ε; row 3 moves the line outward only) | MINOR m6; Style bullet `margin_rows`, `sure` / `likely` | Style bullet `:691-752`, `likely`; in passing, claim 6 ("their exact `Certified(eps)` assertion"; m halved goes red behaviourally only in B's own P2) | BILATERAL, **MINOR vs style** | test-gap | EXEC (mutants 3 and 4 red at the literal only) | EXEC (mutants) |
| F9 | The slot row's stated red condition is false: the row stays green with the change switched off, so it pins nothing this PR changes | MINOR m7; claim 7; Style bullet `slot_rows`, `sure`; Spec deviations | NOTE 5; Style bullet `:73-78`, `sure`; Spec deviations | BILATERAL, **MINOR vs NOTE** | doc-or-claim-only | EXEC (mutant 1 leaves it green) | EXEC (green with the change off) |
| F10 | The issue the slot row cites was "read, not run", the author measured against it, and the issue file is left open and uncorrected | MINOR m7 (third sentence); Spec deviations | not raised | UNILATERAL-A, MINOR | doc-or-claim-only | INSP | n/a |
| F11 | The slot row's doc lists "the whole block", but the row asks two pairs | not raised | NOTE 5 (last clause); Style bullet `:73-78`, `sure` | UNILATERAL-B, NOTE | doc-or-claim-only | n/a | INSP |
| F12 | `place`'s band is also the band of `Held::check`, so a station must now read on its carrier within m/2 where main asked ε (not reachable at default ε on a body that builds) | MINOR m8 | not raised | UNILATERAL-A, MINOR | contract-API | EXEC (mutant 6 panics three rows at `:213`; P6 measured ≤ 1.3e-14) | n/a |
| F13 | Step 2's bottom m/2 is a constant with no reason given in the code | MINOR m8 (last sentence); Style bullet `:246-268`, `sure`; claim 3 | Style bullet `:263-264`, `sure`; claim 3 | BILATERAL, **MINOR vs style** | doc-or-claim-only | INSP (mutant 6 shows the value is load-bearing) | INSP |
| F14 | Step 2's band is pinned by no row: `Band(m·1e-6, m)` and `Band(m/4, m/2)` are both green | not raised; A's claim 6 reports the opposite for the bottom (mutant 6, zero = least, panics three rows of topo's whole fast set) | MINOR 2, second bullet; claims 3, 6 | UNILATERAL-B, MINOR. The two contradict on the bottom; see judgement calls | test-gap | n/a | EXEC (two surviving mutants over 15 rows) |
| F15 | Pre-existing: a true crossing a few ε inside the trim is slow and ends `Refused(Budget)` | NOTE n1 | in passing, MINOR 1 (P4 costs 798 s / 866 s, "almost all of it budget-bound refusals") | BILATERAL (B in passing) | observational (pre-existing) | EXEC (29 to 39 s measured; identical under mutant 1) | EXEC (measured) |
| F16 | The new accessors do not tie the certificate's support to the edge holding it; the check is each caller's by convention | NOTE n2; claim 9; Style bullet `locus_certificate.rs:113-121` | remark (unlabelled), claim 9; Style bullet `:464-481`, `likely` | BILATERAL, **NOTE vs style** | contract-API | INSP | INSP |
| F17 | `band()` returns the whole `Band`, though only its zero is a decided bound | not raised | remark (unlabelled), claim 9 | UNILATERAL-B, remark | contract-API | n/a | INSP |
| F18 | At `f64` m is a round-to-nearest value, not outward-rounded, while the accessor's doc states it flatly as a bound | NOTE n3; Style bullet `locus_certificate.rs:113-121`, `likely` | NOTE 6; Style bullet `locus_certificate.rs:113-116`, `likely` | BILATERAL, no divergence | doc-or-claim-only | INSP | INSP |
| F19 | Hosted `test (kernel)` and `gate ok` are red at the head by two `tilted_cap_rows` rows that are red without the change too. A adds that the PR body's "16 other reds" is the full set and the fast set has two | verdict line; claim 8; NOTE n4 | NOTE 7; claim 8 | BILATERAL, no divergence | observational (pre-existing) | EXEC (base build: the same two red) | EXEC (change-off differential: the same two red) |
| F20 | Step 2's "every stop" is taken over the whole face, not the stops near the cell (conservative) | in passing, claim 3 (README "says so loosely") | in passing, claim 3 | BILATERAL (both in passing) | observational | INSP | INSP |
| F21 | A cone cap with its apex inside and a sphere cap over its pole both run the curved door at the narrow band (4/4); no cell disagrees | not raised; A's claim 3 says, read not run, "the singular test keeps the band" | remark (unlabelled, bolded), claim 3 | UNILATERAL-B, remark. A's read-only statement points the other way; see judgement calls | observational | n/a | EXEC (P5 census, P6 differential) |
| F22 | The follow-up the PR body names (carrying limb 2's measured miss) has no row under `work/embed` | not raised | remark (unlabelled), Spec deviations | UNILATERAL-B, remark | doc-or-claim-only | n/a | INSP |
| F23 | `Ball`'s doc says its readings and `cell_region`'s "are one reading"; for a certified stop they are now two | Style bullet `:274-276`, `sure` on the doc, `unsure` on consequences | Style bullet `:270-276`, `likely` | BILATERAL, style | doc-or-claim-only | INSP | INSP |
| F24 | `lift_boundary` says "the lift reads no bracket and decides nothing", but `Trim::pinned`, called from it, reads `certified_bracket` | Style bullet `:391`, `sure` | not raised | UNILATERAL-A, style | doc-or-claim-only | INSP | n/a |
| F25 | `:56-59`: a certified stop is cleared by a raw comparison outside `decide` and its rows, while the doc still says every feature is decided on one | Style bullet, `likely` | Style bullet, `likely` | BILATERAL, style | doc-or-claim-only | INSP | INSP |
| F26 | The module header of `cell_region.rs` never mentions a trim's error | Style bullet `:1-43`, `sure` | Style bullet `:1-45`, `sure` | BILATERAL, style | doc-or-claim-only | INSP | INSP |
| F27 | `Trim::clears` takes a closure whose argument both callers ignore and computes distance less reach twice; `Trim` reads as a special case bolted beside the band | Style bullet `:505-510`, `likely`; rubric | Style bullet `:505-512`, `sure`; rubric | BILATERAL, style | code (structure, no behaviour claimed) | INSP | INSP |
| F28 | `pinned` is named for the pinned ends but reads the whole edge's `max_residual` (witness and surface samples too) | Style bullet `:422-425`, `likely` | not raised (claim 2 describes `max_residual` as the two endpoint distances) | UNILATERAL-A, style | doc-or-claim-only | INSP | n/a |
| F29 | `Certified(f64)` is a bare number of metres, and `miss + pin` is added round-to-nearest | Style bullet `:448-451`, `unsure` | not raised | UNILATERAL-A, style | code | INSP | n/a |
| F30 | Three separate `stops.push(BoundaryStop::Vertex(..))` on three exits of one loop body | Style bullet `:411-434`, `unsure` | not raised | UNILATERAL-A, style | code | INSP | n/a |
| F31 | Nothing pins the PR body's census (12/12, 16/16, 13/15); row 1 pins one face's four arcs | Style bullet `margin_rows`, `sure` / `likely` | not raised (MINOR 4 says only that the census is of as-built fixtures) | UNILATERAL-A, style | test-gap | INSP | n/a |
| F32 | `slotted` in `slot_rows.rs` is a second fixture of that name beside `clearance.rs:16344`, a different body | Style bullet `slot_rows`, `sure` / `unsure` | not raised | UNILATERAL-A, style | code | INSP | n/a |
| F33 | The slot row prints with `println!` | Style bullet `slot_rows`, `sure` / `unsure` | not raised | UNILATERAL-A, style | code | INSP | n/a |
| F34 | `crates/topo/README.md:60`: "and so is a face with one" is hard to parse, one cell carries the whole mechanism, and the list of what carries no bound omits tangent edges and moved bodies | Style bullet, `likely` | Style bullet, `likely` | BILATERAL, style | doc-or-claim-only | INSP | INSP |
| F35 | `recourse_roster.rs:776-779`: one more line in a hand-kept list of forwarding sites | Style bullet, `unsure` | not raised | UNILATERAL-A, style | code | INSP | n/a |
| F36 | Two types named `Trim` in one crate (`cell_region.rs:444`, `spline_trim.rs:639`) with unrelated meanings | not raised | Style bullet, `sure` | UNILATERAL-B, style | code | n/a | INSP |
| F37 | `:263-264`: `worst > 0.0 && worst < band.escalate()` and `unwrap_or(band)` fall back to the verdict band silently | in passing, NOTE n3 ("step 2 falls back to the verdict band when the error ≥ its top (:263)") | Style bullet, `sure`; claim 6 ("would fall back silently") | BILATERAL (A in passing), style | code | INSP | INSP |
| F38 | The `// bounds: quadrature — M5 PR 11` tags at `:462, 485` look carried over from the neighbours | not raised | Style bullet, `unsure` | UNILATERAL-B, style | doc-or-claim-only | n/a | INSP |
| F39 | `tol()` and `band()` helpers are written again in `slot_rows.rs` and `cell_region.rs`'s rows | not raised | Style bullet, `sure` | UNILATERAL-B, style | code | n/a | INSP |

Counts: 39 findings. 20 BILATERAL, 6 with a severity divergence (F1, F6, F8, F9, F13, F16) and 3 stated by one or both sides only in passing (F15, F20, F37). 11 UNILATERAL-A: 3 MINOR (F4, F10, F12) and 8 style. 8 UNILATERAL-B: 1 MINOR (F14), 1 NOTE (F11), 3 unlabelled remarks (F17, F21, F22) and 3 style.

## 2. Judgement calls

- **F1 is the pair's only MAJOR, and it is bilateral.** Both reports cite the same sentence of the unit's row and both find no row for it; they differ only on the label. A grounds MAJOR in "soundness is the unit's named risk"; B calls it "a missing pin, not a defect" and says it is fixed before merge all the same.
- **F1's demonstration is INSP on both sides.** A labels it "BY-INSPECTION". Each reviewer's crossing probe measured the property holding, which shows the absence of a defect in the code, not the gap. A adds a measured fact B lacks: P5's verdicts are identical with the mend off, so that probe could not serve as the pin.
- **F8 is coded BILATERAL on a thin overlap.** A's finding is that m halved dies only at a literal. B never labels that, but says the doubled-m mutant dies at "their exact `Certified(eps)` assertion" and, in a Style bullet, that row 3 moves the line in the direction that does not spend the margin. I read these as one defect (the author's behavioural assertions do not pin m). A stricter reading makes it UNILATERAL-A MINOR; it would not enter the tally either way.
- **F13 and F12 split A's m8.** The coupling through `Held::check` (F12) is A's alone. That m/2 has no stated reason (F13) is in both. A's F13 severity is taken from m8, where the sentence sits; read from A's Style bullet alone it would be style on both sides with no divergence.
- **F14 is a factual disagreement, not only a unilateral.** B says no row pins step 2's band, on a run of 15 rows. A's mutant 6 on the bottom of that band turns three existing rows red over topo's whole lib fast set (4293 rows). The mutants are not identical (A: zero = least; B: m·1e-6 and m/4), so both results may hold. B's claim about the band's top has no counterpart in A.
- **F21 is the second disagreement.** B measured apex and pole caps at the narrow band; A, reading only, says the singular test keeps the band. A did not run those faces.
- **F6 and F28 are kept apart.** Both sit under A's one Style bullet at `:422-425`. F6 is which edge's residual a vertex reads (in both reports); F28 is that `max_residual` holds more than the pinned ends (A only, and B's claim 2 describes it as the two endpoint distances).
- **F2's class.** Both label it "doc or claim"; B adds "contract" and shows wrong cells under an m-halved mutant. I kept doc-or-claim-only because both say the head is sound and the wrong cells need a change the PR does not make.
- **F19 merges A's n4 into the red-CI row.** A's point that "16 other reds" is the full-set count is a remark on the PR body that B does not make; it is carried as A's addition, not a separate row.
- **F16's B severity.** B states it in the claim 9 verdict ("more than is decided") and a Style bullet, never in its Findings list, so it is carried at style against A's NOTE.
- **Unlabelled remarks (F17, F21, F22)** come from B's Claims and Spec deviations sections. They are coded so nothing is dropped; none could reach the tally.

## 3. Tally (rule 6)

| Test | A | B |
|---|---|---|
| (a) UNILATERAL and raised as MAJOR | 0 (A's one MAJOR, F1, is BILATERAL) | 0 (B raised no MAJOR) |
| (b) class code / test-gap / contract-API | n/a (no candidate) | n/a |
| (c) deduped | n/a | n/a |
| (d) demonstrated by execution | n/a (F1 would fail here too: INSP) | n/a |
| (e) fair pair | cannot be assessed from the reports alone; no interruption or truncation is reported by either | same |
| **Tallied findings** | **0** | **0** |

Recorded but outside the tally, per rule 6's last sentence: unilateral MINORs A 3 (F4, F10, F12; two of them, F4 and F12, class contract-API and EXEC), B 1 (F14; test-gap, EXEC, contradicted in part by A).
