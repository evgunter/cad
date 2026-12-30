# Coding of A and B, PR 12183

Read: A.md and B.md only. "demo" = by a run, "insp" = by inspection, as the report says. "(u)" = unrated in its report, counted as NOTE. B's ids M1-M5 are its MINOR section, not MAJORs.

## Bilateral (12)

| # | A | B | Finding | Class | Sev A / B | Shown A / B | Divergence |
|---|---|---|---|---|---|---|---|
| 1 | F2, claims 5 and 11, Q5 | M5 | The reason given for `Keeps` (each edge of a part was the face's own) is not always so | doc | MINOR / MINOR | demo / edge demo, reach to a parted face insp | A has a parted face named with a neighbour's edge; B only infers that one could be |
| 2 | F3, claim 4 | M3, S3 | `WhichFace` is not marked *Not yet* beside its rule and has no tracker row | doc | MINOR / MINOR | insp / insp | A: the message's advice cannot be followed on a wall that does not go round. B: the advice reads as right |
| 3 | F4 row 1 | claim 8 `which` | No row holds `WhichFace` (the PR admits it) | test-gap | MINOR / NOTE (u) | demo / demo | severity |
| 4 | F4 row 2 | M1, S4 | No row holds `is_there` for a used-up face whose key lives on | test-gap | MINOR / MINOR | demo / demo (that such a body exists: insp) | none |
| 5 | F4 row 4 | claim 8 `opens`, S4 | No new row holds `opens` (which void or sign an opened cavity has) | test-gap | MINOR / NOTE (u) | demo / demo | severity |
| 6 | F6 | N1, claim 2 | `origins_stand` is red on right bodies: an edge's origin has other neighbours now; main too | code (A) / test-gap (B) | NOTE / NOTE | demo / demo | A: a question of the rule, and a name stands on the other half. B: the map is defensible, the oracle too strict |
| 7 | F7, claims 6 and 11, Q5 | N2, claim 6, `firstrefusal`, S5 | After a cut has come off, the last refusal is returned, not the first; the text does not say so | doc | NOTE / NOTE | insp / demo | none |
| 8 | F8 first item, Q4 | M4, S2 | The doc of `Qualifier::Keeps` still names only a split | doc | NOTE / MINOR | insp / insp | severity; B adds the names README at about 485 |
| 9 | F8 second item, Q1, rubric | S1, rubric | `ShellNaming::became` is public with no caller and no test | contract-API | NOTE / NOTE (u) | insp / insp | none |
| 10 | deviations | N3, deviations | The PR's mutants were not run again after the last changes | test-gap | NOTE (u) / NOTE | insp / demo (three run again, all bite) | none |
| 11 | F2, last bullet | N5 | Additions to design pages may need Ev's sign-off | doc (process) | MINOR (inside F2) / NOTE | insp / insp | A: it is Ev's to see. B: the orchestrator's call |
| 12 | deviations | deviations | The PR did not run other tolerances (it says so) | test-gap | NOTE (u) / NOTE (u) | insp / insp | none |

## Unilateral, A (11)

| Id | Finding | Class | Severity | Shown |
|---|---|---|---|---|
| F1, claim 1 | A body that main refuses now shells `Ok` with a cavity that crosses itself, volume wrong | code | MINOR | demo |
| F4 row 3 | Mutant: the lineage says a parted face is held; survives | test-gap | MINOR | demo |
| F4 row 5 | Mutant: rim sources not made unique; survives | test-gap | MINOR | demo |
| F4 row 6 | Mutant: `twin_at` returns only the asked face; survives | test-gap | MINOR | demo |
| F5, Q3 | `origins_stand` passes a face whose origin is of another surface kind, and does not read planes | test-gap | MINOR | insp |
| F9 | A name may hang on key order through `twin_at` | code | NOTE | insp |
| claim 7 | Cost grows faster than linear from 32 to 64 arcs, against the filed row's sentence | doc | NOTE (u) | demo (single runs) |
| claim 5 | `edge_line` does not read through `Inner`, though its doc says "at every depth" | doc | NOTE (u) | insp |
| "Bodies that held" | `NotValid ShellWinding` where two holes meet inside: poor words | contract-API | NOTE (u) | demo |
| Q2 | `FaceOrigin`'s sorted and never-one-face rules are held by no type | contract-API | NOTE (u) | insp |
| Style, unnumbered | `cuts.rs:29` line not wrapped again | doc | NOTE (u) | insp |

## Unilateral, B (6)

| Id | Finding | Class | Severity | Shown |
|---|---|---|---|---|
| M2 `side`, S4 | Mutant: `Trace::side` unmapped; survives | test-gap | MINOR | demo as far as run |
| M2 `joinends` | Mutant: first part only in the corner search; survives | test-gap | MINOR | demo as far as run |
| claim 8 `seen`, S4 | Mutant: two opened faces that are one on the cavity; survives | test-gap | NOTE (u) | demo |
| N4 | The hosted gate has run no test job on this head | test-gap (process) | NOTE | insp |
| claim 9 | At 1e-6 a joined body refuses `DescriptionUncertified`; not known if new | code | NOTE (u) | demo |
| "Executed" | `lean 52`: volume differs from the drawing, unexplained, same on main | code, if the shell is what is off | NOTE (u) | demo |

## Counts (29 distinct findings)

| | MAJOR | MINOR | NOTE | Total |
|---|---|---|---|---|
| Bilateral, A's severities | 0 | 6 | 6 | 12 |
| Bilateral, B's severities | 0 | 4 | 8 | 12 |
| Unilateral A | 0 | 5 | 6 | 11 |
| Unilateral B | 0 | 2 | 4 | 6 |
| All of A | 0 | 11 | 12 | 23 |
| All of B | 0 | 6 | 12 | 18 |

## Tally candidates

**None (A 0, B 0).** Neither report raises a MAJOR, so there is no MAJOR to explain away. B writes "None" under MAJOR; A files nothing above MINOR.

## Judgement calls

1. **F1's severity: the only call that decides a candidate.** A grades it MINOR and adds that "whoever holds that wrong answers may not grow in number would call this MAJOR". Coded as filed. Taken as MAJOR it meets every other test (unilateral, code, demonstrated): 1 candidate, A's.
2. **F1 as unilateral.** B says that it found no wrong body. B's `lean 52` (volume off, same on main) and its one case refused on main, shelled here and not checked could be of F1's kind, but B does not say so. Does not decide one alone (F1 is MINOR). If matched, F1 is bilateral, unilateral A is 10, and call 1 gives 0 as well.
3. **F4 and M2 split by fault**, each unpinned branch being its own defect. Decides none. Unsplit (F4 with M1 as one, M2 as one): bilateral 10, unilateral A 8, unilateral B 5; candidates 0.
4. **F4 row 5 (rim sources) against B's `seen`** kept apart: both are about repeats among opened faces, but are described as different guards. Decides none. If one: bilateral 13, A 10, B 5; candidates 0.
5. **F4 row 6 (`twin_at`) against M2 `joinends`** kept apart: naming in one, the corner search in the other. Decides none. If one: bilateral 13, A 10, B 5; candidates 0.
6. **F6 with N1** matched on the same red, on main too, though the bodies and the blame differ. Decides none. If apart: bilateral 11, A 12, B 7; candidates 0.
7. **F5** kept unilateral: B says only that the oracle samples, and its N1 is the opposite complaint (too strict). Decides none. If matched: bilateral 13, A 10; candidates 0.
8. **Cost and F9** kept unilateral though B speaks to both topics: it finds the cost not quadratic, and says that `emit_shell.rs` sorts by name and not by key. It raises neither as a fault. Decides none. If both were matched: bilateral 14, A 9; candidates 0.
9. **WhichFace's advice** kept inside row 2 as a divergence. Decides none. If its own finding: unilateral A 12, one more MINOR; candidates 0.
10. **Ev's sign-off** (row 11) kept apart from the false reason (row 1), with F2's MINOR carried over. Decides none. If folded into row 1: bilateral 11, A's MINOR 10, B's NOTE 11; candidates 0.
11. **Not coded as findings**: limits of a reviewer's own run, fixture faults, and B's STEP read-back refusals (`ArcsUnjoined`), which it calls the documented limit. Decides none. If the last were coded: unilateral B 7; candidates 0.
12. **PR-admitted gaps** (rows 3, 10, 12) are coded as findings. Decides none. If dropped: bilateral 9; candidates 0.
