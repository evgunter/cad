# Blind coding, PR 12164

Coding conventions used:
- Severities are each review's own. A finding is a numbered item (MINOR / NOTE). Neither review raises a MAJOR.
- `protocol.md` does not say style answers are findings, so style items are not coded. Unnumbered "held up" remarks are not coded either. Where one of these overlaps the other review's numbered finding, the row says so (F10, F11).
- `protocol.md` names BILATERAL / UNILATERAL coding but keeps its detailed criteria in another file, which was not read. "both" and "A only / B only" are used in their plain sense.
- A's NOTE 7 and B's NOTE 5 are lists of stale text that overlap in part. They are split into the shared part (F7) and each review's remainder (F8, F12).
- "Demonstrated" means the defect itself was shown by a run, as the review reports it.

## Findings table

| id | finding | severity in A | severity in B | class | demonstrated |
|---|---|---|---|---|---|
| F1 | Check 3's loop (`validate.rs` ~10313-10333) reports the same `{face, vertex}` finding twice where a face's boundary meets a vertex twice, which seams make ordinary on curved faces. | MINOR (2) | MINOR (1) | both | A yes, B yes |
| F2 | `at_its_place` (`pcurve_cache.rs` ~14196-14213, ~14350-14363) drops a miss after it is logged, outside the reader door, so an escalation or a false `Positive` stays on the record of a point the walk reads on. | MINOR (1) | MINOR (2) | both | A yes (point read and whole solid), B yes (point read only) |
| F3 | An image running past a closed wall's seam is clamped, not wrapped (`pcurve_cache.rs:14205-14209`), so that corner always misses at its place and pays for the walk. | MINOR (3) | — | A only | A yes (the miss; its cause is "likely") |
| F4 | A sweep test (`review_blend1_r1_probes.rs:186`) filters finding names by `contains("Planar")`, so the renamed corner findings silently drop out of its assertions. | MINOR (4) | — | A only | no (inspection) |
| F5 | The "every kind of surface" row (`tier3_tests.rs:5090`) covers four analytic kinds; spheroid, elliptic cylinder and spindle are absent. | NOTE (5) | — | A only | no (its runs on two absent kinds found right verdicts) |
| F6 | The README's "within ε" (`crates/topo/README.md:1160`) is unqualified, but at 1.37e-12 and radius 400 m a corner 1.8 ε off a cylinder or sphere reads on. | NOTE (6) | — | A only | A yes |
| F7 | Stale "flat face" / "plane face" text remains at `pcurve_cache.rs:14168`, in `validate.rs` (A: line 5868; B: the doc of `incidence_read`, taken as the same place) and at `step-import/src/build.rs` ~4167-4171. | NOTE (7, part) | NOTE (5, part) | both | no (text) |
| F8 | `rest_facts.rs:361` still says a spline read holds no residual; it now can. | NOTE (7, part) | — | A only | no (text) |
| F9 | A cone is read as both halves, so a corner on the wrong half reads on (stated as not new). | NOTE (8) | — | A only | A yes ("by inspection and run") |
| F10 | The body's claim of one place where more can be accepted than before is wrong: `within_by_facts` has one caller, planes only, and no production reader uses a curved face's kept distance. | — (same fact stated, unnumbered and unrated) | MINOR (3) | B only | no (inspection) |
| F11 | No row holds `place_of_corner` (`validate.rs` ~9976-9999): with its ends swapped, or no place, the selected rows stay green. | — (same gap stated as a style answer, with its own no-place run) | MINOR (4) | B only | B yes |
| F12 | Open rows under six `work/` programs keep the old finding names, while four others were renamed. | — | NOTE (5, part) | B only | no (text) |
| F13 | Two import tests (`freecad.rs:303`, `wild.rs:363`) accept `CornerOnFaceEscalated` as declining, so a curved corner lost to the new check would pass there. | — | NOTE (6) | B only | no (inspection) |

Confirmations: no numbered NOTE in either review only confirms a claim, so the count is 0 in each. Confirmations sit in the unnumbered "held up" / "could not break" sections. Both reviews confirm that the place's distance is a true upper bound, that no valid solid was lost, and that `approx_faced_body` is a repair.

## Contradictions

No finding of one review is denied by the other. There is one apparent conflict between measurements:

- **A point 1.8 ε off a cylinder or sphere of radius 400 m.**
  - A (NOTE 6): "At 1.37e-12 and radius 400 m, a corner 1.8 ε off a cylinder or sphere reads on".
  - B ("Analytic distances"): for points at 0, 0.9, 1.8, 5 and 40 ε on "cylinders and spheres of radius 20 ε to 400 m", "All read on, on, undecided, undecided, off".
  - B does not state the tolerance of that sweep. If it included 1.37e-12 at 400 m the two conflict; if not, both can be true.

Differences that are not contradictions:
- F2: A shows it on a whole solid; B says "not met on a body I built".
- Misses at the place: A finds one of 8 on a seamed barrel; B says all 999 spline reads per tolerance settled, in other suites.
- Mutant "curved faces skipped": A names the drum row and the bowed-wall row as red; B names the drum row and `m3_the_plain_names_…`. These may or may not be the same row.

## Ratings

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES (subject to the maintainer's answer to the body's question) | APPROVE-WITH-FIXES (that question not judged) |
| Idiom / structure | 4 | 4 |
| Test quality | 4 | 4 |
| Honesty of docs and comments | 4 | 4 |

## Counts

By table row (13 distinct findings):

| severity | both | A only | B only | total |
|---|---|---|---|---|
| MAJOR | 0 | 0 | 0 | 0 |
| MINOR | 2 (F1, F2) | 2 (F3, F4) | 2 (F10, F11) | 6 |
| NOTE | 1 (F7) | 4 (F5, F6, F8, F9) | 2 (F12, F13) | 7 |
| total | 3 | 6 | 4 | 13 |

- As numbered by the reviews: A has 4 MINOR and 4 NOTE; B has 4 MINOR and 2 NOTE.
- Demonstrated by a run: A 5 of its 9 rows (F1, F2, F3, F6, F9), or 5 of 8 as numbered; B 3 of its 7 rows (F1, F2, F11), or 3 of 6 as numbered.
- Demonstrated MINORs: A 3 of 4 (one A only: F3); B 3 of 4 (one B only: F11).
- Severity disagreements on shared findings: none.
- **Sensitivity.** F10 and F11 are "B only" by the coding rule alone, since A states both without a number or severity. If those statements counted as findings, MINOR would read 4 both / 2 A only / 0 B only.
