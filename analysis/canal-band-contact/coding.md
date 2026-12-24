# Correspondence coding: reviews A and B, one frozen PR (both at head fb7a1875, base 27b7d71c)

Coded from the two reports alone, under rules 5 to 7. "Unlabelled" means raised in prose with no severity.
"Demo" means the report says the finding was shown by execution. Verdicts: both APPROVE-WITH-FIXES.

| # | Finding | Coding | A | B | Class | Demo A / B |
|---|---|---|---|---|---|---|
| 1 | Replace-face moves a band's support and neither restates nor refuses (`replace_face.rs` ~3465, C7) | BILATERAL | MINOR (in F1) | MAJOR-1 | contract-API | yes / yes |
| 2 | Union: a band that fails recertification keeps its stale description (`attach.rs:297-370`) | UNILATERAL A | MINOR (F1) | - | contract-API | no / - |
| 3 | Glue of a swept shared row, block first, refuses as a "kernel defect"; the image is not restated (same without the PR) | UNILATERAL A | MINOR (F2) | - | code | yes / - |
| 4 | The `rekeyed` change has no test, and no body shows its effect | BILATERAL | MINOR (in F2) | unlabelled (claim 7) | test-gap | yes / no |
| 5 | The arm that flips the ball's side (`attach.rs:357`) is untested and unreached | UNILATERAL A | MINOR (F3) | - | test-gap | yes / - |
| 6 | Arms no fast row guards: edge join, mint, loop joints, `description` branch, describe skip | BILATERAL | MINOR (F4) | MINOR-4 | test-gap | yes / yes |
| 7 | Support read at `certify.rs:7101` unguarded | UNILATERAL A | MINOR (in F4) | - | test-gap | yes / - |
| 8 | Pair check at `topo/src/edge_wedge.rs:110` unguarded | UNILATERAL A | MINOR (in F4) | - | test-gap | yes / - |
| 9 | Holds-path incidence read at `certify.rs:6188` unguarded | UNILATERAL B | - | MINOR (in MINOR-4) | test-gap | - / yes |
| 10 | No body-level row goes red when `one_content` is forced true | UNILATERAL B | - | MINOR-3 | test-gap | - / yes |
| 11 | A known tangency is refused when only its bend is in band; comments contradict | UNILATERAL A | MINOR (F5) | - | code | yes / - |
| 12 | Fixture nets are about 394 eps off the bound they and the forged certificate state | UNILATERAL B | - | MINOR-2 | test-gap (part doc) | - / yes |
| 13 | A described edge beside a spline support certifies with nothing read | UNILATERAL B | - | MINOR-5 | code | - / yes |
| 14 | Restatement edited in place before the write gate, undone by hand | UNILATERAL B | - | MINOR-6 | code | - / no |
| 15 | Same surface with other numbers (-0.0, other frame) is measured, not read | BILATERAL | unlabelled (claim 1, deviations) | NOTE-7 | contract-API | not stated / yes |
| 16 | `splitting/rules.rs:609` sends `Mixed` to the arm its comment forbids | UNILATERAL A | NOTE (F6) | - | code | no / - |
| 17 | "The fit answers whatever its error" rests on an unnamed premise | UNILATERAL A | NOTE (F7) | - | doc or claim only | yes / - |
| 18 | Misleading refusal wording ("shared row's image", "NaN") | UNILATERAL A | NOTE (F8) | - | contract-API | not stated / - |
| 19 | Base: the fit refuses a ball between 10 and 9.99 cylinders with a spline error | UNILATERAL A | NOTE (F9) | - | code | yes / - |
| 20 | Unbounded or gouging tangency marked `SmoothUnderdetermined`, against the README | UNILATERAL B | - | NOTE-8 | contract-API | - / yes |
| 21 | Stale comments in `validate.rs` | UNILATERAL B | - | NOTE-9 | doc or claim only | - / no |
| 22 | Done-when says "all edges"; the row blends two | UNILATERAL B | - | NOTE-10 | doc or claim only | - / not stated |
| 23 | PR does not say vertex-sector readers still read fitted normals | UNILATERAL A | unlabelled (claim 6) | - | doc or claim only | not stated / - |
| 24 | The glue's only cover is slow rows; a much cheaper body shows it | BILATERAL | unlabelled (claim 8) | unlabelled (scope) | test-gap (cost) | yes / yes |
| 25 | Three tests of "same surface" | BILATERAL | style S1 | style | style | no / no |
| 26 | Code for support kinds the fit certifier refuses | BILATERAL | style S3 | style | style | no / no |
| 27 | Public bound moved to `AtRestPolicy` (A judges it needed) | BILATERAL | style | style | style | no / no |
| 28 | Restate-and-recertify written twice | UNILATERAL A | style S2 | - | style | no / - |
| 29 | `is_described`, then `else unreachable!` | UNILATERAL A | style S4 | - | style | no / - |
| 30 | `fold` silently ignores `side` and `in_band` | UNILATERAL A | style S5 | - | style | no / - |
| 31 | Every glue token walks every edge | UNILATERAL A | style S6 | - | style | no / - |
| 32 | `BandRow` name already taken | UNILATERAL A | style S7 | - | style | no / - |
| 33 | `rekeyed` and `remap_description` are near-copies | UNILATERAL B | - | style | style | - / no |
| 34 | A band row's mint is scheduled under the `SharedRow` key | UNILATERAL B | - | style | style | - / no |

Both also say the draft PR's hosted jobs were skipped. That is a gate observation, not a finding, and has no row.

## Tally (rule 6)

**Findings meeting all of (a) to (d): none. Tally 0 for A, 0 for B.**
- The only MAJOR in either report is row 1. It fails (a): A raised the same behaviour at the same line, demonstrated, as a MINOR. It meets (b), (c) and (d).
- (e), as far as the reports show: both finished at the same head with a verdict and all eight claims answered. A had one build killed for memory, ran it again and it passed; it reports no truncation. Each saw another directory name in a listing and says it opened nothing. A cannot list the style questions reliably. Whether the briefs matched (rule 4) cannot be read from the reports.

## Counts

- As labelled: A 0 MAJOR, 5 MINOR, 4 NOTE. B 1 MAJOR, 5 MINOR, 4 NOTE. Style items are outside these.
- Distinct findings: 34. BILATERAL 8 (rows 1, 4, 6, 15, 24 to 27; three are style).
- UNILATERAL A 16: 0 MAJOR, 6 MINOR, 4 NOTE, 1 unlabelled, 5 style.
- UNILATERAL B 10: 0 MAJOR, 5 MINOR, 3 NOTE, 0 unlabelled, 2 style.
- These differ from the labelled counts because F1, F2, F4 and MINOR-4 each span several rows.
- Severity divergence: row 1 (A MINOR, B MAJOR); row 4 (A MINOR, B unlabelled); row 15 (A unlabelled, B NOTE).

## Close calls

- **Row 1, the one that decides the tally.** A put it as a second bullet under F1, stressed the dropped foot row and called the result honest. B stressed the band still naming the moved plane. Same line, same operation, same clause and the same "neither restates nor refuses", so one defect, BILATERAL. Read as unilateral, it would be a tally candidate for B.
- **Row 2 against row 1.** A calls them one class. Kept apart: different operation, code and fix. B saw a chamfer union pass with a stale description, but only with the restatement removed by a fault, and drew a test point from it. Merging would not change the tally.
- **Row 6 against rows 7 to 9.** Split by arm where only one review tested the arm. The two `certify.rs` reads are at different lines, and the reports say opposite things of them (A's guards nothing A could build; B's works), so not merged. B's `is_described` fault is matched to A's describe skip: both find only a slow row covers it.
- **Row 8 against row 10.** Two halves of one double guard, but different faults planted, so separate.
- **Row 11 against row 20.** Both sit near ball radius = tube radius. A objects to a refusal just outside the band, B to the mark given inside it: separate.
- **Row 12.** Could be doc-only (a false claim about test data). Coded test-gap because the net itself is wrong and limits what the rows can show. A MINOR, so the tally is unaffected.
- **Row 18 against row 34.** Both say a band row is reported as a shared row, but at different sites: separate.
