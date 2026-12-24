# Blind coding, PR 10340, reports A and B

Coded from the two reports and rule 6 alone. "Residue" is the part of a bilateral finding that the other report does not raise. It is not counted as a finding of its own.

## 1. Correspondence

### Report A (0 MAJOR, 3 MINOR, 7 NOTE)

| A | Defect | Code | Counterpart | Severity and difference |
|---|---|---|---|---|
| M1 MINOR | A silent stage leaves `FootRead::On` records on the log (`held` calls `foot`) | BILATERAL | B M1 | MINOR / MINOR. Both demonstrated |
| M2 MINOR | No row holds the log's honesty | BILATERAL, in part | B M1, last sentence ("no row can see it"), and B's test rubric | MINOR of its own in A, a clause of a MINOR in B. A by surviving mutants 13 and 14, B by reading. Residue: holding the foot to the span is unpinned (mutant 3) |
| M3 MINOR | Spans that share an end still escalate on a near touch, unmarked in the README's *Not yet* | UNILATERAL | none | |
| N1 NOTE | The PR body reports the rounding charge as a deviation, and it is not one | UNILATERAL | none. B lists the charge as a reported deviation and accepts it | |
| N2 NOTE | The `far-centre` marker covers terms that are not a conic's far centre | BILATERAL | B N1 | NOTE / NOTE. Both have the line's terms. Residue: the ellipse held on its arc |
| N3 NOTE | A bound passes the true distance by coordinate rounding near 900 m, beyond the charge | BILATERAL | B N2 | NOTE / NOTE. Both demonstrated. A says that a doc sentence is false at the edge, B says "no defect" |
| N4 NOTE | The tracked row for readings outside the reader door does not list this user | UNILATERAL | none (see 5) | |
| N5 NOTE | The concentric arm of coplanar circles is probably unreachable | BILATERAL | B N4 | NOTE / NOTE. Both by inspection. Residue: the docs still call it the deciding reading |
| N6 NOTE | `meet` can use gigabytes on one pair (pre-existing) | UNILATERAL | none | |
| N7 NOTE | The `thin_far_rows` comment's old count was wrong (pre-existing, now right) | UNILATERAL | none | |

### Report B (0 MAJOR, 3 MINOR, 6 NOTE)

| B | Defect | Code | Counterpart | Severity and difference |
|---|---|---|---|---|
| M1 MINOR | As A M1 | BILATERAL | A M1; its last sentence is A M2 | MINOR / MINOR |
| M2 MINOR | `f64` and `Interval` disagree on `shared` for two arcs of one stored circle | UNILATERAL | none. A codes claims 5 and 7 "held", and says that it did not sweep this edge | |
| M3 MINOR | `shared: None` rests on a dropped in-gap one-curve reading that the log does not show | UNILATERAL | none. A's mutant 14 and second style point touch the same dropped reading, but neither says that it should be shown | |
| N1 NOTE | As A N2 | BILATERAL | A N2 | NOTE / NOTE |
| N2 NOTE | As A N3 | BILATERAL | A N3 | NOTE / NOTE |
| N3 NOTE | The README says that any two closed-form curves are read, and two lines are not | UNILATERAL | none | |
| N4 NOTE | As A N5 | BILATERAL | A N5 | NOTE / NOTE |
| N5 NOTE | The charge is also taken at `Interval`, which carries its own rounding | UNILATERAL | none | |
| N6 NOTE | At ε 1e-12 a few pairs drawn in or near the gap read "no meeting", cause unknown | BILATERAL, probable | A's unnumbered remark under "What I executed" | NOTE in B, no severity in A. A saw it at the base too, with the stage silent. B did not attribute it |

### Style, short form

| A | Code | Counterpart |
|---|---|---|
| 1 Stage's feet are a second read of `end_candidates`' | BILATERAL | B 1 |
| 2 `one_curve` read twice | BILATERAL | B 2 |
| 3 `some_apart_bound` takes a predicate for a test's sake | UNILATERAL | |
| 4 Charge's terms written three times | UNILATERAL | (B 5 is the same habit at another place) |
| 5 Which plane's normal, held by a comment | UNILATERAL | |
| 6 Stock `far-centre` reason at every site | BILATERAL | B 3 |
| 7 `first_road`'s docs written for one reading | UNILATERAL | |
| 8 `a_pair_whose_ends_met_…` cannot fail on its guard | UNILATERAL | (B 6 is the same question of other rows) |
| 9 The ellipse's *Not yet* in four places | UNILATERAL | |

| B | Code | Counterpart |
|---|---|---|
| 1 End feet computed twice | BILATERAL | A 1 |
| 2 `decides_one_curve` reads ahead | BILATERAL | A 2 |
| 3 Stock `far-centre` reason | BILATERAL | A 6 |
| 4 `expect` reason names two callers | UNILATERAL | |
| 5 `left_by_the_stage` restates the threshold | UNILATERAL | |
| 6 Weak assertions `met > 0`, `near > 0` | UNILATERAL | |
| 7 "Red where…" carried over unconfirmed | UNILATERAL | |
| 8 Module docs longer than the stage | UNILATERAL | |
| 9 Measurements that nothing takes again | UNILATERAL | |

## 2. Unilateral findings

| Finding | Severity | Class | Demonstrated by execution |
|---|---|---|---|
| A M3 | MINOR | doc (a missing mark and row; the behaviour is the base's) | yes, 24 of 24 pairs refuse at both trees |
| A N1 | NOTE | claim | no |
| A N4 | NOTE | doc | no |
| A N6 | NOTE | code, pre-existing | yes |
| A N7 | NOTE | doc, pre-existing | yes, a count |
| B M2 | MINOR | claim (two claims too wide; the behaviour is measured) | yes |
| B M3 | MINOR | contract-API (what the log tells its reader) | yes for the record; its weight is argued |
| B N3 | NOTE | doc | no |
| B N5 | NOTE | code | no |

Residue, not counted: A M2's mutant 3 (test-gap, demonstrated).

## 3. Tally by rule 6

**No finding enters the tally: 0 for A, 0 for B.**

- (a) Neither report raises a MAJOR, so every finding stops here. There is no MAJOR whose exclusion needs a reason.
- (b) to (d) Not reached.
- (e) **In doubt, for the orchestrator to settle.** B says that it was "cut short": the build slot was held by others, it "was asked to finish", and 20 mutants and several probes never ran. A ran 16 mutants. On B's own words that is a truncated review, which (e) excludes. If the request to finish was a relaxation given to B alone, rule 4 excludes the pair too. The tally is 0 either way, but **whether the pair enters the pair count depends on it**. If it is excluded, its unilateral counts are of a truncated review and are not a clean measure of variance.

Both reports disclose isolation, and neither reports a glimpse of the other's findings.

## 4. Counts

| | A | B |
|---|---|---|
| MAJOR, MINOR, NOTE | 0, 3, 7 (10) | 0, 3, 6 (9) |
| Bilateral | 5 (2 MINOR, 3 NOTE) | 5 (1 MINOR, 4 NOTE) |
| Unilateral | 5 | 4 |
| of these MAJOR | 0 | 0 |
| of these MINOR | 1 (M3) | 2 (M2, M3) |
| of these NOTE | 4 (N1, N4, N6, N7) | 2 (N3, N5) |
| Unilateral, demonstrated | 3 (M3, N6, N7) | 2 (M2, M3) |
| Unilateral, not demonstrated | 2 (N1, N4) | 2 (N3, N5) |
| Style: bilateral, unilateral | 3, 6 | 3, 6 |

The bilateral findings are 6 defects: 4 clean pairs (A M1 = B M1, A N2 = B N1, A N3 = B N2, A N5 = B N4), one part match (A M2 in B M1) and one match to an unnumbered remark (B N6).

## 5. Where I was unsure

- A M2: coded bilateral because B says that no row can see the log. B gives it one clause, so a stricter coder could call it unilateral (MINOR, test-gap, demonstrated).
- B N6: the two reports may have seen different pairs. If A's remark is not counted, B N6 is unilateral (NOTE, code, seen in a run, not attributed).
- B M2: "claim" follows B's own words. The lanes do part on a decided answer, so contract-API or code is arguable.
- B M3: between contract-API and doc. B says that the spec asks for the answer and that only the record is at issue.
- A M3: between doc and code. A asks for a mark and a row, and for no code.
- A N4 and B style 4: both are about the marker near `pose.rs:2009`, but one is a tracker row that omits a user and the other a caller list kept by hand. Coded as two defects.
- A N7: it reports a comment that the PR has already put right, so it is hardly a defect. Counted because A numbered it.
- Rule 6(e): I have only B's account of why it stopped.
