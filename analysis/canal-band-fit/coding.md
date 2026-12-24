# Correspondence coding: reviews A and B of one frozen PR

Read: A.md, B.md, and rules 5 to 7 of the protocol. Nothing was re-run: "demo" is what each report says that it executed.
Both verdicts: NOT-MERGEABLE-AS-IS. `A1` is A's finding 1. "(in B2)" means raised inside that finding, with no label of its own.

## Labelled findings (one row per underlying defect)

| # | Finding | Coding | A | B | Class | Demo A | Demo B |
|---|---|---|---|---|---|---|---|
| 1 | A fit that turns back at a triple knot certifies: `one_way` lets each cell choose its sign | BILATERAL | MAJOR (A1) | MAJOR (B1) | code | yes | yes |
| 2 | The fit door ends on a poor first round (16 seeds) and does not refine, so good bands are refused with `NonPositiveWeight` | **UNILATERAL A** | MAJOR (A2) | - | code | yes | - |
| 3 | Sound chamfers refuse `SpineUnfound`: the second solve of `spine_of_feet` leaves out `t`'s own derivative; the message is false | BILATERAL, severity diverges | MINOR (A3) | MAJOR (B2) | code | yes (cause in a replica only) | yes (with trial repair) |
| 4 | More terms of the certificate can be removed with all rows green than the PR says | BILATERAL | MINOR (A4) | MINOR (B4) | test-gap, and a false PR claim | yes | yes |
| 5 | The cover and tilt terms, said to stop no bad fit, each stop one; no row holds them | BILATERAL | MINOR (A5) | MINOR (B5) | test-gap, and a false comment | yes | yes |
| 6 | Three messages call a blend a "fitted offset" (`validate.rs:5464`, `:5470`, `offset.rs:316`) | BILATERAL | MINOR (A6) | MINOR (B3) | code (message text) | no | no |
| 7 | At rest, `SpineUnfound`/`NotABand` abort as malformed, on the premise that no stored band raises them | BILATERAL (close) | MINOR (A7, first half) | (in B2, and a style item) | code / contract-API | no | no |
| 8 | The fit door refuses with a stored band's words, for example `Branch` for a witness off the stretch | BILATERAL | MINOR (A7, second half) | MINOR (B6) | contract-API (message) | yes | yes |
| 9 | An open stretch that nearly closes refuses `Turn`, and the words do not say why | BILATERAL (close) | NOTE (A9) | MINOR (in B6, first example) | contract-API (message) | yes | yes |
| 10 | The PR conflicts with main in two files | BILATERAL | NOTE (A8) | NOTE (B10) | process | yes (merge-tree) | yes (merge-tree) |
| 11 | `cell` answers `Cover` for any `NaN`, so a wrong weight is misnamed | UNILATERAL B | - | NOTE (B7) | code (diagnosis) | - | yes |
| 12 | `StretchEnd::At(start)` on a closed spine marches the loop as open; the chamfer certifies and the ball refuses | UNILATERAL B | - | NOTE (B8) | code / contract-API | - | yes (crease not measured) |
| 13 | `fit_to` returns `Unproved` once the bound is met, without a finer round | UNILATERAL B (close) | - | NOTE (B9) | code | - | not marked; "likely harmless" |

## Raised without a severity label

| # | Point | Coding | Class |
|---|---|---|---|
| 14 | No gate has run on the head; `merge ref` failed; `sweep`'s tests were not run | BILATERAL | process |
| 15 | The missing copy-out test should be named in a later unit | UNILATERAL A | test-gap |
| 16 | The new periodic unit row compares two callers of one solver, so a change to both passes | UNILATERAL A | test-gap (inspection) |
| 17 | The `nextest.toml` comment gives costs for seven of nine slow rows | UNILATERAL A | doc |
| 18 | A true witness exactly at a near-touch refuses once the gap is 1e-6 or less (reported as behaviour, not as a defect) | UNILATERAL A | code |
| 19 | Folded chamfers certify once #3 is repaired, so the validity unit is a hard prerequisite | UNILATERAL B | scope |

## Style

| # | Point | Coding |
|---|---|---|
| S1 | Names that say Offset and now serve both; no row files the rename | BILATERAL |
| S2 | Near-copies of one Newton solve in `spine.rs` | BILATERAL |
| S3 | `ball_section` takes nine arguments | BILATERAL |
| S4 | Repeated `let ... else { panic! }` in tests wants a helper | BILATERAL |
| S5 | Size: both looked, and neither would cut | BILATERAL (no defect) |
| S6 | `fit_blend_spec` is public twice | UNILATERAL A |
| S7 | `offset_of` ends in `unreachable!` | UNILATERAL A |
| S8 | `BlendFitError` carries fields that its messages discard | UNILATERAL A |
| S9 | One error type serves the fit door and the stored band | UNILATERAL B (close to #7 and #8) |

Both also list "an invariant held only by a comment" (`certificate.rs:688`) as style. It is #1, and is not counted again.

## TALLY (rule 6)

**One finding meets (a) to (d): #2, from A.** (a) B never raises it, and A labels it MAJOR. (b) It is code. (c) It is one defect, however many cases. (d) A ran the refusals, and changing only the seed count made them fit.
B has none: both of its MAJORs were also raised by A.
**(e)** Both reports are complete, and neither tells of an outage, a kill or a lost session. Each says that it saw a trace of another lane and read nothing of it. Whether the pair meets rule 4 cannot be seen from the reports.

## Counts

- As labelled: A has 2 MAJOR, 5 MINOR, 2 NOTE. B has 2 MAJOR, 4 MINOR, 4 NOTE.
- Labelled findings after dedup: 13, of which 9 bilateral and 4 unilateral.
- Unilateral A: 1 MAJOR, 0 MINOR, 0 NOTE. Unilateral B: 0 MAJOR, 0 MINOR, 3 NOTE.
- Unlabelled: 1 bilateral, 4 A, 1 B. Style: 5 bilateral, 3 A, 1 B.

## Close calls

- **#2 against #3 (decides the tally).** Both are good bands refused by the fit door, and A says that a poor round may also find no spine. They are two defects: A2's cases are fillets that fit with more seeds, while A3's chamfer refuses at every seed count and has its cause in the solve. B's repair is to that solve, which the chamfer uses.
- **#2 against #13 (decides the tally).** Both say that `fit_to` stops where a finer round might succeed. B9 is the exit after the bound is met, returning `Unproved`; A2 is an error from building a coarse round, returning `Structure`. B names no good band lost, says "likely harmless", and reports that every ball it tried certified. If they were held to be one defect, #2 would be bilateral and the tally zero.
- **#3's severity.** A saw shallow angles (20° and 10°); B also saw refusals at 90°. That reach may explain MINOR against MAJOR. It is bilateral, so it is out of the tally either way.
- **#7.** B states the at-rest class only as part of the false message in B2, and names the `validate.rs` arm under style. Rule 6 counts any mention. If it were unilateral it would be an A MINOR, shown by inspection.
- **#9.** B uses it as an example of #8, and A gives it a row of its own. Folding it into #8 would leave 12 findings, 8 of them bilateral.
- **#4 and #5** are kept apart: one is terms that the PR did not list, the other is the two that it did. The lists in #4 overlap only in part (slip, edge swing and `q` are clearly in both).
