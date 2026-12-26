# Blind coding: reports A and B on PR 11541

Instrument: `DUAL-REVIEW-PROTOCOL.md`, rules 6 and 7. "(part)" means that some of the finding matches and the rest does
not; such a finding counts as bilateral, and its unmatched rest is listed in section 2. Two findings are one defect only
where one repair would mend both. "Demonstrated" is taken from what the report says; nothing was re-run. A's MINORs are
A-1 to A-7 and its notes A-N1 to A-N6. B's MINORs are B-M1 to B-M5 ("M" is B's own label, not MAJOR).

## 1. Correspondence

### Report A (APPROVE-WITH-FIXES)

| A | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| 1 | MINOR | a sound spheroid is refused with words that blame the input (`sliver_text`, `Kind`) | code | yes | BILATERAL (part) | B-M1 MINOR, same severity |
| 2 | MINOR | the first way out of `EllipseUnbuilt` leads to the refusal of A-1 until the readers land | code | yes | UNILATERAL | near B-M2, another cause (section 7) |
| 3 | MINOR | two Zeros together put the wall up to 1.34 ε from the drawn arc | code | yes | UNILATERAL | B's claim 3 does not compose the two (section 4) |
| 4 | MINOR | the lever at the greater semi-axis refuses tilts that move nothing; `\|a − c\|` leaves the rows green | code | yes | BILATERAL (part) | B-N1 **NOTE** |
| 5 | MINOR | the least radius's membership gate is held by no row | test-gap | yes | UNILATERAL | B's nearest mutant is red (section 4) |
| 6 | MINOR | `resting_on` of centre and radii, `axial_reach`'s arm and `section_centre`'s point are held by no row | test-gap | yes | BILATERAL | B-N3 **NOTE** (rests), B-M4 MINOR (`axial_reach`), B-N4 **NOTE** (`section_centre`) |
| 7 | MINOR | documentation: `profile` README, `geom-brep` README, `blocked_on` of four rows | doc | no | BILATERAL (part) | B-M5 MINOR, the `geom-brep` README only |
| N1 | NOTE | an off-axis arc that also crosses the axis is called unbuilt; its second way out fails | code | yes | BILATERAL (part) | B-M2 **MINOR**, first bullet |
| N2 | NOTE | the axis picker offers lines that always fail | code | no | BILATERAL | B-N5 NOTE, same severity, there demonstrated |
| N3 | NOTE | `cosurface` drops a refusal in silence (`.ok()`) | code | no | BILATERAL | B-S2 (style, no severity) |
| N4 | NOTE | the mate prompt names a face that no feature makes yet | code | no | BILATERAL | B-N6 NOTE, same severity |
| N5 | NOTE | the interior check's lever is not observable | test-gap | yes | BILATERAL | B's mutant list, "near equivalent" (no severity) |
| N6 | NOTE | `sweep` at ε 1.37e-12 disclosed as not run by the author | claim | no | BILATERAL (part) | B's "What I executed" (no severity) |

### Report B (APPROVE-WITH-FIXES)

| B | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| M1 | MINOR | a spheroid is refused as a possible kernel bug, with advice to check the inputs | code | yes | BILATERAL | A-1 MINOR; A styles 1 and 11 |
| M2 | MINOR | `EllipseUnbuilt { off: Centre }` promises a wall never built; its first way out can loop | code | yes | BILATERAL (part) | A-N1 **NOTE**, first bullet |
| M3 | MINOR | no row holds that two different ellipses stay two walls | test-gap | yes | UNILATERAL | |
| M4 | MINOR | `TurnLeg`'s ellipse arm cannot be reached, against claim 8, and is unheld | code, and test-gap | yes | BILATERAL (part) | A-6 MINOR, the live `axial_reach` mutant only |
| M5 | MINOR | three stale sentences | doc | no | BILATERAL (part) | A-7 MINOR, the `geom-brep` README only |
| N1 | NOTE | "asks nothing of `a − c`" is not pinned; the disclosed price has no row | test-gap | yes | BILATERAL (part) | A-4 **MINOR** |
| N2 | NOTE | the run's re-read end phase has no reader | code | yes | UNILATERAL | |
| N3 | NOTE | three `resting_on`s are held by nothing | test-gap | yes | BILATERAL (part) | A-6 **MINOR**, centre and radii |
| N4 | NOTE | `section_centre`'s two ellipse arms are unreachable for now, unheld, and not on the list of owed rows | test-gap | yes | BILATERAL (part) | A-6 **MINOR** (one arm); A style 4 (the other) |
| N5 | NOTE | `revolve_admits` answers yes to spheroids that `revolve` refuses; the picker follows it | code | yes | BILATERAL | A-N2 NOTE |
| N6 | NOTE | the mate prompt names a face nobody can make yet | code | no | BILATERAL | A-N4 NOTE |
| N7 | NOTE | `every_sphere_offer_passes_just_below_it` fails, on the base too | test-gap (not this PR's) | yes | UNILATERAL | |

### Style (numbered in report order for A; none carries a severity)

| A style | coding | counterpart |
|---|---|---|
| 1 `sliver_text`: the ending is spelled per door | BILATERAL | B-M1 |
| 2 the lever's comment is longer than the decision | UNILATERAL | near B-N1; B-S8 is about another comment |
| 3 `sketch_direction`'s ellipse arm is never asked | UNILATERAL | |
| 4 a one-segment ellipse's centre cannot be reached | BILATERAL | B-N4 |
| 5 the sphere's and spheroid's arms are near copies | BILATERAL | B-S3 |
| 6 short lines after re-flow; "sphere/torus" alone | BILATERAL (part) | B-S7, the lines only |
| 7 `swept_segments` is two functions of one name | UNILATERAL | |
| 8 `EllipseUnbuilt` is three things | UNILATERAL | |
| 9 `Principal` is decided only where the centre is on the axis | UNILATERAL | |
| 10 the interval row asserts equal bits | UNILATERAL | |
| 11 the integration row passes on any refusal that names the kind | BILATERAL | inside B-M1 |
| 12 the body's "twelve mutants" are not listed | UNILATERAL | |

| B style | coding | counterpart |
|---|---|---|
| S1 `EllipseArm` holds four things for one question | UNILATERAL | A's claim 8 judges the reverse (section 4) |
| S2 a silent `None` in `cosurface` | BILATERAL | A-N3 |
| S3 sphere's and spheroid's arms side by side | BILATERAL | A style 5 |
| S4 `validated_semi_axis` copies `validated_arc_radius` | UNILATERAL | |
| S5 `SweptEllipse` repeats `SegmentKind::Ellipse` | UNILATERAL | |
| S6 prose that still says circle | UNILATERAL | |
| S7 ragged doc paragraphs | BILATERAL | A style 6 |
| S8 the reach's comment ratio; two kinds of vector, one type | UNILATERAL | |
| S9 "axis" does two jobs | UNILATERAL | |

## 2. Unilateral findings

A's, not in B:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| A-2, the first way out does not work yet | MINOR | code | yes |
| A-3, two Zeros together pass ε | MINOR | code | yes, measured 1.32 to 1.34 ε |
| A-5, the least reach's gate | MINOR | test-gap | yes, live mutant, and a row of A's that goes red on it |

B's, not in A:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| B-M3, two ellipses stay two walls | MINOR | test-gap | yes, live mutant `gap_zero` |
| B-N2, the run's end phase has no reader | NOTE | code | yes, by mutant and search |
| B-N7, an offer row red on head and base | NOTE | test-gap | yes |

Unmatched rests of bilateral findings, not counted above:

| rest | raised under | class | demonstrated |
|---|---|---|---|
| A-1: `Normal`, `Image` and `Span` are chart limits too and take the same ending | MINOR | code | not said |
| A-4: the over-refusal should be decided again, against DESIGN `[tolerance]` and DR-304; no tracker row | MINOR | code | yes |
| A-7: `crates/profile/README.md:186`; four `work/ovoid/` rows `blocked_on` this unit alone | MINOR | doc | no |
| A-N1: the viewer maps the case to the unbuilt-wall sentence | NOTE | code | no (read, not run) |
| A-N6: the author's gap raised as a finding, with its ε | NOTE | claim | no |
| B-M2: a whole ellipse is sent to the axis, then away from it, in a loop | MINOR | code | yes |
| B-M4: the arm is unreachable, and the compiler does not see it | MINOR | code | yes |
| B-M5: a test header ("No door mints a spheroid"); `predicate-dimension-audit.md:435` | MINOR | doc | no |
| B-N1: the disclosed price has no row | NOTE | test-gap | yes |
| B-N3: the run's ellipse rest (`no_rest_run`) | NOTE | test-gap | yes |
| B-N4: the two arms are missing from the PR's list of owed rows | NOTE | claim | no |

## 3. Bilateral headline and severity

**Both find the same leading defect, as MINOR and by execution**: a sound spheroid ends in `sliver_text`'s "check the
operation's inputs … may indicate a kernel bug", an arm that no revolve reached before, where the blend already has the
right ending, and the integration row does not read the words. A asks for it before the merge. Neither raises a MAJOR,
and both give APPROVE-WITH-FIXES.

Severity differs in:

- the lever at the greater semi-axis: MINOR in A (4), NOTE in B (N1);
- what rests on the centre and radii: MINOR in A (6), NOTE in B (N3);
- `section_centre` unheld: MINOR in A (6), NOTE in B (N4);
- an off-centre arc that crosses the axis: NOTE in A (N1), MINOR in B (M2);
- `cosurface`'s dropped refusal: NOTE in A (N3), style in B (S2);
- the interior's lever: NOTE in A (N5), a line in the mutant list in B;
- the author's runs not made: NOTE in A (N6), a remark in B.

Same severity: A-1 and B-M1, A-7 and B-M5, `axial_reach` (A-6 and B-M4), A-N2 and B-N5, A-N4 and B-N6.

## 4. Contradictions on a fact

1. **Claim 8, does any refusing verb gain a reachable or dead arm?** A: "Held". B: broken for the path sweep's turn
   leg, whose ellipse arm no input reaches. A has the live mutant there and says nothing of reach.
2. **Is the off-centre refusal true?** (claims 6 and 10) A-N1: "The words are true". B-M2: "'yet' is false". Both agree
   on the behaviour and that the second way out fails; they differ on how the sentence is read.
3. **Is anything past the band accepted?** (claim 3) B's verdict: "no arc off the axis past the band was taken". A-3:
   a band with both verdicts Zero stands 1.32 to 1.34 ε off its wall. B says that it tried 0.9 and 1.1 of each
   threshold, and does not say that it tried both at once, so both measurements can be true. B's general sentence cannot
   stand beside A's inputs if ε is what "the band" means.
4. **The least reach over the whole ellipse.** A: the mutant leaves all nine rows green (A-5). B: "the reach over the
   whole ellipse" is red. Perhaps only apparent: B's mutant may change both ends of the reach, and A's the least alone.
   Both have the least reach dropped as red.
5. **Two carriers 1e5 ε apart** (claim 5). A: at 3 ε, 100 ε and 1e5 ε the profile refuses first. B: 1e4 escalate
   thresholds apart in one semi-axis, which is 1e5 ε on the band (1e-9, 1e-8), stay two walls, and nearer ones the
   profile refuses. The same distance with two answers, though A does not say in what its carriers differ.
6. **Why a one-segment ellipse's centre is not reached.** A style 4: never, since a whole ellipse on the axis crosses it
   and off it is unbuilt. B-N4: "until a body builds", with a row owed. B-M2 itself says that a whole ellipse on the axis
   always crosses it. This decides whether a row is owed for that arm.
7. **Claim 11.** A: one code site missed (`sliver_text`). B: "Held for code; three prose sites missed". Apparent only: B
   has the same site under claim 10.
8. **The interior's lever.** A found no input that parts the two. B says that an ellipse about as small as the band
   can. Compatible, but B's is the wider statement, with no input given.
9. Of judgement and not of fact: `EllipseArm` is "about the least that serves" in A, and "a lot of trait for its job" in
   B, though B too found no simpler shape. The PR's reason for the lever is "thin" in A; B calls the lever an improvement
   on the spec's, which A also does ("rightly").

They agree on the wall, its sense and its frame (claims 1 and 2), on the proof that the lever is an upper bound, on
claims 4, 7 and 9, and that the in-band texts are true.

## 5. Tally, rule 6 (a) to (e)

**No candidate: the tally is 0.** Neither report raises a MAJOR, so (a) fails for every finding. Neither says that the
review was cut short (A had one unfiltered `sweep` run interrupted, and replaced it), and neither discloses a glimpse of
another review.

## 6. Counts

| | A | B |
|---|---|---|
| findings | 13 (0 MAJOR, 7 MINOR, 6 NOTE) | 12 (0 MAJOR, 5 MINOR, 7 NOTE) |
| bilateral | 10 (0, 4, 6) | 9 (0, 4, 5) |
| of these, in part | 5 (1, 4, 7, N1, N6) | 6 (M2, M4, M5, N1, N3, N4) |
| unilateral | 3 (0, 3, 0) | 3 (0, 1, 2) |
| unilateral, demonstrated | 3 | 3 |
| style items, counted apart | 12 | 9 |
| style, bilateral / unilateral | 5 / 7 | 3 / 6 |
| mutants run | 26 | 29 |
| mutants red | 17 on `spheroid_rows`; 18 with the integration row | 19 |
| mutants surviving | 9 on `spheroid_rows`; 8 with the integration row, against which only six of the nine were run | 10: 8 "mattering", 2 near equivalent |

B ran four of its ten survivors against its 250 `ci` rows as well, and the other six against the lib rows alone.
Survivors in both: the lever `|a − c|`, the interior's lever, the centre's rest, the radii's rest, `axial_reach` (another
form in each), `section_centre` (the apex; the forms may differ). In A only: the least reach's gate, the description's
ends (caught by the integration row), `sketch_direction`. In B only: `gap_zero`, `no_rest_run`, `section_one`, the turn
left out of the cosurface test.

## 7. Where I was unsure

- A-2 against B-M2: both are about the first way out of `EllipseUnbuilt`. A's fault ends when the readers land; B's, for
  a whole ellipse, does not. Coded as two defects. If striking the first way out is held to be one repair for both, A-2
  is bilateral, and A's unilateral count falls to 2.
- A-4 against B-N1: A asks whether the lever is right, B asks for a row. They share the mutant and the over-refused near
  circle, so they are coded in part. On the one-repair test alone they could be two findings, both unilateral.
- A-6 holds what B spreads over three findings. It is counted once in A, and each of B's three is counted as bilateral.
- A-N3, A-N5 and A-N6 are bilateral only through passages of B that carry no severity. A-N6 is the weakest: B says only
  that its runs close "part of what the PR says it had not finished". Were those not to count, A would have 7 bilateral
  and 6 unilateral.
- A-1's wider class (`Normal`, `Image`, `Span`) is an extension of the same defect. It is coded as an unmatched rest,
  since a repair of the `Kind` arm alone would leave it.
- A's rubric says that "one test header" claims more than is so, without naming it. It may be B-M5's first bullet, or
  the integration row's header; not matched.
- B-N3 and B-N4 carry no "demonstrated" label. They are coded yes because surviving mutants are named.
- B-N2 against A's "run end phase" mutant, red: both have that row red, so there is no contradiction. A does not say that
  the field has no reader.
