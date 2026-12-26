# Blind coding: reports A and B on PR 10651

Instrument: `DUAL-REVIEW-PROTOCOL.md`, rules 6 and 7. "(part)" means that some of the finding matches and the rest does
not; such a finding counts as bilateral, and its unmatched rest is listed in section 2. Two findings are one defect only
where one repair would mend both. "Demonstrated" is taken from what the report says; nothing was re-run.

## 1. Correspondence

### Report A

| A | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| M1 | MAJOR | a line that crosses an arc away from a vertex less than ε off the arc is excused, `joined` empty | code | yes | BILATERAL | B-M1 MAJOR, same severity |
| m1 | MINOR | the joint row's oracle, and `a_crossing_apart`, cannot see a crossing with a line | test-gap | yes | BILATERAL | inside B-M1, **MAJOR** ("The differential calls it right"); B-S1 |
| m2 | MINOR | `every_draw_of_the_reach_fuzz_agrees` red at ε 1.37e-12 | test-gap | yes | BILATERAL | B-m1 MINOR, same severity |
| m3 | MINOR | the reach fuzz stays green with `joined` emptied, and never runs `sharing` | test-gap | yes | UNILATERAL | |
| m4 | MINOR | four live mutants (M8, M14, M15, M16) | test-gap | yes | BILATERAL (part) | B-m4 MINOR: M8 = 9, M14 = 18 |
| m5 | MINOR | a far end, or a root, within about 10 ε of the joint is not named | code | yes | BILATERAL | B-m2 MINOR (far end); B-m5 MINOR (root) |
| N1 | NOTE | crossings up to √(2rε) off are excused by the chord rule, and the public doc does not say so | contract-API | yes | BILATERAL | inside B-M1, **MAJOR** ("The bound", circle and ellipse legs); B-S7 |
| N2 | NOTE | the body understates what the rounding charge hides | claim | yes | UNILATERAL | near B-n2 and B-n4, neither about the body's figure |
| N3 | NOTE | sound joints of large radius, or far from the origin, are named | code | yes | BILATERAL | B-n1 NOTE, same severity |
| N4 | NOTE | `sharing` checks its ends in debug builds only; a second call replaces the first | contract-API | no | BILATERAL | B-m3 **MINOR**; B-S11 |
| N5 | NOTE | nothing in the type makes a caller read `joined` | contract-API | no | BILATERAL | B-S2 (no severity), B's claim 4 |
| N6 | NOTE | refusal shares in `SOURCES` are fitted | test-gap | no | UNILATERAL | |
| N7 | NOTE | `(Said::Run, Said::Points)` accepted with no referee | test-gap | no | UNILATERAL | |
| N8 | NOTE | C5 gains two rules; the body does not say whether they wait for Ev | claim | no | UNILATERAL | |
| N9 | NOTE | `KNOWN` rows marked `Drawn` accept any named difference | test-gap | no | UNILATERAL | |

### Report B

| B | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| M1 | MAJOR | a leg that crosses its neighbour away from an off-carrier vertex is excused | code | yes | BILATERAL | A-M1 MAJOR; also holds A-m1 and A-N1 |
| M2 | MAJOR | the reader in space answers differently, and the body says that it does not | code, and claim | yes | UNILATERAL | A's claim 9 says the opposite (section 4) |
| m1 | MINOR | slow fuzz red at ε 1.37e-12, `draw` and `rivals` | test-gap | yes | BILATERAL (part) | A-m2 MINOR, `draw` only |
| m2 | MINOR | far end of a span under 10 ε is not said | code | yes | BILATERAL | A-m5 MINOR |
| m3 | MINOR | `sharing` accepts ends up to 10 ε apart, in debug builds only, and hides a crossing | contract-API | yes | BILATERAL (part) | A-N4 **NOTE**, the debug-only half |
| m4 | MINOR | five live mutants (5, 9, 12, 17, 18) | test-gap | yes | BILATERAL (part) | A-m4 MINOR, for 9 and 18 |
| m5 | MINOR | a crossing up to about 20 ε from an exact vertex is swallowed by the ring | code | yes | BILATERAL (part) | A-m5 MINOR, one sentence, up to about 10 ε |
| m6 | MINOR | the row cannot close: CI test time not given, status open | claim | no | BILATERAL (part) | A's spec deviation (no severity), CI test time only |
| n1 | NOTE | `rootless` is sized by radii; cusps 100 to 700 m off are named | code | yes | BILATERAL | A-N3 NOTE |
| n2 | NOTE | above about 500 m at the least ε the charge exceeds ε | code | no | UNILATERAL | |
| n3 | NOTE | a joint 0.43 ε off its carrier hides a nearest approach 3.8 mm away at `f64` | code | yes | UNILATERAL | near A-M1, but no crossing |
| n4 | NOTE | members of excused boxes with a second crossing about 2e-15 m deep | code | yes | UNILATERAL | A's claim 6 found none (section 4) |
| n5 | NOTE | some sound cusps refuse | code | yes | UNILATERAL | A-N3 is about naming, not refusing |

### Style (A numbered in report order; none carries a severity)

| A style | coding | counterpart |
|---|---|---|
| 1 one rule, three spellings | BILATERAL | B-S1 |
| 2 a referee takes its rule from what it judges | BILATERAL | B-S1 |
| 3 `Difference` has fourteen variants with prose rulings | UNILATERAL | near B-S5 |
| 4 four geometry kits in the tests | BILATERAL | B-S3 |
| 5 hand-written lists of rows | BILATERAL | B-S4 |
| 6 `joined` is an index beside `points` | BILATERAL | B-S2 |
| 7 `joined` means two things | UNILATERAL | |
| 8 "Filled for every pair" is not so | UNILATERAL | |
| 9 length of `pose.rs`, lines past the wrap | BILATERAL | B-S10 |
| 10 the `0.27` constants age | UNILATERAL | near B-X, other numbers |

| B style | coding | counterpart |
|---|---|---|
| S1 the rule written four times | BILATERAL | A styles 1 and 2 |
| S2 `joined` is a side list | BILATERAL | A style 6, A-N5 |
| S3 geometry oracle copied | BILATERAL | A style 4 |
| S4 hand-kept lists of test names | BILATERAL | A style 5 |
| S5 one difference has two names | UNILATERAL | near A style 3 |
| S6 `Owed::Touch` arms duplicated | UNILATERAL | goes with B-M2 |
| S7 C5's sentence is not true, and no *Not yet* | BILATERAL | A-M1 and A-N1 say that C5 is untrue or silent; the *Not yet* is B's |
| S8 `pose.rs:958` says that the arm is untouched | UNILATERAL | goes with B-M2 |
| X measured numbers with nothing that takes them again | UNILATERAL | near A style 10 |
| S10 long section, line past the wrap | BILATERAL | A style 9 |
| S11 `sharing` replaces and does not add | BILATERAL | A-N4 |

## 2. Unilateral findings

A's, not in B:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| A-m3 | MINOR | test-gap | yes, live mutant |
| A-N2 | NOTE | claim | yes |
| A-N6 | NOTE | test-gap | no |
| A-N7 | NOTE | test-gap | no |
| A-N8 | NOTE | claim | no |
| A-N9 | NOTE | test-gap | no |

B's, not in A:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| **B-M2** | **MAJOR** | code, and claim | yes, base against head, inputs given |
| B-n2 | NOTE | code | no |
| B-n3 | NOTE | code | yes |
| B-n4 | NOTE | code | yes |
| B-n5 | NOTE | code | yes |

Unmatched rests of bilateral findings, not counted above:

| rest | raised under | class | demonstrated |
|---|---|---|---|
| A-m4: mutants M15 and M16 | MINOR | test-gap | yes |
| B-m1: `rivals`, a touch against a kind left open | MINOR | test-gap | yes |
| B-m3: ends up to 10 ε apart pass, and a crossing 5 mm off is hidden | MINOR | contract-API | yes |
| B-m4: mutants 5, 12 and 17 | MINOR | test-gap | yes |
| B-m5: a crossing at 10 to 20 ε | MINOR | code | yes |
| B-m6: the row's status, and what is left of it | MINOR | claim | no |

## 3. Bilateral headline and severity

**Both find the same blocking defect**, as MAJOR and by execution: with the stored vertex less than ε off its arc, a leg
crosses its neighbour thousands of ε away and the plane reader excuses it with `joined` empty, where validation refuses
it today. Both say that the differential rules "neither is wrong", that the oracle is blind to lines, that the lens is
under ε deep and that the base does the same. Both give NOT-MERGEABLE-AS-IS.

Severity differs in:

- the oracle blind to lines: MINOR in A (m1), part of a MAJOR in B (M1);
- the chord rule's reach, for curved pairs too: NOTE in A (N1), part of a MAJOR in B (M1);
- `sharing`'s check of its ends: NOTE in A (N4), MINOR in B (m3);
- nothing makes a caller read `joined`: NOTE in A (N5), style in B (S2);
- CI test time not given: a spec deviation in A, MINOR in B (m6).

## 4. Contradictions on a fact

1. **Did the readers in space change?** A, claim 9: "Held", and "the readers in space are identical" over 10,000 pairs
   at `f64` and `Interval`, compared with the base. B-M2: they changed. Of 12,000 draws a seed of two arcs on near circles
   that share a vertex, 56 and 74 went from an answer to a refusal at `f64`, and 124 and 162 at `Interval`. Both
   measurements can be true, since the draws differ: on ordinary pairs B too saw no change at `f64`, and 1 or 2 of
   6,000 at `Interval`. A's general conclusion cannot stand beside B's inputs. B prints two, so a re-run settles it.
2. **Is the circles' arm at fault in M1?** A says that it accounts for the root at the meeting "and for no other", and
   puts the fault in the line's arm alone. B names the circles' `one_with` as a site, and says that a circle of radius 3
   in place of the line gives the same. A-N1 concedes the effect for curved pairs, as "by definition". This is about the
   cause and so the repair: mending the line's arm alone would leave B's circle case.
3. **Where the rounding noise is** (claim 7): A says in the stored radii, B says in the stored centres.
4. Apparent only: A's claim 6 found no crossing member in 1,741 excused boxes, and B-n4 found 60 in 6,156 members. A's
   were a line's end boxed against an arc, and B's crossings are at rounding depth.

## 5. Tally, rule 6 (a) to (e)

**One candidate: B-M2.** It enters, if B's inputs reproduce and (b) is read as below.

| MAJOR | (a) unilateral | (b) class | (c) dedup | (d) demonstrated | (e) fair | enters |
|---|---|---|---|---|---|---|
| A-M1 = B-M1 | **no** | code | one defect | yes | yes | no: both raised it as MAJOR |
| B-M2 | yes | code, on my reading | a defect of its own | yes | yes | **yes** |

**(a)** A looked at the same question and passed it. That is not raising it.

**(b)** For code: `touches` and `line_line` lack a test of `planes`, and sound boxed corners that had an answer now
refuse (7 and 18 at `Interval`). For claim-only: B calls the `f64` refusals "arguably better", says that what blocks is
"that production answers move with nobody told", and built no body that changes. If the orchestrator holds it to be a
claim, **the tally is 0**.

**(c)** M1 is an excused crossing in the plane reader, which the base has too. M2 is a change that this PR makes to the
reader in space. No one repair mends both.

**(e)** Neither report says that the review was cut short. A had some runs cut off (four seeds, and the `curve_pair`
suite), which are not the review. Neither saw another review.

## 6. Counts

| | A | B |
|---|---|---|
| findings | 15 (1 MAJOR, 5 MINOR, 9 NOTE) | 13 (2 MAJOR, 6 MINOR, 5 NOTE) |
| bilateral | 9 (1, 4, 4) | 8 (1, 6, 1) |
| of these, in part | 1 | 5 |
| unilateral | 6 (0, 1, 5) | 5 (1, 0, 4) |
| unilateral, demonstrated | 2 (m3, N2) | 4 (M2, n3, n4, n5) |
| unilateral, not demonstrated | 4 | 1 |
| style, bilateral / unilateral | 6 / 4 | 7 / 4 |

## 7. Where I was unsure

- B-M2 under (b): the one call that changes the tally.
- A-m1 and A-N1 are held inside B-M1 and not as findings of their own. The oracle takes a repair of its own, so they are
  matched to what B-M1 says about them, and not counted as the same defect as A-M1.
- A-N5 and B-m6 are bilateral through a style item and a spec deviation, which carry no severity. Were those not to
  count, both would be unilateral.
- B-m5 against A-m5: A gives one sentence on a root within 10 ε, and B says that its case is at the same site as m2.
- B-n3 may be the same rule as M1, seen on a nearest approach. The report does not say, so it is kept apart.
- A's M15 and B's 12 both change `rise`, in different ways. They are coded as different mutants.
