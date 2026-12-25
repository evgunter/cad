# Blind coding of reports A and B

Read: A.md, B.md, and rule 6 of the protocol. Nothing else.
DEM = demonstrated by execution, INSP = by inspection, "-" = not raised. "claim n" = raised only in the claims section.

## 1. Findings, one row per underlying defect

| # | Defect | Coding | Severity A / B | Class | Evidence A / B |
|---|---|---|---|---|---|
| 1 | Curve-pair table reads a T contact as a crossing once edges pass about 1 m: `run_on_curve` decides a bare sine against a length band. Includes the unqualified "table -> 0" and the fuzz stopping at 1 m | BILATERAL | MAJOR-1, S1 / M1 MINOR, S2. **DIVERGENT** | code (with doc-claim and test-gap parts) | DEM, cause DEM by removing the gate / DEM, cause INSP |
| 2 | No test pins the far (stop) end of an edge in `crossing_run` | BILATERAL | MAJOR-2 / M2 MINOR. **DIVERGENT** | test-gap | DEM / DEM (surviving mutant, each) |
| 3 | `EdgesBeside` can be dropped unseen, or is caught only by a random draw | BILATERAL | MAJOR-2 / M4 MINOR. **DIVERGENT** | test-gap | DEM / DEM |
| 4 | Deciding a crossing with a reading still held turns nothing red | BILATERAL | MAJOR-2 / M3 MINOR. **DIVERGENT** | test-gap | DEM / DEM |
| 5 | `run_on_curve`'s two-point "greatest" reading is unpinned and nearly idle for two lines (A: least for greatest, end alone; B: max to min) | BILATERAL | MAJOR-2, N2 / N2 NOTE. **DIVERGENT** | test-gap | DEM / DEM |
| 6 | Table lets a crossing stand when an end is in the band or undecided: "not joined" covers undecided, and `Interval` flips Apart/Cross by order | BILATERAL | N1 NOTE, and the cause in MINOR-1 / N1 NOTE. Divergent in part | code | DEM / DEM |
| 7 | The new fuzz row is red at random on a correct tree | UNILATERAL A | MINOR-1 / - | test-gap | DEM / - |
| 8 | "The chain leaves nothing undecided" with no distance in the band is false (mouths at 60 to 90 degrees) | UNILATERAL A | MINOR-2 / - | doc-claim | DEM / - |
| 9 | `in_the_gap`'s unexplained `1.5 * K * eps` hides row 8 | UNILATERAL A | MINOR-2, S2 / - | test-gap | INSP / - |
| 10 | The PR does not disclose that the curve pair departs from C5's end rule | UNILATERAL A | N1 NOTE / - (B: no deviation found) | doc-claim | INSP / - |
| 11 | "The rounding is charged" is wrong: nothing is charged at `f64` | BILATERAL | claim 4 / N2 NOTE | doc-claim | INSP / INSP |
| 12 | "Divides by no sine" is wrong in letter: `nearest_to_line` divides by the squared sine, and the sweep table omits it | UNILATERAL B | - / N2 NOTE | doc-claim | - / INSP |
| 13 | One fuzz line (1e-12, 900 m) can catch only one of its three wrongs, its slack being 1.6 eps | UNILATERAL B | - / N3 NOTE | test-gap | - / INSP |
| 14 | PR body's "the table's 16 are now that end's" does not hold in general | UNILATERAL B | - / N1 NOTE | doc-claim | - / DEM |
| 15 | `EndRunRead::Plane` has no row in the predicate dimension audit | UNILATERAL B | - (S1 cites the audit, not the missing row) / M1 MINOR | doc-claim | - / INSP |
| 16 | The conic arm of the same gate has the same bare-sine shape | BILATERAL | S1 / S2 | code | INSP / INSP |
| 17 | Chain and table hold one line-offset reading in two homes | BILATERAL | S4 / S1 | structure-style | INSP / INSP |
| 18 | `off_axis` / `square` re-spell a helper found in several other places | UNILATERAL B | - / S1 | structure-style | - / INSP |
| 19 | `crossing_run`'s doc is about as long as its body | BILATERAL | S5 / S8 | structure-style | INSP / INSP |
| 20 | The rounding share is stated differently in the doc and the PR body | UNILATERAL B | - / S8 | doc-claim | - / INSP |
| 21 | `Err(held)` is non-empty only by an unwritten argument | BILATERAL | S8 / S10 | structure-style | INSP / INSP |
| 22 | `EndRunRead::Plane`'s doc still says "span a plane" | UNILATERAL A | S3 / - | doc-claim | INSP / - |
| 23 | `docs/K-REPORT.md:3389` cites the deleted `enclosure_reading` | UNILATERAL A | S6 / - | doc-claim | INSP / - |
| 24 | Up to six near-identical escalations of one pair reach the user | UNILATERAL A | S7 / - | structure-style | INSP / - |
| 25 | The sweep's pattern could not see a quotient or a bare sine | UNILATERAL B | - / S2 | structure-style | - / INSP |
| 26 | K-REPORT and the k-lint provenance test rest on the old `EdgesSpan` quantity | UNILATERAL B | - / S3 | doc-claim | - / INSP |
| 27 | `a_crossing_is_where_the_reading_placed_it` lost its discriminating assertion | UNILATERAL B | - / S4 | test-gap | - / INSP |
| 28 | `shared_end` stands beside `shares_an_end`; the "one test of it" list omits it | UNILATERAL B | - / S5 | structure-style | - / INSP |
| 29 | `boolean/mod.rs:1050` words `EdgesGap` by its old meaning | UNILATERAL B | - / S6 | doc-claim | - / INSP |
| 30 | `near_tangent_census_classify.py` still models `ee_span` as four reaches | UNILATERAL B | - / S7 | structure-style | - / INSP |
| 31 | `run_on_curve`'s doc says "within the zero" where the code refuses in the band too | UNILATERAL B | - / S9 | doc-claim | - / INSP |

31 rows: 11 bilateral, 7 unilateral A, 13 unilateral B.

## 2. Headline

**Every MAJOR is bilateral.** Both reports found the long-edge T contact read as a crossing (row 1) and the unpinned parts of `crossing_run` and `run_on_curve` (rows 2 to 5), and both demonstrated them. The divergence is in severity: A gave MAJOR to all five; B gave MINOR to rows 1 to 4 and NOTE to row 5. The other bilateral rows are 6, 11, 16, 17, 19 and 21.

Unilateral, by the raiser's severity:

- **MAJOR:** A 0, B 0.
- **MINOR:** A 3 rows (7 the flaky fuzz row, DEM; 8 the false "nothing undecided" sentence, DEM; 9 the 1.5 tolerance). B 1 row (15 the missing audit row, a part of its M1).
- **NOTE:** A 1 (row 10). B 3 (rows 12, 13, 14).
- **Style:** A 3 (rows 22, 23, 24). B 9 (rows 18, 20, 25 to 31).

## 3. Tally, rule 6 (a) to (e)

B raised no MAJOR, so it has no candidate. A's two MAJORs, by part:

| Candidate | (a) unilateral and MAJOR | (b) class | (c) dedup | (d) executed | (e) fair pair | Counts |
|---|---|---|---|---|---|---|
| A MAJOR-1, gate (row 1) | FAIL, B M1 | pass | own row | pass | pass | no |
| A MAJOR-1, "0" claims and the 1 m draw range | FAIL, B M1 | claims fail, range passes | same as row 1 | pass | pass | no |
| A MAJOR-2, stop end (row 2) | FAIL, B M2 | pass | own row | surviving mutant | pass | no |
| A MAJOR-2, `EdgesBeside` (row 3) | FAIL, B M4 | pass | own row | surviving mutant | pass | no |
| A MAJOR-2, reading held (row 4) | FAIL, B M3 | pass | own row | surviving mutant | pass | no |
| A MAJOR-2, least for greatest (row 5) | FAIL, B N2 | pass | own row | surviving mutant | pass | no |
| A MAJOR-2, end alone (row 5) | FAIL once merged, B N2 | pass | same as least for greatest | surviving mutant | pass | no |

**Tally: A 0, B 0.**

Close calls:

- **"Read the end alone"** is the only close call on the tally. B did not run that mutant. B did run max to min on the same expression, and wrote that the end's reading adds nothing beside the hit. A's N2 gives one cause for both survivors. I therefore merged them. Split off, it would be unilateral, MAJOR and test-gap, and would turn on (d): A shows it green and never red, and calls the reading nearly always "yes", which suggests a near-equivalent mutant and not a wrong value.
- **(d) on surviving mutants.** Rule 6 says "a surviving mutant gone red". Neither report shows a new test that turns one red. Read strictly, (d) fails for rows 2 to 5. That changes nothing, as (a) fails already.
- **Row 7 against row 6.** The table behaviour under A's flaky row is B's N1. That the test is red at random is A's alone, so I split them. It is MINOR, so it cannot enter the tally.
- **Row 15.** A's S1 names the audit but not the missing row. **Row 17** joins two differently worded points. **Rows 23 and 26** are both stale K-REPORT text, at different places and about different names, so I kept them apart. None is MAJOR.
- **(e).** Neither report shows an interruption or truncation. B reports one `ps` listing that showed another lane's command line, and says it opened nothing. Rule 6 also refers to item 4, which I was not given to read, so I did not check that part. With no candidate passing (a), it does not affect the count.

## 4. The reports

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| MAJOR | 2 | 0 |
| MINOR | 2 | 4 |
| NOTE | 2 | 3 |
| Style | 8 | 10 |
| Executed | Yes: pair and body probes, seven mutants and a gate-removed variant, 63 runs of the fuzz row | Yes: pair and body probes, eleven mutants, the `census::` baseline |

Counts are as each report numbers them, before dedup.
