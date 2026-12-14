Files read: `/root/embed-sr-contact/analysis/second-reviewer/embed/PR-8634/A.md`, `/root/embed-sr-contact/analysis/second-reviewer/embed/PR-8634/B.md`, rules 5 and 6 of `/home/user/cad/docs/DUAL-REVIEW-PROTOCOL.md` (by the given `sed`, which also prints the first line of rule 7), and the first 40 lines of `/root/embed-sr-widths/analysis/second-reviewer/embed/PR-9120/blind-coding.md` (format only). The one command's output was too large to show inline, so I read it back from the harness's saved copy of that same output; nothing else was read and no code was consulted.

# Blind coding: PR 8634, reports A and B, under DUAL-REVIEW-PROTOCOL rule 6

**Result: tally A 1 / B 0.** The one tallied finding is A's MAJOR M1 (spline-chart point read); B never raises it.

Coding conventions used here:

- A finding is one underlying defect (rule 6c). Where a report spreads one defect over several labels, it is one row at the highest severity that report gave it.
- B labels its MINORs "M1–M10" and has no MAJOR. Labels are prefixed below: A-M1, A-m1..m5, A-n1..n5, A-S*; B-M1..M10 (all MINOR), B-N1..N5, B-S*.
- "In passing" means the other report states the same fact without labelling it a finding; rule 6 codes that BILATERAL.
- Demonstration: EXEC = a red probe, a surviving or red mutant, a red CI row, or a measured value; INSP = by inspection.
- Style bullets are findings at severity "style"; the report's own confidence word is quoted.
- Verdicts (rule 5): A **NOT-MERGEABLE-AS-IS** (one MAJOR; "with M1 fixed this is APPROVE-WITH-FIXES"); B **APPROVE-WITH-FIXES** ("I found no MAJOR").
- Rule 6(e): both reports are complete and give a wall clock (A about 1 h 10 min, B about 1 h 45 min); neither reports an interruption or truncation. B reports a memory-limited box (tour not run), which is a coverage limit, not an interruption. Item 4 of the protocol was not read and is not assessed. The pair is treated as fair.

## 1. Findings table: MAJOR, MINOR, NOTE and claim answers

| # | Finding | In A | In B | Coding | Class | A demo | B demo |
|---|---|---|---|---|---|---|---|
| F1 | On a spline chart (`Surface::Nurbs` under `Map::Chart`) `jet_on` returns the whole rectangle's jet for a flat box, so `contact_depth`'s "point" read and `sine_along`'s anchor are the cell's box. A valid tangent contact refuses at once (`Refuse(1.0)`) in three cells and is `Within` in a smaller one. Same cause: `corner_depth`'s corner-point rate on a spline chart; seam cost; the three "never over the cell's box" doc sentences | **MAJOR M1**; claims 2, 3, 13; Style bullet `:1870-1903` vs `:3470-3481`, `sure`; Spec deviations (unreported) | not raised. Claim 2 "held, by inspection"; claim 3 "Monotone for the end and the tie … Held"; B-M2 asserts "G at the corner point is fixed". B's two mentions of "a spline contact" (B-M6, B-M4) concern other things | **UNILATERAL-A, MAJOR** | code | EXEC (red probe `review_a_spline_charts_point_read_is_the_rectangles`, five-cell table; fixture level, no built body reaches it; the "base certifies" column is computed in the probe, not a base build) | n/a |
| F2 | `opening`'s same-side guard `is_zero(t.off * t.reach, band)` is a rate times a cell length decided at the band, against "no rate is multiplied by a length" (claim 12) | MINOR m1; claim 12; Style "fix-mints" bullet, `sure`; Spec deviations | MINOR B-M8; claim 12 | BILATERAL, no divergence. A adds "not filed under `work/`"; B adds "pre-existing; untouched by this diff", "only narrows" | contract-API | INSP | INSP |
| F3 | Mutant "`sine_along`'s slope read at the piece's middle point only" survives every row; no row pins that the slope is enclosed over the piece | MINOR m2 (`r2`) | MINOR B-M6 (`mB`) | BILATERAL, no severity divergence. They disagree on reach: B says it is exact on every analytic contact and needs a spline contact to tell; A turns it red on a torus top circle under a tilted plane | test-gap | EXEC (surviving mutant, then red on A's probe: "misses 1.29e-10") | EXEC (surviving mutant; no killing probe) |
| F4 | The corner point splits to the floor (`Budget`) where the contract refuses naming the contact; the reported deviation is unscheduled | MINOR m3; claim 7 "Corner: deviates"; Spec deviations | MINOR B-M2; claim 7 "falsified"; Spec deviations "not an improvement" | BILATERAL, no severity divergence; **demonstration diverges**. B adds that the deviation's stated reason ("a smaller cell narrows L and S") is false and a point-first read is constructible | contract-API (B: plus doc claim) | INSP | EXEC (probe: 45 halvings, every one `Split`) |
| F5 | The cusp reads each face at the middle of its own presented side, so on two curved faces whose cells cover different stretches it misses a true cusp; the PR body's "its middle point fires" assumes one point; both cusp rows are on a plane | MINOR m4; claim 5 "Partly"; Spec deviations "not an improvement as documented" | not raised. Claim 5 "Cusp: held"; Spec deviations "an improvement" (opposite judgement). B-N4 is a different cusp point (F21) | UNILATERAL-A, MINOR | doc-or-claim-only (A's label "doc/claim"; costs a typed refusal, not soundness) | INSP | n/a |
| F6 | No row has a curvature changing sign *along* a contact | MINOR m5; claim 8 "fixture only" | in passing, B-M4 third bullet ("Not attempted: a curvature changing sign along a contact (needs a spline contact)") | BILATERAL (B in passing) — judgement, see §4 | test-gap | EXEC (probe; its control half is red on the head for F1's reason) | n/a (not attempted) |
| F7 | The live-path must-refuse rule is unmet: no must-refuse body was built by the PR or by either reviewer | claim 8 "None built by me either"; Spec deviations "agreed, filed; my tie attempt supports it" (not labelled a finding) | MINOR B-M4; claim 8 | BILATERAL, **claim answer (no finding) vs MINOR**. They disagree on the tie: B says by inspection it "may be the constructible must-refuse body" (`unsure`); A pushed the tie through the wall and found the boolean's own band refuses it first | test-gap | EXEC (tie probe at five δ; supports "not constructible") | INSP |
| F8a | Hosted CI red on the head: slow-set entry `.config/nextest.toml:1274` names a row this diff renamed ("matches no test"); the renamed row is in the fast set at 0.746 s against the 0.25 s bar | not raised ("Not run: … hosted CI. My verdict does not rest on a CI run I did not check") | MINOR B-M1 (a); Spec deviations (unreported) | UNILATERAL-B, MINOR | test-gap (B: "test gap / process") | n/a | EXEC (red CI row, run 49257114076) |
| F8b | Hosted CI red on the head: the new sweep row costs 2.19 s against the 0.25 s bar for an added row | not raised | MINOR B-M1 (b) | UNILATERAL-B, MINOR | test-gap / process | n/a | EXEC (red CI row) |
| F8c | The PR body's "Gates" section reports green and never ran the fast-set-times or slow-set-names checks | not raised | MINOR B-M1 (last sentence); claim 13 | UNILATERAL-B, MINOR | doc-or-claim-only | n/a | EXEC (the head's own run) |
| F9 | The shell op's `TangentContact` sentence names only the depth, though the refusal also fires on a curvature of no one sign | NOTE n5; claim 13 | MINOR B-M3; claim 13 | BILATERAL, **NOTE vs MINOR**. A also faults `say()` and "deeper than the band" (decided at ε; ε to K·ε also refuses); B says `say()` names both halves | doc-or-claim-only | INSP | INSP |
| F10 | The depth r²/(2κ) is blind to the rate's sign, so three rows pinned as "must refuse" are bodies that do not cross; their docs call them conceded crossings | not raised (A's claim-1 probe uses a cylinder leaving *into* the plane only) | MINOR B-M5; claim 1 caveat; Spec deviations | UNILATERAL-B, MINOR | test-gap (B: "the code is the contract") | n/a | EXEC (probe `review_probe_the_depth_is_blind_to_the_rates_sign`) |
| F11 | A tie's point-first refusal returns `TangentContact` before the vertex-alone planes and remaining separators are tried, where main's tie reading fell through to them | not raised | MINOR B-M7, `unsure`; claim 3 | UNILATERAL-B, MINOR | code (reach) | n/a | INSP |
| F12 | The crescent-tip filing is banded P3 "latent unsoundness" though it describes a `SOUND` body whose boundary meets itself ("a live wrong answer") | in passing, claim 13 ("defensible … worth a second look", `unsure`) | MINOR B-M9 (first bullet) | BILATERAL, **claim answer vs MINOR**; A leans "defensible", B "P0 or at least P1" | doc-or-claim-only | INSP | INSP |
| F13 | The filing `the-certificate-proves-no-depth-…` stays `status: open` though the unit row says it closes it | not raised | MINOR B-M9 (second bullet) | UNILATERAL-B, MINOR | doc-or-claim-only | n/a | INSP |
| F14 | The sweep row's doc says "in every pose" the pair alone is embedded; the pair alone is asked only as built | not raised | MINOR B-M10 | UNILATERAL-B, MINOR | doc-or-claim-only | n/a | INSP |
| F15 | Mutant "radius from the enclosure's largest magnitude" survives; a point's enclosure is rounding-wide | NOTE n4 (`r3`) | NOTE B-N1 (`mC`) | BILATERAL, no divergence | test-gap (neither asks for action) | EXEC (surviving mutant) | EXEC (surviving mutant) |
| F16 | A `None` from the point's `sine_along` refuses at once as `TangentContact` though it "read nothing" | NOTE n1 | not raised | UNILATERAL-A, NOTE | code | INSP ("unreached in anything I ran") | n/a |
| F17 | `sine_along`'s half-width and middle are rounded to nearest; not an enclosure to the last bit | NOTE n2 | not raised | UNILATERAL-A, NOTE | code | INSP | n/a |
| F18 | A zero that is a curve across the rectangle now always splits in `contact_depth`; not among the PR body's deviations | NOTE n3; Spec deviations (unreported) | not raised | UNILATERAL-A, NOTE | contract-API, with a claim component | INSP (no row lost anything) | n/a |
| F19 | A contact point where κ = 0 that is no cell's middle is never read first; the cell splits to the floor | not raised (A-m5's "no cell holding u = ½ is `Within`" is adjacent, not the same) | NOTE B-N2 | UNILATERAL-B, NOTE | contract-API | n/a | INSP |
| F20 | Point-first on an end refuses from one separator's failure while the other only splits; near the threshold they can disagree by rounding | not raised | NOTE B-N3, `unsure` | UNILATERAL-B, NOTE | code | n/a | INSP |
| F21 | The cusp fires only on normals opposed to rounding; in-band near-cusps that used to route to `Cusp` now walk to the floor | not raised (F5 is a different mechanism) | NOTE B-N4 | UNILATERAL-B, NOTE — judgement, see §4 | code (refusal kind) | n/a | INSP |
| F22 | The unit newly certifies near-flat contacts that main's sagitta refused (inside the ruled contract) | not raised | NOTE B-N5; claim 4 | UNILATERAL-B, NOTE | observational | n/a | INSP |
| F23 | The pencil compares a cell ball's reach with √(2ε/κ) (a length comparison still present, pre-existing) | claim 12 ("also still present, not this diff's") | claim 12 ("routes only") | BILATERAL, both in passing; neither labels it a finding | contract-API | INSP | INSP |
| F24 | The pencil's `wide` reads `ball.lo()` with no certification ask (pre-existing) | claim 12 | not raised (claim 11 covers new reads only) | UNILATERAL-A, claim answer | code | INSP | n/a |

Claim answers recorded as non-findings: B claim 7 "whether [the other arms] resolve a deep seam I could not tell" (A: seam held); B claim 2 "7.2e-15 vs 0.07 not re-measured" (A measured it: "the right order"); A claim 9 "census hook not re-taken".

## 2. Style items

| # | Item | In A | In B | Coding | Class |
|---|---|---|---|---|---|
| S1 | One depth, several spellings of what feeds it (`curves_off` + `least_curvature` vs `definite_as` + `k.lo()`; the corner's sum) | `sure` | "one depth, four pre-packagings", `sure` | BILATERAL | code |
| S2 | "Is this enclosure one strict sign" spelled four (A) / five (B) ways | `likely` | `sure` | BILATERAL | code |
| S3 | Three enums (`EndRead`, `Depth`, `EndExit`) for one ladder | `sure` | `likely` | BILATERAL | code |
| S3a | `EndRead::Deep(_) => EndExit::Refuse` (`:1753`) is unreachable | `sure` | not raised | UNILATERAL-A | code |
| S4 | The tie's refusal leaves through a `Cell<Option<f64>>` out-parameter; `notch_apart` passes throwaway cells | `sure`; adds "last visited sets the radius" | `likely`; adds "a tie refusal on the notch path is silently dropped" | BILATERAL | code |
| S5 | The refusal radius is spelled twice (`:1916`, `:2332`) | `sure`; adds `least_curvature(here)` called three times | `likely` | BILATERAL | code |
| S6 | The "certified and strictly positive" guard is pasted three times (`:1997`, `:2043`, `:3670`) | `sure` | `likely` | BILATERAL | code |
| S7 | `metres_per_unit` is passed `1.0` by every caller | `likely` | `sure` (inside the S1 bullet) | BILATERAL | code |
| S7a | `order_two.rs:31-37` accepts `metres_per_unit >= 0.0`, so a zero speed reads depth 0, `Within`; two copies of one function diverge | not raised | `likely` | UNILATERAL-B | code |
| S8 | `parts`, `extent_of`, `Psi::lipschitz` survive as `#[cfg(test)]`; their rows pin code no path runs | `sure`; adds `parts`'s stale doc at `:1572` | `sure` | BILATERAL | test-gap |
| S9 | `Facts::edge_runs` / `vertex_runs` are built in production under `expect(dead_code)` for test-only readers | `sure` | `likely` | BILATERAL | code |
| S10 | `SELF_INTERSECTION_DEPARTURE`'s doc says "against no band"; `departing` decides at `…_SIDE` | `likely` | not raised | UNILATERAL-A | doc |
| S11 | Row modules still spell what went: dead `_arm` parameters, "at arm {arm}" loops, `let arm = 1.0`, the module header's "an end with no run" | `sure` | not raised | UNILATERAL-A — judgement, see §4 | doc / test |
| S12 | Two rows name a red their signatures no longer admit; each is now a control | `likely` | not raised | UNILATERAL-A | test-gap |
| S13 | `CONTACT_PIECES = 4096` is a measured constant with no guard or register | `likely` | not raised (claim 2 treats the constant only as "exhaustion returns `Split`") | UNILATERAL-A | code |
| S14 | `opening` returns the opposite-side sum to no reader | `likely` | not raised | UNILATERAL-A | code |
| S15 | The sweep row finds faces by the `Debug` string of their keys | `unsure` | `likely` | BILATERAL | test |
| S15a | The same row pins a valid body's refusal (a characterization pin of a wrong answer) | not raised | `likely` | UNILATERAL-B | test-gap |
| S16 | The sweep row may not pin the tie reading at all (`s1` not run against sweep; the pair's main verdict untested) | not raised | `unsure` | UNILATERAL-B | test-gap |
| S17 | Module doc `:219-222` and `curving` `:1611-1614` still describe the conceded first-order terms | not raised | `likely` | UNILATERAL-B — judgement, see §4 | doc |
| S18 | `lean`'s doc (`:2596-2602`) still reasons with the arm | not raised | `sure` | UNILATERAL-B | doc |
| S19 | `Implicit`'s doc cites the test-only `Psi::lipschitz` | not raised | `unsure` | UNILATERAL-B | doc |
| S20 | Module-doc line at `:43` runs to about 120 columns | not raised | `sure` | UNILATERAL-B | doc (cosmetic) |
| S21 | `Boundary::with_tie` and the `departure` doc: a fail-closed defence for a state the doc calls unreachable | not raised | `unsure` | UNILATERAL-B | code (taste) |

A's Style bullet on the doc vs `jet_on` is folded into F1, and A's "fix-mints" bullet into F2. Rubric scores (idiom / test / doc): A 3 / 4 / 3, B 3 / 3 / 3.

## 3. Criteria (a)–(e) and the tally

| Criterion | F1 (A-M1) | Everything else |
|---|---|---|
| (a) UNILATERAL and MAJOR | yes: B never mentions the spline-chart read | fails: A has no other MAJOR, B has none |
| (b) class code / test-gap / contract-API | yes: code | — |
| (c) dedup | one defect (`jet_on` on a spline chart); the corner, seam, doc sentences and style bullet fold in | — |
| (d) demonstrated by execution | yes: a red probe on the head with measured readings | — |
| (e) fair pair | yes, on the reports' own statements | — |

**TALLY: A 1 / B 0.**

Recorded but not tallied, for review variance:

- **Unilateral MINORs, A: 1** — F5.
- **Unilateral MINORs, B: 6 rows from 4 of B's numbered items** — F8a, F8b, F8c (all B-M1), F10, F11, F13, F14. F8a, F8b and F10 are demonstrated by execution and of a countable class; they fail only (a).
- **Unilateral NOTEs:** A 3 (F16, F17, F18); B 4 (F19–F22).
- **Unilateral claim answer:** A 1 (F24).
- **Unilateral style:** A 6 (S3a, S10–S14); B 8 (S7a, S15a, S16–S21).
- **Bilateral with severity divergence:** F7 (A claim answer / B MINOR), F9 (A NOTE / B MINOR), F12 (A claim answer / B MINOR).
- **Bilateral with demonstration divergence:** F4 (A INSP / B EXEC), F3 (A has a killing probe, B a survivor only).

## 4. Judgement calls

1. **F1, whether B raised it.** B mentions "a spline contact" twice, both about something else: where the slope mutant would under-enclose (B-M6) and what a sign change along a contact would need (B-M4). B never mentions `jet_on`, the rectangle's jet, or a point read that is not at the point, and its claims 2 and 3 affirm the reading. I code UNILATERAL-A. If those mentions were counted as raising it, the tally would be **A 0 / B 0**; I do not think that reading is tenable.
2. **F1, whether the demonstration counts.** A states it is fixture level: no built body reaches an `End` on a spline chart, and the "base certifies" column is computed inside the probe, not from a base build. Rule 6(d) lists "a red probe" and "a measured wrong value", and the probe shows one point refusing in three cells and `Within` in a fourth. I code EXEC: **A 1 / B 0**. If 6(d) were read to require a built body or a base build, it would be **A 0 / B 0**.
3. **F6, B's "not attempted".** B names the same missing case inside its live-path MINOR. I code BILATERAL in passing. Read strictly, it is UNILATERAL-A MINOR (A's unilateral MINORs become 2). No tally effect.
4. **F7 and F12, A's claim answers.** A addresses both without labelling a finding, and on F7 partly disagrees. Rule 6 says "never mentioned at any severity", so I code BILATERAL with severity divergence. No tally effect.
5. **F5 vs F21, the two cusp items.** Both say the cusp reading fails to fire and the pair walks to the floor, but for different reasons (two different middle points vs normals opposed only to rounding). I code two unilateral findings. Merged, they would be one BILATERAL MINOR (A) vs NOTE (B). No tally effect.
6. **S11 vs S17/S18, "what went, still spelled".** Same class, disjoint sites (A: test rows; B: production docs). I code them unilateral each way. As a class they are BILATERAL.
7. **B-M1 split.** I split it into two test-gap defects and one claim defect, because the causes are separate (a stale slow-set name, a slow new row, an unrun gate). As one item it is one UNILATERAL-B MINOR. No tally effect.
8. **B's verdict line** cites its M1 and M2 as the reasons for "with fixes" while stating "no MAJOR". I take the label as given: none of B's findings is raised as MAJOR, so none passes (a).
