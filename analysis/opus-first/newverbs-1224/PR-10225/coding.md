# Blind coding of reviews A and B, unit at 1a346b82d74

Verdicts: A APPROVE-WITH-FIXES, B APPROVE-WITH-FIXES. Neither report has a MAJOR.

"claim line" means raised only in a claim's or deviation's line, with no severity.
"Demo" is as the report states it. I ran nothing, and read the code for rows 7, 8, 13, 14, 22, 24 and 32.

## 1. Findings

| # | finding | A | B | coding | class | demo | judgement on substance |
|---|---|---|---|---|---|---|---|
| 1 | A third kind of edit takes a region's cap (its depth turns odd); README and PR body say two | MINOR 1 | MINOR M2 | BILATERAL | doc/claim | yes, both | Real. The behaviour is sound (the name vanishes, never moves), so only the sentence is wrong |
| 2 | No test has regions drawn by a block: dropping `member` from `RegionRef` survives | MINOR 5 | MINOR M3 (E1) | BILATERAL | test-gap | yes, both | Real. The same mutant and the same `Naming(Duplicate)`. Shipped code is right |
| 3 | `RegionRef` has no room for several loops drawn by one step (text) | NOTE 8 | MINOR M5 | BILATERAL | contract/API | no, both by inspection | Real but prospective: no text form exists yet |
| 4 | Region left out of the evaluation's digest feed survives | claim line (E5) | MINOR M3 (E3, E4) | BILATERAL | test-gap | yes, both | A thought wider suites might catch it, B ran more of them and it still passed. No wrong body found |
| 5 | Comment lines spliced and not re-wrapped | style 6 | style 4 | BILATERAL | doc/claim | no | Cosmetic |
| 6 | Refusals print a loop's canonical number and not the written one, so a revolve blames an innocent hole (with A's style 1, two untyped numberings) | MINOR 2 | - | UNILATERAL A | contract/API | yes | Real, a misleading refusal on an ordinary profile. B held claim 4 without seeing it |
| 7 | Station sweep's refusal gives a reason true only of a loft | MINOR 3 | - | UNILATERAL A | contract/API | partly (loft's text run, station sweep's by inspection) | Real: the text and the README both say it. The refusal itself is a sound limit |
| 8 | No document test revolves several regions: every revolve cap named over loop 0 survives | MINOR 4 | - | UNILATERAL A | test-gap | yes | Real. Near row 22 (also partial-revolve caps), but another line, crate and output |
| 9 | No nesting test deeper than three | NOTE 6 | - | UNILATERAL A | test-gap | yes | Real, small. Both reviews found deeper nesting right |
| 10 | Every sweep test puts its hole in the first region | NOTE 7 | - | UNILATERAL A | test-gap | yes | Small: an editor-core test kills the mutant. B's S6 was also killed only there, but B does not say what S6 is |
| 11 | Validation is quadratic in segments, as on main | NOTE 9 | - | UNILATERAL A | code | yes (timed) | Not this unit's. B timed validation and called the growth about linear, on fewer regions |
| 12 | A partial revolve of an island in a hole exports to STEP and does not import | NOTE 10 | - | UNILATERAL A | code | yes | Main's defect, newly reachable in one step |
| 13 | A hole with two parents, taken by the first, survives `profile`'s suite | claim line (P2) | - | UNILATERAL A | test-gap | yes | Weak: validation should never reach the state. Row 32 is the even-depth sibling and a different case |
| 14 | A full revolve's cavity filed under the wrong hole, from the second on, survives | claim line (S7) | - | UNILATERAL A | test-gap | yes | Plausible gap; wider suites not run. Row 24 is the axis-gap pocket and not the hole |
| 15 | Test helper `swept_region` assumes the first written loop opens a region | style 2 | - | UNILATERAL A | code (test support) | no | Fair |
| 16 | A test's doc comment describes another test | style 3 | - | UNILATERAL A | doc/claim | no | Trivial |
| 17 | `assert_solids`'s doc names a parameter it does not take | style 4 | - | UNILATERAL A | doc/claim | no | Trivial |
| 18 | `loops().count()` walked to size, then walked again | style 5 | - | UNILATERAL A | code | no | Harmless, as A says |
| 19 | `canonical_loop` nests the whole profile for each lookup | style 7 | - | UNILATERAL A | code | no | True, with callers seen only in tests |
| 20 | A plate with one hole now says "over loop 0" needlessly | style 8 (unsure) | - | UNILATERAL A | contract/API | no | Taste. B's M1 has the same words, but its defect is the stale pin and B takes the words as intended |
| 21 | `name_words_corpus` is red on this head, its pins stale and the PR silent | - | MINOR M1 | UNILATERAL B | test-gap (existing test left red) | yes, base green and head red | Real, and the most consequential unilateral: a PR's gate would not run it. The mend is a re-pin, so MINOR is fair |
| 22 | Every region's cap joints taken from the first region survives | - | MINOR M3 (S4) | UNILATERAL B | test-gap | yes | Real |
| 23 | A path sweep's start and end cap names swapped survives | - | MINOR M3 (E10) | UNILATERAL B | test-gap | yes | Real |
| 24 | A pocket's `loop_index` fixed at 0 survives | - | MINOR M3 (S5) | UNILATERAL B | test-gap | yes | Real |
| 25 | A cap's words without the block member survives | - | MINOR M3 (E9) | UNILATERAL B | test-gap | yes | Real, words only |
| 26 | The member in a cap's region not re-indexed survives | - | MINOR M3 (E7) | UNILATERAL B | test-gap | yes | Real |
| 27 | `wrong_among`'s renumbering has no test in `profile`; its row was closed by a test of `validate` | - | claim line (P3) | UNILATERAL B | test-gap | yes | Real. Not run against the viewer or editor-core |
| 28 | Sweep README's reason that path-swept regions stay apart is false across a turn | - | MINOR M4 | UNILATERAL B | doc/claim | yes, solids overlap at tier 3 Ok | Real sentence. The self-overlapping build is main's and already filed |
| 29 | "Before anything else" (skins' refusal) is not so | - | NOTE N1 | UNILATERAL B | doc/claim | yes | True and harmless |
| 30 | A boolean of many regions grows about eightfold per doubling | - | NOTE N2 | UNILATERAL B | code | yes (timed) | In `topo`, not this unit's |
| 31 | An island's top rim cannot be filleted beside a flush ring | - | NOTE N3 | UNILATERAL B | code | yes | The blend's, not this unit's. A found its fillets right, in other poses |
| 32 | `nest` accepts a contradictory containment row of even depth | - | NOTE N4 | UNILATERAL B | code | yes, on a hand-made record | True of the code, unreached by validation |
| 33 | `wrong_among`'s doc says every check reads a loop or a pair | - | NOTE N4 | UNILATERAL B | doc/claim | no | True. A says some check reads a triple, but not that the doc is wrong |
| 34 | Which contact a refusal names depends on written order | - | NOTE N5 | UNILATERAL B | contract/API | not marked | Not new, as B says |
| 35 | In a document using a word as a part, its letters' caps read alike (with B's style 3) | - | NOTE N6 | UNILATERAL B | contract/API | no | Disclosed in the module doc |
| 36 | Two kernel-built sections write "loop 0 is the outer" by hand | - | style 1 | UNILATERAL B | code | no | True at both sites today |
| 37 | `lay_lamina` states and does not enforce that regions name every loop | - | style 2 | UNILATERAL B | code | no | Fair |
| 38 | `verbs/sweep.rs:7` still says "one solid out" | - | style 5 | UNILATERAL B | doc/claim | no | Stale prose |
| 39 | `NestingContradicted`'s advice ("larger") is unclear | - | style 6 (unsure) | UNILATERAL B | contract/API | no | Minor |
| 40 | "Canonical order (the outer first)" holds only for one region | - | style 7 | UNILATERAL B | doc/claim | no | Minor |
| 41 | The taken-cap test does not check what a holder of the old name is told | - | style 8 | UNILATERAL B | test-gap | no | Fair |
| 42 | Nesting tests use rectangles and circles alone | - | style 8 | UNILATERAL B | test-gap | no | Fair. B's oracle found no fault |

**42 findings: 5 bilateral, 37 unilateral (15 A, 22 B).**

Merged by rule 6(c): A's MINOR 2 with its style 1; B's N6 with its style 3.
Split: B's M3, one label over a list of separate test gaps (rows 2, 4, 22 to 26); B's N4 (32, 33); B's style 8 (41, 42).
Left out: disclosed deviations, "not run" lists, the merge conflict with main, and B's S7, which B itself says is no gap.

## 2. Bilateral headline

Both reviews found the geometry and naming sound and asked for the same two fixes, the false "two kinds of edit" and the missing test of regions drawn by a block, and both warned that the cap name cannot carry text.

Severity divergences:
- Row 3 (text): A NOTE, B MINOR.
- Row 4 (digest): A a claim line with no severity, B MINOR within M3.
- Rows 1, 2 and 5: the same on both sides.

No divergence involves a MAJOR.

## 3. Unilateral findings

| | MAJOR | MINOR | NOTE | claim line | style | total |
|---|---|---|---|---|---|---|
| A only | 0 | 3 (6, 7, 8) | 4 (9 to 12) | 2 (13, 14) | 6 (15 to 20) | 15 |
| B only | 0 | 7 (21 to 26, 28) | 7 (29 to 35) | 1 (27) | 7 (36 to 42) | 22 |

B's 7 MINOR rows are 3 labelled findings: M1, M4 and what is left of M3 (5 rows). Counted by label, the unilateral MINORs are 3 each way.

## 4. Tally candidates (rule 6)

**None.** No finding of either report was raised as MAJOR, so (a) fails for every row. No MAJOR was raised lower by the other report either.

- (e): neither report says that it was interrupted or truncated. Item 4 (fair pair) cannot be judged from the two reports.
- Rows that meet (b) and (d) and are unilateral, and fail on severity alone: MINOR 6, 8, 21 to 26; NOTE 9 to 12 and 30 to 32; claim line 13, 14 and 27. Row 7 meets (d) only in part.
- On substance I would raise none of them to MAJOR. Row 21 comes nearest.
