# Blind coding of reviews A and B (unit 7ad1129745f)

Read: A.md, B.md, rules 5 and 6 of the protocol, and three spots of the unit's code (`screw_walls_turned_and_bored.rs:165-235`, `screw_stand.rs:74-84` and `:462-480`, and a grep for refusal texts). Nothing was rerun: "demonstrated" is what the report says that it ran.

Verdicts: A APPROVE-WITH-FIXES, B NOT-MERGEABLE-AS-IS.

## 1. Findings

"in X" means raised inside X, with no severity of its own.

| # | Finding | A | B | Coding | Class | Demonstrated |
|---|---|---|---|---|---|---|
| 1 | Through cuts of ordinary thread sizes (M8 x 1, others by ε) refuse: the column stands over 1 ε from the rim's meeting | MAJOR 1 | - | UNILATERAL | code | yes |
| 2 | Cuts at a knot height (half or whole turn) that the base refused now build, and meshing the body aborts the process; the mesh row understates it | - | MAJOR 1, N3 | UNILATERAL | code | yes (that `walk.rs` is what opens it: inspection) |
| 3 | A cylinder that stops on a whole turn is refused for most upright starts (`VolumeUncomputable`); "anywhere" is untrue | - | MAJOR 2 | UNILATERAL | code | yes |
| 4 | The certificate's charges and other bounds can be removed with tests green; `column_limbs` has no unit test | MINOR 2 | MINOR 6, style Q3 | BILATERAL | test-gap | yes, both |
| 5 | A cut that leaves a hole in a wall cannot be measured (`stepped_wall` takes one loop only) | MINOR 3 | MINOR 1 | BILATERAL | code | yes, both |
| 6 | `Along` also stands for "not read", and is answered for walls clear of the cylinder | MINOR 4, S1 | - | UNILATERAL | contract/API | yes |
| 7 | Mid-flank random poses refuse about a quarter of the time, two of them by causes other than #1 | MINOR 5 | - | UNILATERAL | code | yes |
| 8 | The pseudomanifold census is undecided or exhausted on some right bodies | MINOR 6 | in claim 1 | BILATERAL | code | yes |
| 9 | The new tests are red at ε 1e-6, which CI runs, and the PR body does not say so | MINOR 7 | MINOR 4 | BILATERAL | test-gap | yes, both |
| 10 | The "stop anywhere" test compares its wall count with itself | MINOR 8 | - | UNILATERAL | test-gap | no (the code reads as A says) |
| 11 | A radius at a corner of the section is called served, then refused with advice that does not work; `end` is carried through five types for it | - | MINOR 2, style Q5 | UNILATERAL | code | yes |
| 12 | Round-wire (and other) sections are let through, untested, and often refused by internal errors | - | MINOR 3 | UNILATERAL | code | yes |
| 13 | The `twenty_turns` tests may not finish at the least ε within the nightly's limit | - | MINOR 5 | UNILATERAL | test-gap | no (partial measure) |
| 14 | No sweep test measures a strip that is given back; only topo's unit test sees it | NOTE 9 | in MINOR 6 (claim 10, mutant 13) | BILATERAL | test-gap | yes, both |
| 15 | The body's account of refusals at ε 1e-7 is wrong (all coaxial cuts refuse, square cuts pass) | NOTE 10 | - | UNILATERAL | doc/claim | yes |
| 16 | `C−T` overlapping by 11 to 100 ε gives a body whose `mass_properties` refuses (the base's) | NOTE 11 | - | UNILATERAL | code | yes |
| 17 | One twisted-bar `T−C` took 134.5 s; the row covers long threads only | NOTE 12 | - | UNILATERAL | code | yes |
| 18 | `ci-filter` calls the new test file an unincluded helper | NOTE 13 | - | UNILATERAL | code (tooling) | no |
| 19 | `Escalated` refusals print a margin and no way through | in MAJOR 1 | N1 | BILATERAL | contract/API | yes, both |
| 20 | The PR is `dirty` and its "merge ref" check failed | - | N2 | UNILATERAL | doc/claim (PR state) | no (observed) |
| 21 | Classes of refusal stand on no row and in no list of limits | in claim 9, MINOR 5 | in claim 9, style Q4 | BILATERAL | doc/claim | no |
| 22 | The boolean tests are fixed on one thread shape (A: one size; B: one section, start and radius) | in MAJOR 1, S17 | style Q3, in MINOR 3 | BILATERAL | test-gap | no |
| 23 | `same` and `equal` are one closure written twice | style S4 | style Q1 | BILATERAL | code | no |
| 24 | `square_row` / `SquareRowRead` names now cover columns and cylinders | style S6 | style Q5 | BILATERAL | code | no |
| 25 | `limbs` and `column_limbs` are near-duplicates | style S7 | style Q1 | BILATERAL | code | no |
| 26 | The same `cover-reader` comment twice, three lines apart | style S15 | style Q2 | BILATERAL | code | no |
| 27 | The radius is read in two or three places with charges that must agree | style S2 | - | UNILATERAL | code | no |
| 28 | "Simple polygon of rows and columns" is asked two ways | style S3 | - | UNILATERAL | code | no |
| 29 | `T::from_f64` "owed" copies beside a private helper | style S5 | - | UNILATERAL | code | no |
| 30 | A closure in a macro is badly indented | style S8 | - | UNILATERAL | code | no |
| 31 | `without_end_slivers`' impossible `None` is hidden by `unwrap_or` | style S9 | - | UNILATERAL | code | no |
| 32 | Non-empty slices are held by repeated checks and not by a type | style S10 | - | UNILATERAL | code | no |
| 33 | An end's meeting is made at two places; the module doc says one | style S11 | - | UNILATERAL | doc/claim | no |
| 34 | `carried_chord_spec` derives again which side holds the wall | style S12 | - | UNILATERAL | code | no |
| 35 | `depth >= 3` has no name or reason | style S13 | - | UNILATERAL | code | no |
| 36 | Two grants of the side at infinity stand side by side | style S14 | - | UNILATERAL | code | no |
| 37 | One tracker row holds two problems | style S16 | - | UNILATERAL | doc/claim | no |
| 38 | Shared fixtures live in one of the suites that use them | style S17 | - | UNILATERAL | code | no |
| 39 | `part_of` repeats `cut_arc` | - | style Q1 | UNILATERAL | code | no |
| 40 | Two other `KnownRow`s remain | - | style Q1 | UNILATERAL | code | no |
| 41 | The stand's answers are matched in four places in `spline_face` | - | style Q7 | UNILATERAL | code | no |
| 42 | Hand-picked numbers, `64.0` unexplained | - | style Q7 | UNILATERAL | code | no |
| 43 | The recorded times were taken under load | - | style Q6 | UNILATERAL | doc/claim | no |
| 44 | `reduce.rs` grew by content that belongs in `screw_parts.rs` | - | style Q8 | UNILATERAL | code | no |

Totals: 44 findings, 12 BILATERAL, 32 UNILATERAL.

Not counted: B's corrections to the dispatcher, which are about the brief, and claims that a report found held.

**Codings that could go the other way**
- #7: B counts 124 of 528 random operations refused, but never raises refusals of ordinary mid-flank poses as a finding. Most of #7 is #1's shape by A's own account; its two other cases keep it a finding of its own.
- #2 and #3 share a trigger (a height at a half or whole turn), but fail in different places (the mesher; the finished body's measure) with different outcomes. B shows no common cause. If one were found, they would count once.
- #3 and #7: none of A's refusal texts for #7 is that of #3, and A never mentions whole turns.
- #12 and #5: B's MINOR 3 names twisted bars too, but what it shows is the round wire. The twisted bar's hole is #5.
- #19 and #22 match on the general point, not on the same instance.
- #35 and #42 are the same kind of complaint at different sites, so they are separate.

## 2. Bilateral headline

Both found no wrong body, and both found the certificate's charges untested, a holed wall refused as unmeasurable, and the new tests red at ε 1e-6; **neither saw any of the other's MAJORs**.

Severity divergences:
- No MAJOR was raised by the other report at a lower severity.
- #4, #5 and #9 are MINOR in both.
- #8: MINOR in A, a remark without severity in B.
- #14: NOTE in A, part of a MINOR in B.
- #19: part of a MAJOR in A, NOTE in B. The MAJOR's substance is the refused cut (#1), so this is not a divergence on a MAJOR.
- #22: supports A's MAJOR 1; style and part of a MINOR in B.
- The verdicts differ through #2 and #3, which A did not see.

The reports also differ on facts: A calls every mesh right, where B has aborts (#2); B calls overlaps of 11 ε and more right, where A has a body that cannot be measured (#16). The poses differ, so neither refutes the other.

## 3. Unilateral findings

| | MAJOR | MINOR | NOTE | style | total |
|---|---|---|---|---|---|
| A only | 1 (#1) | 3 (#6, #7, #10) | 4 (#15 to #18) | 12 (#27 to #38) | 20 |
| B only | 2 (#2, #3) | 3 (#11, #12, #13) | 1 (#20) | 6 (#39 to #44) | 12 |

## 4. Tally candidates, rule 6

| # | Raised by | (a) unilateral MAJOR | (b) class | (c) dedup | (d) demonstrated | Substance |
|---|---|---|---|---|---|---|
| 1 | A | yes | code | one defect | yes: 6 of 6 refusals on M8 x 1, with the margin measured and derived | A typed refusal of an everyday size, on a road that is new in this unit. A itself would merge with fixes, so "blocking" rests on its label MAJOR. |
| 2 | B | yes | code | one defect, N3 folded in | yes: base against head table | The strongest of the three: a typed refusal became a process abort. The mesher's defect is the base's; the exposure is the unit's. |
| 3 | B | yes | code | apart from #2, see section 1 | yes: 5 of 8 and 9 of 10 refusals | A typed refusal at the most natural stopping height, against the PR's own claim. The false "anywhere" is doc, but the refused cut is code. |

**Candidates: 3 (A 1, B 2).** No MAJOR is bilateral.

(e) Fair pair: both reports are complete, with a verdict, all eleven claims, scores and style. Each lists probes that timed out or ran out of memory, but neither review was cut off. Rule 6(e) also asks for item 4, which I was not given to read, so **the coordinator has to check that part**.
