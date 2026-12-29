# Blind coding, PR 12098, head `a80bfb2a1f`

Coding notes.
- protocol.md defers the BILATERAL / UNILATERAL criteria to `docs/DUAL-REVIEW-PROTOCOL.md` rule 6, which was not supplied. Matching follows the brief: same defect, same place.
- protocol.md does not say Style answers are findings, so they are not coded as findings.
- A finding is what a review labels MINOR or NOTE (neither has a MAJOR). B's NOTE 5 and NOTE 6 mostly report claims that held and mutants that went red, not defects. They are rows because B labels them NOTE; counts are given with and without them. A reports the same kind of result under "Claims", unlabelled.

## Findings table

| Id | Finding | A | B | Class | Run, A | Run, B |
|---|---|---|---|---|---|---|
| F1 | `psi_formed`'s doc (`injective.rs:14423`) says "`ψ` or a multiple of it", which would make the meet unsound; it returns ψ or a symmetric bound holding ψ. | MINOR (1) | MINOR (2) | both | no: by inspection (only the soundness was run) | yes: "by inspection and run" |
| F2 | The audit row (`predicate-dimension-audit.md:940`) says each value is met with its mean value form, but the graph separator's never is. | MINOR (2) | — | A only | no | |
| F3 | A row's own cosine miss is spent up to twice, so a 0.6 ε row can refuse, and `FocalTrig`'s doc does not mention the cost. | NOTE (3) | — | A only | yes | |
| F4 | The PR body's "a slender cone with a far apex reads as well as any" is true only of test fixtures; no production code was found that makes a circle-held cone. | NOTE (4) | — | A only | yes (run and by inspection) | |
| F5 | The PR body leaves out ops on these bodies that answer `Crosses(Coincidence)`, form on or off. | NOTE (5) | — | A only | yes | |
| F6 | Cones slid 1e-4 off their edges read `Embedded`, form on and off, though one direction appears to cross the cut plane; the PR's must-refuse row does not show this. | NOTE (6) | — | A only | yes (verdicts; cause "likely") | |
| F7 | "Nothing is conceded that was not before" (`injective.rs:14413-14421`) is false: the meet concedes the whole ε where main refused from about ε/2, changing verdicts on spoiled bodies. | — | MINOR (1) | B only | | yes |
| F8 | Stale docs on the new form: the test doc at `:79990`, the `Form` arm list at `:14604`, and `Form::Row`'s doc at `:14587`. | — | MINOR (3) | B only | | no |
| F9 | Some refusals cost far more (285 to 19,981 splits in one union), so "none splits more" is not general and the PR body should say so. | — | MINOR (4) | B only | | yes |
| F10 | Claims that held (no defect stated). | — | NOTE (5) | B only, confirmation | | yes |
| F11 | All nine mutants are red in the PR's rows; four of them rest on a single row. | — | NOTE (6) | B only, confirmation | | yes |
| F12 | The new tracker row closes a row that exists only on PR 10686's branch, so the name dangles if that PR is dropped. | — | NOTE (7) | B only | | no |

Overlaps outside the table:
- `over`'s doc (`:14341`) still naming `Trig::psi` is in B's MINOR 2 and in A's Style (Q4). It is not a separate row, since B files it inside F1 and A only under Style.
- B's verdict line counts "one duplicated formula" (Kepler's relation) among the fixes, but it appears only under B's Style (Q1), so it is not coded.
- F5: B's NOTE 5 also records 8 `Crosses` verdicts, on and off, but not as a gap in the PR body. Not matched.

## Contradictions

1. **The audit row: direct.**
   - A, MINOR 2: "The audit row claims more than the code does."
   - B, NOTE 7: "The audit row is accurate."

Tensions that are not strict contradictions:

2. **Moved cones.** Different moves, and sizes of 1e-4 against 20 ε, so both can be true.
   - A, NOTE 6: a wall slid 1e-4 "is `Embedded` in both modes. By my geometry one of the two directions crosses the cut plane by about 6e-5."
   - B, NOTE 5: "Cones moved 20 ε into the cut: every one that truly crosses was refused."
3. **Effect of the second enclosure on verdicts.** Different bodies: A's 48 two-cone ops, B's spoiled cut cone.
   - A, claim 8: "With `ψ`'s second enclosure off, the verdicts at 1e-9 are the same."
   - B, MINOR 1: "With the meet off, both are refused. With the meet on, they are `Embedded`."
4. **Completeness of `FocalTrig`'s doc.**
   - A, NOTE 3: "`FocalTrig`'s doc does not mention the cost."
   - B, Ratings: "`FocalTrig`'s argument is exact and complete."
5. **Length of `FocalTrig`'s doc (Style).**
   - A, Q2: "about 35 lines of argument for about 45 of code" (under its heading "Comment longer than code").
   - B, Q2: "`FocalTrig`'s doc is longer than its code."

## Ratings

| | A | B |
|---|---|---|
| Idiom / structure | 4 | 4 |
| Test quality | 5 | 5 |
| Doc / comment honesty | 4 | 3 |
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |

## Counts

| Severity | Both | A only | B only |
|---|---|---|---|
| MAJOR | 0 | 0 | 0 |
| MINOR | 1 | 1 | 3 |
| NOTE | 0 | 4 | 3 (1 without the confirmations F10, F11) |
| Total | 1 | 5 | 6 (4 without) |

- Totals per review: A 2 MINOR, 4 NOTE; B 4 MINOR, 3 NOTE. 12 distinct findings (10 without F10, F11).
- Demonstrated by a run: A 4 of 6 (F3, F4, F5, F6; no MINOR). B 5 of 7 (F1, F7, F9, F10, F11), or 3 of 5 without the confirmations (all three MINOR).
