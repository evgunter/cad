# Blind coding: PR 9147 pair (A / B), frozen head 4c9c76dfd

**Verdicts:** A gave APPROVE-WITH-FIXES and B gave NOT-MERGEABLE-AS-IS. B's verdict rests on its F1. A raised no MAJOR; B raised one (F1).

## 1. BILATERAL

| # | Finding | A | B | Execution |
|---|---|---|---|---|
| 1 | At f64, a crossing near parameter 0 gets a bracket that is not adjacent, so `decide_each` reads `Stretch` (64 halvings, no adjacency stop). The PR body's "at f64 one or two scalars" and the `BISECTIONS` doc (`walk.rs:113-116`) are false. Class: contract-API plus doc. | MINOR (A1, plus style S1) | MINOR (F3) | Both: red rows |
| 2 | The door's composite sign re-read (`certify.rs:3073`, `changes_sign`) is pinned by no row. Class: test-gap. | MINOR (A2) | MINOR (F5) | Both: surviving mutant. A also adds a row that is green at head and red under the mutant. |
| 3 | At Interval, `decide_each` on a composite crossing is `Each::Stretch` practically always (A) or always (B). Class: contract-API. **Divergence:** A says the PR-body sentence is "literally true"; B says it describes arms no crossing reaches. | NOTE (A4) | MINOR (F4) | A: bracket widths measured, conclusion by inspection. B: executed (220/220, red row). |
| 4 | The knot `speed_hi` mutant `max`→`min` (`walk.rs:301`) survives, and each side judges it not observable or near-equivalent. Class: test-gap. | NOTE (A3) | NOTE (F6, first half) | Both: surviving mutant, no failing fixture |
| 5 | `end_rule_rows::the_spline_count_reads_a_joined_end_through_the_trim` accepts `In \| OnEdge` while its doc says the root sits 2K·ε inside. Class: test-gap. | style S4 (unsure) | style Q3 (likely) | Both: inspection |
| 6 | `enclosure_rows` is too narrow to see the failure classes found. A: one straight Bézier at t≈0.3, no knot, near end or small t. B: fixed ε, tuned width bound, sines ≥ 1e-3. Class: test-gap. | style S5 (sure) | style Q3 (sure), plus F1's last bullet | A: inspection. B: partly executed (unclear), since it says the row "reds first" at ZERO=1e-12. |
| 7 | The CI red (`every_withdrawn_tolerance_stays_withdrawn`) is main's own. Not a defect. | NOTE (A5) | unlabelled | Both: reproduced on base |
| 8 | The python comparison against main is unscheduled. Class: process or disclosure. | Deviations | style Q6 | A ran the pinned half on both trees. B did not run it. |

**Agreed claim answers (not findings):**
- The `past_the_end` redirect is better than the letter of the brief.
- The deleted joined-by-stretch arm now refuses `Reach`.
- `Bracket` is sealed, and `stated*` is test-only.
- Skipping the sign read for `crosses:false` is sound.
- `OutsideBracket` is reachable only by a moved proposal.
- DL1 at `Dual64` holds.
- The cost is held.

## 2. UNILATERAL A

All five are style items with no severity label, and all are by inspection.
- **S2.** `roots.rs:179-185, 205`: `Unsettled::Reach`'s doc and its `said` text still blame shallowness (a half-fix). Class: doc-or-claim-only.
- **S3.** The open SPLICE row `a-joined-ends-run-is-certified-from-the-proposed-root-on-a-torus` concerns the fallback this PR deletes, and is left open and unmentioned. Class: doc-or-claim-only (tracker).
- **S6.** `changes_sign` tests the sign of a product. At f64 that product underflows to `Zero` below about 1e-162, which passes a bracket that has no sign change. Pre-existing for the conic. Class: code.
- **S7.** The `past_the_end`-on-`Meter` arm is pinned only indirectly, and "no fixture reaches" the new `Meter` refusal carries no row. A ran no arm-removed mutant. Class: test-gap.
- **S8.** `settle` maps `Touch` to `Bracket::end(t)`, but a touch is never proposed, so that bracket is dead. Class: code.

## 2. UNILATERAL B

- **F1. MAJOR, executed (measured wrong value).** Class: code / contract-API.
  - At f64 the stored root stands 55.9 zero bands from the model's root at ε=1e-12, on the PR's own fixture, and 5.4 bands at default ε with sine 1e-5. The stated reach is ≤ 3e-17 m.
  - On main, the lever's reach of 1e-9 m covered the same displacement.
  - The tree's other doors put a root-slack rung there: `conic_quadric.rs:75-81` and `line_quadric.rs:1596`, with a P0 precedent in PR 4357.
  - The reading flip (`OnEdge` vs `In`/`Outside`) is argued, not executed: B built no topo body.
  - B's claim-2 falsification, style Q4, style Q6 and the sweep's blind spot are the same defect.
- **F2. MINOR, executed (red row; main stores the same crossings).** Class: code. At Interval the door refuses `Unbracketed` for the walk's own bracket: 2 of 3 crossings on a rational cubic × 1 km cylinder, 1 of 3 on a 500 m sphere. The walk proves the side on the whole interval end; the door re-reads at `lo.lo()`/`hi.hi()`. Style Q7 is its fix.
- **F6 (second half). NOTE, executed.** Class: test-gap. A mutant forcing reach to zero is killed by one Interval width row only, and every f64 row asserts only `reach < 1e-6·ZERO`.
- **F7. NOTE, inspection.** Class: code (behaviour vs doc). When `past_the_end` is entered from `Meter`, the continuation has no sign change, so its chord test passes vacuously, while the doc (`walk.rs:990-997`) promises a chord bound.
- **F8. NOTE, inspection.** Class: contract-API (cross-PR). `composite::Bracket::on_value_channel` becomes dead code once 9104 lands.
- **Claim 8 prose. Inspection.** Class: doc-or-claim-only. `admit_stored`'s doc (`certify.rs:2997-3003`) omits the composite, and `piece.rs:1-4` still claims to be the one home of the bisection.
- **Style Q1/Q5 ("sure"). Inspection.** Class: code (duplication). `composite::Bracket` duplicates `half_angle::Bisected`, and `walk::sign_change` duplicates `piece::sign_change`. B says the two already disagree on what an Interval end is.

## 3. CONTRADICTIONS

- **C1. Claim 2, normative half.** A: the real-number reading is already what DL5.2 and `[simple.conditioned]` say, so nothing waits on Ev and the P3 row is the right vehicle. B: it is an unratified reading with a P0 precedent against it, and it needs a rung or Ev's ruling. Both argue from reading the text; neither side has execution here.
- **C2. Claim 2, practical half.** A (inspection): the miss is at most about 0.06 band, so no fixture can flip a definite answer, and the f64 reach "stays sound". A's own measured worst is 0.048 band over its 80 fixtures. B: misses of 5.4 and 55.9 bands with reach ≈ 0. **B carries the executed evidence** for the magnitude. Neither executed a flip.
- **C3. Claim 3, `Unbracketed` reachability.** A (inspection, inclusion-monotonicity argument): unreachable from a proposal the walk minted. B F2: reachable at Interval, shown by a red row. **B carries the executed evidence.** The code at head is consistent with B's mechanism: `closed` proves the side via `net.eval(t)` on the interval end, while `changes_sign` reads `carrier.eval_at(bracket.0 = lo.lo())`.
- **C4. The Interval `decide_each` sentence** (bilateral item 3). A says it is true; B says it is wrong. B executed (red row); A executed width measurements only.
- **Tension, not a contradiction: claim 4.** A found main and head identical on 180 fixtures. B found 11 of 1440 fixture × scalar pairs differ, 2 of them F2. The fixture sets differ, and both executed.

## 4. TALLY (rule 6)

Only one finding was raised as MAJOR by either side: B's F1.
- **(a) Pass.** B raised it as MAJOR. A never raised it as a finding at any severity; A asserted the opposite under claim 2 (C1, C2).
- **(b) Pass.** The defect is the f64 bracket's stated reach not covering the model's root, with no slack rung. That is code / contract-API, not prose.
- **(c) Pass, counted once.** B's claim-2 falsification, Q4, Q6 and the sweep's blind spot fold into it. It is distinct from F3/A1 (a bracket that is wider, not displaced). F7, which B calls "the same rounding class", is a NOTE and does not bear on the count.
- **(d) Pass: a measured wrong value.** B's exact-rational oracle measured a 55.9-band miss against a reach of ≤ 3e-17 m. That is wrong both under DL5.2's "lies within that enclosure" and against the PR's own stated bound of 0.057 band. The topo-level flip was not executed.
- **(e) Pass.**
  - Identical briefs, one frozen head, dispatched 4 s apart, neither interrupted, no relaxation.
  - The identical mid-review message reached both at the same time, so it does not make their permitted methods differ (rule 4).
  - Neither report discloses a glimpse.

B's F2–F5 are MINOR and A raised nothing at MAJOR, so all of them fail (a): recorded, not tallied.

**Result: +0 A / +1 B.** This is contingent on C1: if Ev rules that DL5.2 at f64 is the real-number reading (A's position), F1 reduces to a wording matter, fails (b), and the tally is +0 / +0.

## 5. Execution shortfalls (as each side reports them)

**A did not run:**
- the demos, which it calls the orchestrator's;
- an independent re-oracle of `face_reading_rows` and of SPLICE's three `end_rule_rows` (claim 6);
- an arm-removed mutant for `past_the_end` (claim 4); it instrumented the arm instead;
- a C1-knot fixture for the min-speed mutant (claim 1);
- a comparison of unpinned python answers against main (claim 6);
- a fixture search for claim 2's practical half; that half is by inspection.

**B did not run:**
- the python suite at all (claim 6);
- the demos;
- a topo body for F1 (claim 2's practical half);
- a merge with 9104 or 9127;
- the PR's rows under `CAD_TOLERANCE_EPS`, which the brief does not ask for;
- an oracle on the moved rows beyond the arc/brick row, which it held "by inspection plus green fast set";
- style Q2, done by grep only.

**Both:** neither ran the demos, and neither report mentions the mid-review lead about a demo render drift. The brief cuts both ways here: claim 6 asks for demos compared with main, while its CI section says the render run is the orchestrator's.

## 6. Coding uncertainties

- **F1's status.** A did discuss the f64 miss, but only to hold the claim. I coded F1 as UNILATERAL B plus a contradiction, because A never raised it at any severity and its review would have let it through. A strict reading of rule 6's "never mentioned it" could leave F1 as neither bilateral nor unilateral.
- **Bilateral item 6 (`enclosure_rows`).** Coded bilateral as one test gap, although the two describe different blind spots.
- **A S7 vs B F7.** Both concern the `Meter` → `past_the_end` arm. I coded them as separate defects: pin coverage (A) versus a vacuous chord test that contradicts its doc (B).
- **A S6 vs B F2.** Both live in `changes_sign`. I coded them as separate defects: f64 product underflow (A) versus Interval re-reading at different scalars from the ones the walk proved (B).
- **Blinding.** The pair directory also holds `r1-report-full.md`, `r1-report.md` and `r2-report.md`. I did not open them, but they sit beside the attribution-stripped files.

