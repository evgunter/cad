# Concordance coding — tesslane-one-division (PR 9351, frozen head e59df31466)

Blind coding of two independent reviews, A.md and B.md, of the same frozen
commit. Only those two files were read. No repository code, git history or
other file was consulted, so every statement below rests on what the reports
themselves say.

## 1. Verdicts and counts as each review labels them

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES ("No MAJOR demonstrated"; conditional on the gate, whose only failure is 3 slow-set rows A re-ran red on the base) | APPROVE-WITH-FIXES ("No MAJOR") |
| MAJOR | 0 | 0 |
| MINOR | 4 | 2 |
| NOTE | 5 | 2 |
| Style bullets | 9 | 7 (plus a Q8 coverage line, not a finding) |
| Rubric (idiom / test quality / doc honesty) | 3 / 3 / 4 | 3 / 4 / 4 |

Agreement outside the findings: both re-ran the base and found the gate's red
corpus row red identically on base and head (same two digests); both ran a
base/head differential and found base `FoldedTriangle` refusals that mesh on
the head with no meshing going the other way (A 32 of 262, B 31 of 687).

Disagreement outside the findings: claim 4 (merge) is "held by inspection" in A
and "FALSIFIED" in B (finding F1 below). Test-quality rubric is 3 in A, 4 in B.

## 2. Findings coded by correspondence

Deduplicated total: 24 findings — 7 bilateral, 13 unilateral-A, 4 unilateral-B.

"Demonstrated" follows the report's own statement. Style items carry no
severity in either report; their confidence word is recorded instead.

### Bilateral (7)

| # | Finding | A label | B label | Class | Demonstrated | Severity divergence |
|---|---|---|---|---|---|---|
| F1 | `lines_at` merges a cluster against its first member only, so a chain a~b, b~c, a≁c gives two lines and a rim can hold two chord points under the merge apart | NOTE-6 | MINOR-1, plus Style Q5 (module doc "one line at the least of them" does not match the code) | code (spec deviation) | A: BY-INSPECTION. B: BY EXECUTION — a pushed row red at the head showing the two lines; the chord-point consequence is by inspection in both | Yes: A NOTE, B MINOR. A says the text "does not decide it"; B reads the text as deciding it and marks claim 4 falsified |
| F2 | `tessellate::touched`: the half that re-lays faces whose division reading changed with no chord moved is unpinned; its doc ("no row tells the two apart") stands where a row could | MINOR-4, plus Style bullet 4 (likely) | Style Q2/Q3 (likely) | test-gap | A: BY EXECUTION — second loop removed, all 30 rows stay green. B: BY-INSPECTION | Yes: A MINOR, B style only |
| F3 | `division::settle`'s guard re-derives `trimmed::repeat_columns`; two spellings that can drift | Style bullet 1 (likely; notes the conditions differ) | Style Q1 (sure), and rubric "a re-derived guard" | style | BY-INSPECTION both | None (style both); confidence likely vs sure |
| F4 | More than one read of "is this edge a rim" (`division::rim_of` beside one in `trimmed`; A adds `ruled_walk::rim_runs`) | Style bullet 2 (unsure; three reads, not compared line by line) | Style Q1 (sure; two reads) | style | BY-INSPECTION both | None (style both); the `trimmed` function is named `straight_sides` by A and `straight_row` by B |
| F5 | The `LINE_RESOLUTION` measurement and the 1.5-against-2 window have no register or guard | Claims 9, unlabelled ("I found no register for the measurement") | Style Q6 (likely), and Claims 9 | doc-or-claim-only | BY-INSPECTION both (neither re-took the measurement) | A raises it only as a claim-line remark; weak bilateral |
| F6 | The moved golden's lazy apex read is implied by membership ("a face that lays a lattice" / "membership is the lane"), not a new behaviour and not stated on the page | Claims 10, unlabelled | NOTE-2 | doc-or-claim-only | BY-INSPECTION both | A unlabelled, B NOTE; weak bilateral |
| F7 | Two functions of 9–10 arguments (A adds `lay_run` at 160 lines) | Rubric only | Rubric only | style | BY-INSPECTION both | None. Rubric remark on both sides, outside the Findings and Style sections; listed for completeness |

Merges made: F1 = A NOTE-6 + B MINOR-1 + B Style Q5. F2 = A MINOR-4 + A Style
bullet 4 + B Style Q2/Q3. F3 includes B's rubric remark.

### Unilateral-A (13)

| # | Finding | A label | Class | Demonstrated |
|---|---|---|---|---|
| A1 | "Every face of the run reads that one division in its own chart" is unpinned: every authored run has one chart origin and one sense | MINOR-1 | test-gap | BY EXECUTION — sense-dropped mutant reds 0 of 40 rows; identity-map mutant reds only a should-panic half; A's pushed row is green on the head and red on both mutants |
| A2 | A declined point is named by index k; pass 2 re-settles n with the lines absent, so where the guard raises n the declined k name other angles and are dropped with no `declinable` read | MINOR-2, plus Style Q7 "points named by index" (merged) | code | BY-INSPECTION — "I did not build one" |
| A3 | `division::asked` skips a lattice face that holds a rim's edge but is not in the run, and the division overwrites the chain `tighten` gave that edge; an unreported deviation of the same shape as the filed spline-face item | MINOR-3 | contract-API | BY-INSPECTION — "Not measured" |
| A4 | `the_division_reads_no_order` only reverses `members.rims`; the `by_face`/`by_edge` sorts can be removed with every row green; no row re-keys faces | NOTE-5 | test-gap | BY EXECUTION for the surviving sort mutant; the re-keying consequence is stated as not shown |
| A5 | `lay_run`'s `declinable` reads each rim's piece against that rim's own bound; the run's lattices widen to the same piece with no read of their own `hu` | NOTE-7 | doc-or-claim-only | BY-INSPECTION |
| A6 | The test helper `holds_the_division` reads any equal-y, equal-ρ polyline as a rim and any non-boundary torus point as a lattice point; its doc claims more than the lane promises | NOTE-8 | test-gap (helper soundness and doc) | BY EXECUTION — red twice on the unmutated head on A's own bodies for those reasons |
| A7 | `runs`/`assert_route` panics if two rims disagree past the tolerance; axes coaxial only within ε not tried | NOTE-9 | code | NOT DEMONSTRATED — probed on 5 poses and held ("not falsified") |
| A8 | Stale docs still state the per-edge premise the unit ended (`tessellate.rs:673,712`, `types.rs:196`) | Style bullet 3 (sure), also Claims 14 and rubric | doc-or-claim-only | BY-INSPECTION |
| A9 | `division.rs` module doc omits the raised run's second settle and `declinable` | Style bullet 5 (likely) | doc-or-claim-only | BY-INSPECTION |
| A10 | `division.rs:289` `lay`: "no row reaches it" for the fixpoint bound, stated at the site with nothing scheduled | Style bullet 6 (unsure) | style | BY-INSPECTION |
| A11 | Disclosed and unscheduled: the raised-and-declining body, the two untraced causes, `chains`' short-loop floor under a raised n+1, release cost after the merge | Style Q6 (sure that no work item is named) | doc-or-claim-only | BY-INSPECTION |
| A12 | `lines.clone()` per face; `owners.contains` scans | Style Q7 (unsure) | style | BY-INSPECTION |
| A13 | Class pointer: look for other readers left on the old per-edge count (`budget.rs`, meter rows, `docs/TESS-BUDGET.md`); not swept | Style last bullet | style (unswept pointer, no defect asserted) | NOT DEMONSTRATED |

### Unilateral-B (4)

| # | Finding | B label | Class | Demonstrated |
|---|---|---|---|---|
| B1 | Each point is judged declinable against its neighbours as laid, then the union of every face's declines is laid with no joint re-check; two adjacent declines on one rim leave one piece past the bound. No row lays two neighbouring declines | MINOR-2 | test-gap (B's own class) | BY-INSPECTION — a 54-meshing search was executed and found no instance (the short-arc floor held every one, rim sagitta ≤ 0.44 δ) |
| B2 | B's own run-wide probe counts interior points inside a rim's chord span but cannot tell a lattice node from a correction-inserted point, so it is not evidence against claim 1 | NOTE-1 (unsure) | doc-or-claim-only (probe caveat; no defect in the PR asserted) | Executed, self-declared inconclusive |
| B3 | `division::asked` re-reads the walked-face lattice ask beside `lattice_row`: a second door onto "who lays a lattice" | Style Q1 (likely) | style | BY-INSPECTION |
| B4 | The fold's `unreachable!` for `Answer::Declines` holds by convention, not by type | Style Q7 (unsure) | style | BY-INSPECTION |

### Coding judgement calls

Three pairs sit close together and were kept apart because the reports describe
different defects with different fixes. A looser coder could merge them, and
none of them changes the tally.

- **A2 and B1 (the decline path in pass 2).** A2 is a naming defect (index k
  goes stale when n is re-settled). B1 is a missing joint check (two individually
  declinable neighbours). Naming points by angle would fix A2 and leave B1.
  Merged, they would be one bilateral MINOR/MINOR finding, and A5 would stay
  separate. Both reviewers cite their item under claim 6.
- **A3 and B3 (`division::asked`).** Same function. A3 is a behavioural gap for
  an out-of-run lattice face; B3 is a duplicated decision. Merged, it would be
  bilateral at A MINOR against B style.
- **A6 and B2 (rim and lattice-point detectors).** The same two ambiguities — a
  straight edge read as a rim, a correction point read as a lattice point — are
  reported by A against the PR's own helper and by B against B's own scratch
  probe. B never says the PR's helper has them.

Also noted: B says charts with opposite senses were checked "by inspection only".
That is a disclosure of B's own coverage, not a finding that the PR's rows do
not pin them, so A1 stays unilateral.

## 3. Tally candidates

**None.** Neither review raises a MAJOR, so no finding meets condition (a).

Nearest misses, for the record: A1 is unilateral, test-gap, deduplicated and
demonstrated by execution, but raised as MINOR. B's MINOR-1 is demonstrated by
execution and class code, but bilateral (F1) and MINOR.

## 4. Unilateral MINORs

**A only (3):**
- A1 (A MINOR-1) — chart map and sense unpinned; test-gap; demonstrated by execution.
- A2 (A MINOR-2) — index-named declined points go stale on a re-settle; code; by inspection.
- A3 (A MINOR-3) — `asked` skips an out-of-run lattice face; contract-API; by inspection.

**B only (1):**
- B1 (B MINOR-2) — adjacent declines with no joint re-check; test-gap; by inspection, search negative.

A's MINOR-4 and B's MINOR-1 are bilateral (F2, F1), each at a lower label on the
other side.

Under the looser merges in section 2 this would be A: A1 only; B: none.

## 5. Bilateral headline

Both reviews approve with fixes and find no MAJOR, and the two findings they
share at substance — the non-transitive merge chain in `lines_at` and the
unpinned half of `touched` — are each a MINOR for one reviewer and a NOTE or
style remark for the other, with the execution evidence on the MINOR side each
time.

## 6. Blind re-grade

Graded from the reports' evidence alone. MAJOR = would block a merge; MINOR =
should be fixed; NOTE. "Differs" marks a grade other than the reviewer's label.

| # | Finding | A label | B label | Re-grade | Differs |
|---|---|---|---|---|---|
| F1 | `lines_at` merge chain | NOTE | MINOR | MINOR | From A. A red row at the head shows the clustering departs from the transitive reading, and the outcome is the unresolvable pair the merge exists to remove; either the code or the text has to change |
| F2 | `touched` half unpinned | MINOR | Style | MINOR | From B. A surviving mutant on a branch that decides which faces are re-laid is a test gap, not a wording matter |
| F3 | `settle` guard duplicates `repeat_columns` | Style | Style | NOTE | No |
| F4 | Several reads of "rim" | Style | Style | NOTE | No |
| F5 | `LINE_RESOLUTION` window unregistered | unlabelled | Style | NOTE | No |
| F6 | Apex read implied, not stated | unlabelled | NOTE | NOTE | No |
| F7 | Long argument lists | rubric | rubric | NOTE | No |
| A1 | Chart map and sense unpinned | MINOR | — | MINOR | No. It is the unit's headline claim and both mutants survive, but the head is correct and the closing row already exists, so it does not block |
| A2 | Index-named declines go stale | MINOR | — | MINOR | No. Unbuilt, and the certificate backstops it, but the consequence is deterministic once n moves and the fix is small |
| A3 | `asked` skips out-of-run lattice face | MINOR | — | MINOR | No. Borderline NOTE: unmeasured, and the fix may be only widening the filed item |
| A4 | Order sorts survive mutation | NOTE | — | NOTE | No. The report does not say whether the sorts are redundant over already-ordered input |
| A5 | `declinable` reads the rim's bound only | NOTE | — | NOTE | No |
| A6 | `holds_the_division` over-reads | NOTE | — | NOTE | No |
| A7 | `assert_route` tolerance | NOTE | — | NOTE | No |
| A8 | Stale per-edge docs | Style (sure) | — | MINOR | Yes. Three docs still state the premise this unit ended, in files it touched; trivially fixable and should land with it |
| A9 | Module doc omits second settle and `declinable` | Style | — | NOTE | No |
| A10 | "No row reaches it" at `lay` | Style | — | NOTE | No |
| A11 | Disclosed items with no work item | Style | — | NOTE | No |
| A12 | Clones and linear scans | Style | — | NOTE | No |
| A13 | Unswept class pointer | Style | — | NOTE | No |
| B1 | Adjacent declines, no joint re-check | — | MINOR | MINOR | No. Borderline NOTE: B's own 54-meshing search found no instance and the certificate backstops it; what should be fixed is the missing row |
| B2 | B's probe caveat | — | NOTE | NOTE | No (not a finding against the PR) |
| B3 | `asked` as a second door | — | Style | NOTE | No |
| B4 | `unreachable!` held by convention | — | Style | NOTE | No |

Re-grade totals: MAJOR 0, MINOR 7 (F1, F2, A1, A2, A3, A8, B1), NOTE 17.
Re-grades that differ from a reviewer's own label: F1 (against A), F2 (against
B), A8 (against A's style-only placement). No finding is re-graded to MAJOR.
