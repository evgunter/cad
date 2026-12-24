# Blind coding, PR 10437: reviews A and B

Coded from the text of `A.md` and `B.md` alone. "F" is a numbered finding, "C" a claim, "Spec" the spec-deviation section, "St" the Style section. DEMO = DEMONSTRATED, INSP = BY-INSPECTION, "unmarked" = the reviewer gave no mark.

Neither report raises any finding as MAJOR.

## 1. Correspondence table

### From the numbered findings

| # | Short name | A | B | Correspondence | Severity divergence | Class | Marking |
|---|---|---|---|---|---|---|---|
| 1 | "A harmonic image's box is exact" is false; a curved harmonic channel reads looser | F1 MINOR (also C3, St) | F4 MINOR (also C3) | BILATERAL | none | doc-or-claim-only | A DEMO, B DEMO |
| 2 | `separating::apart`'s cache is keyed by slot (by pointer equality), not by face | F2 MINOR (also C8, St) | none (C8 "held") | UNILATERAL-A | n/a | contract-API | A INSP |
| 3 | New image reading not uniformly tighter than the 16 boxes; `TURN_ROOM` is absolute; "none got looser" not settled | F3 NOTE (also St) | none | UNILATERAL-A | n/a | code | A DEMO (looser images); INSP that a face could loosen |
| 4 | `Stretch::window` overshoot at a quarter survives the rows | F4 NOTE, first part | F6 NOTE | BILATERAL | none | test-gap | A DEMO, B DEMO |
| 5 | Slack halved survives the rows | F4 NOTE, second part | none | UNILATERAL-A | n/a | test-gap | A DEMO |
| 6 | Sweep rows blind to window arithmetic (misses fall between samples) | F5 NOTE (also St) | none | UNILATERAL-A | n/a | test-gap | A DEMO |
| 7 | The closing gap contributes nothing on a real loop | F6 NOTE | none | UNILATERAL-A | n/a | code | A INSP (mutant 2 green is cited) |
| 8 | Side decided with no margin at `f64` | F7 NOTE | C6 claim remark | BILATERAL | NOTE / claim remark | code | A INSP; B unmarked, cites measured strip widths |
| 9 | `work/boxes/plan.md` stale | F8 NOTE (also St) | none | UNILATERAL-A | n/a | doc-or-claim-only | A unmarked |
| 10 | `stretches.rs:134` says "None" of a `Vec` field | F8 NOTE (also St) | none | UNILATERAL-A | n/a | doc-or-claim-only | A unmarked |
| 11 | `cover.rs:2189` "is not positive" where it may be undecided | F8 NOTE | none | UNILATERAL-A | n/a | doc-or-claim-only | A unmarked |
| 12 | Thin faces stay undecided and cover the whole ball; not disclosed in the body or the closed row | none | F1 MINOR (also C11, Spec) | UNILATERAL-B | n/a | code (looseness), with a disclosure part | B DEMO |
| 13 | Undecided thin faces are the dearest to read | none | F2 MINOR (also C7) | UNILATERAL-B | n/a | code (cost) | B DEMO (ratio only) |
| 14 | The budget is not 256 stretches (1,024 seen) | none | F3 MINOR (also C7, Spec) | UNILATERAL-B | n/a | doc-or-claim-only | B DEMO |
| 15 | Unsound shoelace mutant (`2·p.y`) survives; no asymmetric loop in the rows | none | F5 MINOR (also C12) | UNILATERAL-B | n/a | test-gap | B DEMO |
| 16 | The tracker row on side readers is incomplete, and the overlapping readers do not name each other | St Q1 ("matters most"), names `chart_region.rs`, `loop_winding.rs` | F7 NOTE and St Q1 ("matters most"), names `spline_trim.rs` `chart_side` | BILATERAL | style / NOTE | doc-or-claim-only (duplication behind it) | A unmarked, B INSP |
| 17 | The nets row proposes as new a lead that `chart_side` already carries out | none | F7 NOTE, last part | UNILATERAL-B | n/a | doc-or-claim-only | B INSP |
| 18 | `bounded_chart_window`'s early return may be looser if a hole is called outer | none (C3: early return "sound") | F8 NOTE | UNILATERAL-B | n/a | code | B INSP; no case found |

### Only in the claims, spec-deviation or Style sections

| # | Short name | A | B | Correspondence | Severity divergence | Class | Marking |
|---|---|---|---|---|---|---|---|
| 19 | "No other verdict moves" not settled | C9 claim remark | none (C9 "held") | UNILATERAL-A | n/a | doc-or-claim-only | unmarked |
| 20 | Cost rise is real but measured lower than the body's; a per-body memo is the recovery | C10 claim remark | C10 claim remark | BILATERAL | none | code (cost) | both unmarked, both measured |
| 21 | Spindle (lemon, apple) cuts mostly refuse, so their windows are little tested | C1 claim remark | C1 claim remark | BILATERAL | none | coverage remark (test-gap) | both unmarked |
| 22 | Torus booleans very slow, not from this diff | C1 claim remark | C1 claim remark | BILATERAL | none | code (outside the diff) | both unmarked |
| 23 | Duals checked by inspection only | C6 claim remark | C6 claim remark | BILATERAL | none | coverage remark (test-gap) | both INSP |
| 24 | Hosted gate vacuous on the draft; evidence is the body's local run | verdict paragraph | "What I ran" | BILATERAL | none | doc-or-claim-only | both unmarked |
| 25 | Closing step's turns, and loops after the first, are held by one `topo` row alone | none (C12 names that row as the catch, without remark) | C5 claim remark | UNILATERAL-B | n/a | test-gap (thin, not open) | B unmarked, mutants run |
| 26 | Nets left out (reported deviation) | Spec; C10 | Spec; C10 | BILATERAL | none | code (scope) | both unmarked |
| 27 | Circle through a pole left out (reported deviation) | Spec | Spec | BILATERAL | none | code (scope) | both unmarked |
| 28 | Rows stand 1e-5 from the pole, not a few epsilon | Spec | none | UNILATERAL-A | n/a | test-gap | unmarked |
| 29 | Slack argument is neither of the spec's leads | Spec ("an improvement") | none | UNILATERAL-A | n/a | doc-or-claim-only | unmarked |
| 30 | Comparison harness behind the cost and "none looser" claims not committed | Spec; St Q6 | none | UNILATERAL-A | n/a | doc-or-claim-only | unmarked |
| 31 | Rectangle fold silently reads every rated kind on every carrier; no row has a focal edge | Spec (silent) | none | UNILATERAL-A | n/a | test-gap, with a disclosure part | unmarked |
| 32 | `sphere_region` weighed and declined (reported deviation) | none | Spec | UNILATERAL-B | n/a | doc-or-claim-only | unmarked |
| 33 | `area_sense` mutates the loops, so the window depends on call order | St Q7 ("matters most"); rubric | none | UNILATERAL-A | n/a | code | unmarked |
| 34 | Two cutting policies with separate, unexplained budgets | St Q7/Q1 ("matters most") | St Q7 ("matters most") | BILATERAL | none | code | both unmarked |
| 35 | `Stretch` is pcurve analysis living in `topo::cover` | St Q1 | none | UNILATERAL-A | n/a | code | unmarked |
| 36 | `chart_boundary` still boxes 16 pieces by hand | St Q1 | none | UNILATERAL-A | n/a | code | unmarked |
| 37 | Docs too long, `area_sense`'s convergence paragraphs above all | St Q2 | St Q2 | BILATERAL | none | doc-or-claim-only | both unmarked |
| 38 | The convergence-rate claim is pinned by one row only | St Q2 | none | UNILATERAL-A | n/a | test-gap | unmarked |
| 39 | Ring-lumps row in `pair_doors_read_apart.rs` lost its discrimination | none (C9: other rows "read correctly") | St Q3; C9 | UNILATERAL-B | n/a | test-gap | unmarked |
| 40 | "Read to a 64th of a radian" is untrue once 8 halvings end | none | St Q5 | UNILATERAL-B | n/a | doc-or-claim-only | unmarked |
| 41 | `cover.rs` doc lines run past the wrap | none | St Q2 | UNILATERAL-B | n/a | doc-or-claim-only | unmarked |
| 42 | `chart_boundary` builds a `LoopRead` in a `matches!` guard | none | St Q7 | UNILATERAL-B | n/a | code | unmarked |
| 43 | `open_loop` guards a second loop that only test rows send | none | St Q7 | UNILATERAL-B | n/a | code | unmarked |

### Counts

| Scope | Bilateral | Unilateral-A | Unilateral-B | Total |
|---|---|---|---|---|
| From the numbered findings (1-18) | 4 | 8 | 6 | 18 |
| Elsewhere (19-43) | 9 | 9 | 7 | 25 |
| All | 13 | 17 | 13 | 43 |

## 2. Tally

**The tally is empty (size 0).** Criterion (a) needs a defect raised as MAJOR, and neither report has one. The nearest candidates are the unilateral MINORs:

| Line | (a) unilateral and MAJOR | (b) class | (c) deduplicated | (d) demonstrated | Enters |
|---|---|---|---|---|---|
| 2 (A) slot-keyed cache | fails: MINOR | passes: contract-API | yes | fails: by inspection | no |
| 12 (B) thin faces keep the ball | fails: MINOR | passes: code | yes | passes | no |
| 13 (B) undecided faces dearest | fails: MINOR | passes: code (cost) | yes | passes (ratio only) | no |
| 14 (B) budget is not 256 | fails: MINOR | fails: doc-or-claim-only | yes | passes | no |
| 15 (B) shoelace mutant survives | fails: MINOR | passes: test-gap | yes | passes | no |

## 3. Unilateral MINORs

- **A only (1):** line 2.
- **B only (4):** lines 12, 13, 14, 15.

## 4. Contradictions

1. **Is the closed sphere row finished?** (line 12)
   - A, C11: "Both closed rows are finished by this diff for their stated shapes; the two filed rows say what is left."
   - B, C11: "The torus row is finished. The sphere row is not quite, because of finding 1." (B's F1: the closing note's "Two shapes still cover the ball" omits thin faces.)
2. **Claim 7, the budgets.** (line 14)
   - A, C7: "**Held.** Each round cuts at least the widest stretch, so the cutting ends"; its Style section gives the budgets as "(256, 8, 8, 1/64)".
   - B, C7: "soundness held, the number broken"; F3: "The budget is not 256 stretches."
   - They agree that the cutting ends and is sound.
3. **Claim 9, the verdicts.** (lines 19, 39)
   - A: "The named verdict is right; 'no other moves' not settled (suites not re-run)" and "The other changed rows read correctly by inspection."
   - B: "**Verdicts: held.**" and "The other changed rows still hold their subject, except as noted under Style on `pair_doors_read_apart`." B did not run the full suites either.
4. **Can a thin loop's side be read wrong?** (line 8; partial)
   - A, F7: "images stand up to the band off their edges, and a loop thinner than that could read either side."
   - B, C6: "A curved loop cannot reach rounding, because its slack leaves it undecided near `1e-6`"; only a straight-only loop is exposed, in "a face far thinner than the band".
   - A's mechanism is image error and B's is rounding, so both can be true.
5. **Is there a simple recovery of the cost?** (line 20; mostly wording)
   - A, C10: "A simple recovery is a window read once per face per body; that removes nearly all of it".
   - B, C10: "No small change recovers it"; "A cover memo per body within one operation is the real lever".
   - They name the same remedy and differ on its size.

Apparent only:

- **Gap mutants** (line 7). A: "`ZZ_MUT=2` (gap dropped) is green everywhere." B: "Dropping the gaps goes red in four rows." A's mutant 2 drops the closing gap only, and A's mutant 1 ("gaps between images") was caught.
- **Worst read time** (line 13). A: "worst observed 1.4 ms unloaded". B: "1.8 to 6.9 ms on the thin faces". The faces and machine load differ, and B disclaims the absolute values.
- **Size of the cost rise** (line 20). A: "about 10%" (dev build, balls by balls). B: "about 16%" (release, double cuts). The builds and workloads differ.

## 5. Doubts

- **Line 16.** Coded BILATERAL because both say that the same tracker row misses readers of a loop's side. They name different missing readers, so it could be split into one UNILATERAL-A style line and one UNILATERAL-B NOTE. B's Style section does say to look next in `chart_region.rs`, the file that A names.
- **Line 12.** Coded as one line, class code. It could be split into the loose cover (code) and the omission from the body and the closed row (doc-only), or be classed doc-only whole, since B calls the behaviour sound.
- **Line 13.** Could be folded into line 12 as another effect of undecided thin faces. B-only MINORs would then be 3.
- **Line 2.** Coded contract-API, since it is correct with today's callers. It could be code.
- **Line 3.** Coded code (looseness). It could be doc-or-claim-only, as a challenge to the body's "None got looser".
- **Line 4.** Coded separately from lines 5 and 6. All three could be one line, "the rows pin the window and slack constants loosely", which would be bilateral.
- **Line 7.** Marked by inspection by A, though A also cites a surviving mutant.
- **Line 8.** A numbered NOTE against a claim remark. If claim remarks did not count, it would be UNILATERAL-A.
- **Line 25.** Could be BILATERAL, since A names the same row as what catches the exit-sign mutant. A does not say that it is the only one.
- **Line 34.** A folds the harmonic shortcut and the 16-box arm into the same remark; those parts are A's alone. The shortcut is coded under line 1.
- **Line 38.** Could be folded into line 37.
- **Lines 20 to 24, 26, 27, 29 and 32** are observations or reported deviations and not defects. Without them the counts are 6 bilateral, 16 unilateral-A and 12 unilateral-B.

None of these alternatives changes the tally, because no line in either report is MAJOR.
