# Blind coding of reviews A and B, PR 10036 at 000d9b5ae3

**Headline.** Both say APPROVE-WITH-FIXES and find no false crease or smooth class, and they share 11 defects, none MAJOR to either (4 are MINOR to B, 3 to A, 1 to both); B alone found the one MAJOR (a false `Mixed` that depends on which wall is read first, demonstrated) plus 2 MINOR, 1 NOTE and 3 style items, and A alone found no MAJOR but 6 MINOR (mostly rows that can't fail and body claims that go too far), 2 NOTE and 8 style items.

X = demonstrated by execution, I = by inspection. "claim n" = raised only in a claim's answer. Style items carry no severity.

| # | Defect | A | B | Class | A/B | Status |
|---|---|---|---|---|---|---|
| 1 | No test fails when `FaceJet::normals_about` stops projecting an analytic normal | MINOR 4 (part) | m2 MINOR | test-gap | X/X | BILATERAL, same severity |
| 2 | "By type" too strong: any stored `PcurveCache` is taken as this edge's image | NOTE 7, Q5 | m4 MINOR | contract-API | I/X | BILATERAL, B higher |
| 3 | Turn bound (`covers`) uses the stored normals' sign, not the stations' | NOTE 10: thinks it sound, unsure | m1 MINOR: can prove the opposite sign | code | I/X | BILATERAL, verdicts diverge |
| 4 | `nearer`'s comment claims the two records differ and the leaf is refused | NOTE 11, Q2: not forced, no case built | m3 MINOR: case built | doc-or-claim | I/X | BILATERAL, B higher |
| 5 | Shared row's certificate takes the whole-edge reader without the stations | NOTE 9 | N1 NOTE | doc-or-claim | I/X | BILATERAL, same severity |
| 6 | Slide plus copy offset is about 2 ε, not under ε | NOTE 8 | N2 NOTE | doc-or-claim | I/I | BILATERAL, same severity |
| 7 | The body's trace can't bear on the new angle or the whole-edge reader | NOTE 12 | claim 12 | doc-or-claim | I/I | BILATERAL |
| 8 | "True lean beside a ripple" row leans 1e6 ε, so it doesn't hold the bar | MINOR 4 (part) | claim 11 | test-gap | I/I | BILATERAL, A higher |
| 9 | A junction whose nets differ (old `OneWall::Nets`) is not shown to loft | MINOR 2: would now fail the loft | claim 8: no counterexample, case not exercised | code | I/I | BILATERAL, A higher (unsure) |
| 10 | `cuts_along` / `stretches` / `pairings` too hard to verify by reading | Q7 | S3 | code (structure) | I/I | BILATERAL, style |
| 11 | Unwrapped prose line, `certify.rs:6838` (B adds one in `edge_nurbs.rs`) | Q2 | S5 | doc-or-claim | I/I | BILATERAL, style |
| 12 | **Class depends on which wall is `plus`: `Touching` one way, false `Mixed` the other** (with it: the either-way-round row pins one offset sign only) | not raised | **M1 MAJOR** | code | -/X | UNILATERAL B |
| 13 | "Refused" cases raise no finding at rest (`WedgeRung::Span` is `Unmarked`) | not raised | m5 MINOR | doc-or-claim | -/I, plus one run | UNILATERAL B |
| 14 | Stale text: `predicate-dimension-audit.md:469-470`, `row_contact.rs:14` | not raised (see 24) | m6 MINOR | doc-or-claim | -/I | UNILATERAL B |
| 15 | A spline face with no iso-row image keeps its own normal, against C7 | not raised | N3 NOTE | doc-or-claim | -/I | UNILATERAL B |
| 16 | Two types named `WallRow` in one crate | not raised | S1 | code (naming) | -/I | UNILATERAL B, style |
| 17 | "The wall that holds the edge" written twice, no test compares them | not raised | S2 | code (structure) | -/I | UNILATERAL B, style |
| 18 | `PAIRINGS` = 64 has no reason given | not raised | S4 | doc-or-claim | -/I | UNILATERAL B, style |
| 19 | "Other knots, other weights" false along a spline edge: `certify` refuses first | MINOR 1 | not raised | doc-or-claim | X/- | UNILATERAL A |
| 20 | Unlisted refusal: a knot span 2 to 9 bands long at the edge's end | MINOR 3 | not raised | doc-or-claim | X/- | UNILATERAL A |
| 21 | Copy rows can't see the weight term in `leaves` or `transposed` in `flips` | MINOR 4 (part), Q3 | not raised | test-gap | X/- | UNILATERAL A |
| 22 | Four more station-side mutants live (`held`'s second derivative, `sliver_at`, `row_transversality`, `classify_seam`) | MINOR 4 (part) | not raised | test-gap | X/- | UNILATERAL A |
| 23 | `a_class_read_along_a_row_holds_at_its_points` gives both walls one `Row` | MINOR 4 (part), Q3 | not raised | test-gap | I/- | UNILATERAL A |
| 24 | Stale text: `degree1_loft_slabs.rs:752`, `loft.rs:293` | Q4 | not raised (see 14) | doc-or-claim | I/- | UNILATERAL A, style |
| 25 | `contact_row_span` is one refusal for three causes, the cap among them | MINOR 5, Q1/Q4 | not raised | contract-API | I/- | UNILATERAL A |
| 26 | Planted-row tests assert `is_err()` only, no finding named | NOTE 6, Q3 | not raised | test-gap | I/- | UNILATERAL A |
| 27 | Tracker row on the bound names `covers` only; `ssi::row_crossing` has the same mix | NOTE 10 (part) | not raised | doc-or-claim | I/- | UNILATERAL A |
| 28 | `CONTACT_TOUCH` returned for an empty cover | Q1/Q4 | not raised | contract-API | I/- | UNILATERAL A, style |
| 29 | `skin.rs:2215` "bit for bit" is checked by nothing now `one_row` is gone | Q2 | not raised | doc-or-claim | I/- | UNILATERAL A, style |
| 30 | `certify.rs:6838` says "arc rim's" rows only | Q2 | not raised | doc-or-claim | I/- | UNILATERAL A, style |
| 31 | The 9,360-test trace has no register and no file in the tree | Q6 | not raised | doc-or-claim | I/- | UNILATERAL A, style |
| 32 | `a_moving_edges_walls_need_no_common_knots` reads uncertified images (disclosed) | Q6 | not raised | test-gap | I/- | UNILATERAL A, style |
| 33 | `settle_open`: an open pairing with no decided neighbour stands by itself | Q7 | not raised | code | I/- | UNILATERAL A, style |
| 34 | `FaceJet::Row` built in three places | Q1 | not raised | code (structure) | I/- | UNILATERAL A, style |

## Counts

| | Total | MAJOR | MINOR | NOTE | claim answer only | style |
|---|---|---|---|---|---|---|
| Bilateral, at A's severity | 11 | 0 | 3 | 6 | 0 | 2 |
| Bilateral, at B's severity | 11 | 0 | 4 | 2 | 3 | 2 |
| Unilateral A | 16 | 0 | 6 | 2 | 0 | 8 |
| Unilateral B | 7 | 1 | 2 | 1 | 0 | 3 |

## Tally candidates

- **One: B's M1** (row 12). Unilateral, MAJOR, class code, by a red row (`a_class_does_not_depend_on_which_wall_is_read_first`) and about two thirds of 3,000 drawn pairs. A has none: it raised no MAJOR.

## Pairings I was unsure of

- **12 against 4.** Both sit in `nearer`. A's NOTE 11 is about a box and its witness choosing differently, which is B's m3. A never says that the class can change with the walls' order; its answer on stretches is that none was read on a wrong piece. So 12 stays unilateral. B says itself that its reach is small (spans under about 2 ε).
- **9.** A predicts a failure; B reports no counterexample and says its lofts never reach the case. I paired them because B's claim answer names the same gap. Read strictly it is unilateral A, MINOR, by inspection. No effect on the tally.
- **14 and 24.** Both are prose left behind by the retired shared-net rule, at four different places. Fixing one reviewer's leaves the other's, so I kept them apart. Counted by cause they are one bilateral item.
- **21.** B reports "`flips` lost" as killed by the PR's rows; A reports `flips` without `transposed` as surviving them. These read as different mutants, not a contradiction, but B's "every mutant of the contact reader goes red" is an opposite verdict on the same rows. Likewise B's "`held` off" is killed, while A's in row 22 drops the second derivative only.
- **20 and 25 against 13.** All concern `contact_row_span`, but as three complaints: a case missing from the body's list, one name for three causes, and no finding at rest. B's claim 3 (a last span under ε can go unread) is a different length from A's 2 to 9 bands.
- **3.** One mechanism, opposite conclusions: A "I think the bound is sound", B "not sound as documented". Neither found a wrong certificate.
