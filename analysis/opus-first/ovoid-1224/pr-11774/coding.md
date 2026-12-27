# Blind coding: reports A and B on PR 11774

Instrument: `DUAL-REVIEW-PROTOCOL.md`, rules 6 and 7. "(part)" means that some of the finding matches and the rest does
not; such a finding counts as bilateral, and its unmatched rest is listed in section 2. Two findings are one defect only
where one repair would mend both. "Demonstrated" is taken from what the report says; nothing was re-run or judged for
truth. A's findings are A-M1, A-m1 to A-m7, A-n1 to A-n8, style A-S1 to A-S22. B's are B-M1 to B-M3, B-m1 to B-m6, B-n1
to B-n10, style B-S1 to B-S16 (B numbers them 1 to 16).

## 1. Correspondence

### Report A (APPROVE-WITH-FIXES)

| A | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| M1 | MAJOR | a sound face in the band is sent to the closed form, which refuses it where the quadrature measures it | code, and claim | yes | UNILATERAL | B's claim 5 says "held otherwise" (section 4) |
| m1 | MINOR | the remainder is not that of the function summed, on a panel that straddles the series' threshold | code, and claim | no (by inspection, quantified) | BILATERAL | B-m5 MINOR |
| m2 | MINOR | far from the centre the flux's enclosure misses the flux of the section that an off-surface edge stands beside | claim | yes | BILATERAL | B-n1 **NOTE** |
| m3 | MINOR | the row loosened from 4 to 6 did not need it | test-gap | yes | BILATERAL | B-m6 MINOR |
| m4 | MINOR | the remainder and the slack's constants are pinned by no test (9 live mutants) | test-gap | yes | BILATERAL (part) | B-m3 MINOR, B-n8 **NOTE**, B-n10 **NOTE** |
| m5 | MINOR | more panels, and time, than stated, inside 100:1 | claim | yes | BILATERAL | B-n2 **NOTE** |
| m6 | MINOR | the cap's refusal names neither the cap nor a true recourse | contract-API | no | UNILATERAL | B's claim 8 quotes another text (section 4) |
| m7 | MINOR | a sweep row's doc promises an area check that it does not make | test-gap, and doc | no | BILATERAL | B-m2 MINOR |
| n1 | NOTE | stale header, `props/mod.rs:11` | doc | no | BILATERAL | B-n4 NOTE |
| n2 | NOTE | `takes_quadrature`'s doc says "structural" and it now reads a banded decision | doc | no | UNILATERAL | |
| n3 | NOTE | at scale 1000 and κ ≥ 30 a thin section near the pole refuses, from `on_the_spheroid` | code | yes | UNILATERAL | near B-m1 (section 6) |
| n4 | NOTE | boxed surfaces refuse from some width up, and the width is nowhere stated | doc | yes (the refusals) | BILATERAL (part) | B's claim 7 (no severity) |
| n5 | NOTE | panels are charged after they are spent | code | no | BILATERAL | B-n5 NOTE |
| n6 | NOTE | `W_PANEL` rests on a timing that no register holds | doc | no | BILATERAL | B-S7 (style, no severity) |
| n7 | NOTE | `geom-brep`'s README does not mention the new lane | doc | no | UNILATERAL | near B-m4 |
| n8 | NOTE | oracle literals copied into a second test file | test-gap | no | UNILATERAL | |

### Report B (NOT-MERGEABLE-AS-IS)

| B | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| M1 | MAJOR | a dual's area derivative is wrong where a parallel is at the equator | code | yes | UNILATERAL | |
| M2 | MAJOR | a loop's gap at a vertex, admitted up to ε, is left out of the area | code | yes | UNILATERAL | |
| M3 | MAJOR | `Stretch::slack` is no bound near equal radii | code | yes | UNILATERAL | A's claim 4 says the area held (section 4) |
| m1 | MINOR | a sound edge refuses on a slender oblate spheroid: the upper bound is loose by up to `a/c` | code | yes | UNILATERAL | near A-n3 (section 6) |
| m2 | MINOR | a sweep row's doc promises an area check that it does not make | test-gap, and doc | no | BILATERAL | A-m7 MINOR |
| m3 | MINOR | the slack's constants are not pinned (2 live mutants) | test-gap | yes | BILATERAL | A-m4 MINOR |
| m4 | MINOR | the slack is a pad where the README's rule asks for a reading, and the PR does not say so | contract-API, and claim | no | UNILATERAL | near A-n7 |
| m5 | MINOR | the remainder is not proved on a panel read by two branches | code, and claim | no (by inspection, size measured) | BILATERAL | A-m1 MINOR |
| m6 | MINOR | the loosened row did not need loosening | test-gap | yes | BILATERAL | A-m3 MINOR |
| n1 | NOTE | the flux of a far face does not hold the true section's | claim | yes | BILATERAL | A-m2 **MINOR** |
| n2 | NOTE | more panels than stated | claim | yes | BILATERAL | A-m5 **MINOR** |
| n3 | NOTE | `KindUnbuilt`'s sentence is out of date | doc | no | BILATERAL (part) | A-S15 (style, no severity) |
| n4 | NOTE | stale header, `props/mod.rs:10-11` | doc | no | BILATERAL | A-n1 NOTE |
| n5 | NOTE | work before a refusal is not charged | code | no | BILATERAL | A-n5 NOTE |
| n6 | NOTE | `face_tips(…).ok()` swallows an error | code | no | BILATERAL | A-S9 (style, no severity) |
| n7 | NOTE | `Interval` rectangles are wider, by up to 258 times | claim | yes | BILATERAL (part) | A's claim 10 (no severity) |
| n8 | NOTE | `left_out` has no row | test-gap | yes | BILATERAL | A-m4 **MINOR** |
| n9 | NOTE | the fit's lower bound has no row | test-gap | yes | UNILATERAL | near A-m4, whose mutant is of the upper bound |
| n10 | NOTE | three choices in `OnSphere::measure` have no row | test-gap | yes | BILATERAL (part) | A-m4 **MINOR** |

### Style (none carries a severity)

| A style | coding | counterpart |
|---|---|---|
| S1 the halving loop is written again | BILATERAL | B-S2 |
| S2 several statements of the mean to the pole | BILATERAL (part) | B-S1; A adds the twin names and `stretch_sq` beside `area_stretch_sq` |
| S3 three meters say "on the spheroid" | BILATERAL (part) | B-S4, which has two of them |
| S4 two carry-backs of an edge | UNILATERAL | |
| S5 the flux's sum is written in both methods | UNILATERAL | |
| S6 the method is chosen by matching errors | BILATERAL | B-S10 |
| S7 `strip` answers a silent zero | UNILATERAL | |
| S8 a rounds lane's shape for one round | UNILATERAL | |
| S9 face and tips read again; the cause lost by `.ok()` | BILATERAL | B-S11, B-n6 NOTE |
| S10 a refusal borrowed for its type | UNILATERAL | is A-m6 |
| S11 the `work-bound: cap` comment names another refusal | UNILATERAL | in A-m6 |
| S12 stale header | BILATERAL | B-n4 NOTE; is A-n1 |
| S13 two doc sentences disagree | UNILATERAL | is A-n2 |
| S14 a test keeps the name of the old behaviour | UNILATERAL | |
| S15 `KindUnbuilt`'s text misleads a dual's user | BILATERAL | B-S8, B-n3 NOTE |
| S16 a test's doc lists two assertions, its body has one | BILATERAL | B-m2 MINOR; is A-m7 |
| S17 copied oracle literals | UNILATERAL | is A-n8 |
| S18 a place-dependent row runs at the centre alone | BILATERAL | B-n1 NOTE, last sentence |
| S19 a weight justified by a timing | BILATERAL | B-S7; is A-n6 |
| S20 `allow` without its reason | UNILATERAL | |
| S21 an escalation becomes a fall-back, its margin dropped | UNILATERAL | B-n10 (b) has the line, not this fault |
| S22 two branch tests on different readings | BILATERAL | B-m5 MINOR; the cause of A-m1 |

| B style | coding | counterpart |
|---|---|---|
| S1 two spellings of the mean to the pole | BILATERAL | A-S2 |
| S2 a third halving loop | BILATERAL | A-S1 |
| S3 the closed form's slack lives in the quadrature's file | UNILATERAL | |
| S4 two tests of one incidence | BILATERAL | A-S3 |
| S5 a sign taken two ways in one function | UNILATERAL | the cause of B-M1 |
| S6 prose carries the proof of the slack | UNILATERAL | |
| S7 timings with no register | BILATERAL (part) | A-n6, A-S19; B adds "some 220" and "three times the cost" |
| S8 `KindUnbuilt` stands for two causes | BILATERAL (part) | A-S15, which has the scalar's cause only |
| S9 `NotIsoRectangle` has parted from its name | UNILATERAL | near A-S6 |
| S10 routing by a refusal | BILATERAL | A-S6 |
| S11 the tips are read twice | BILATERAL | A-S9 |
| S12 two wrappers to pass two numbers | UNILATERAL | near A-S2 |
| S13 constants with no reason | UNILATERAL | |
| S14 assertions that a looser enclosure meets more easily | UNILATERAL | |
| S15 `rate`, `most` and `size` each mean two things | UNILATERAL | |
| S16 a header sentence is true of the lane only | UNILATERAL | |

## 2. Unilateral findings

A's, not in B:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| A-M1, the band's face is refused by the closed form | MAJOR | code, and claim | yes, `Escalated`, and once a hard `SphereLoop`, where the quadrature answers `Ok` |
| A-m6, the cap's message | MINOR | contract-API | no; the cap was not reached |
| A-n2, `takes_quadrature`'s doc | NOTE | doc | no |
| A-n3, thin near-pole sections at scale 1000 | NOTE | code | yes, 6 of 90 rows |
| A-n7, the README is not touched | NOTE | doc | no |
| A-n8, copied literals | NOTE | test-gap | no |

B's, not in A:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| B-M1, the derivative at the equator | MAJOR | code | yes, wrong values at four κ |
| B-M2, the gap at a vertex | MAJOR | code | yes, enclosures miss by hundreds of widths |
| B-M3, the slack near equal radii | MAJOR | code | yes, enclosures miss by up to 2.53 half widths |
| B-m1, sound edges refused on slender oblates | MINOR | code | yes |
| B-m4, a pad and not a reading | MINOR | contract-API, and claim | no |
| B-n9, the fit's lower bound | NOTE | test-gap | yes, live mutant |

Unmatched rests of bilateral findings, not counted above:

| rest | raised under | class | demonstrated |
|---|---|---|---|
| A-m4: the panel's remainder dropped, and the last jet over half the panel, both survive (B has the first killed, section 4) | MINOR | test-gap | yes |
| A-m4: a second truncation mutant survives, and the fit's upper bound taken from four points | MINOR | test-gap | yes |
| A-n4: the width at which a box stops being measured is nowhere stated | NOTE | doc | no |
| B-n3: the sentence says that only faces of parallels and meridians are measured | NOTE | doc | no |
| B-n7: how much wider: median 1.2 to 3.8 times, at most 258 | NOTE | claim | yes |
| B-n10 (a): a rectangle always read by `over_the_poles` passes every row; and `sense.signed` there has no effect | NOTE | test-gap | yes |

## 3. Severity

**The reports share no MAJOR.** Each MAJOR of either is unilateral. The verdicts differ: A APPROVE-WITH-FIXES, B
NOT-MERGEABLE-AS-IS.

Severity differs in:

- the far flux: MINOR in A (m2), NOTE in B (n1);
- the panel counts: MINOR in A (m5), NOTE in B (n2);
- live mutants of the truncation and of `measure`'s choices: inside a MINOR in A (m4), NOTE in B (n8, n10);
- the timing's register: NOTE in A (n6), style in B (S7);
- the swallowed error: style in A (S9), NOTE in B (n6);
- `KindUnbuilt`'s sentence: style in A (S15), NOTE in B (n3);
- boxes that refuse: NOTE in A (n4), a line of the claims table in B;
- wider `Interval` rectangles: a line of the claims table in A, NOTE in B (n7).

Same severity: A-m1 and B-m5, A-m3 and B-m6, A-m7 and B-m2, A-m4 and B-m3 (MINOR); A-n1 and B-n4, A-n5 and B-n5 (NOTE).

## 4. Contradictions on a fact

1. **Is the remainder tested?** (claim 11) A: "a panel's remainder dropped from the sum" passes every spheroid row, in
   `geom-brep` and `sweep`. B: "the remainder dropped" is killed, by two of those test files alone. If the edits are the
   same, both cannot be true. Neither report gives the edit's text. B also has "the remainder's jet taken at the node"
   killed, and A "the last jet enclosed over half the panel" alive: these are different edits.
2. **Does the slack bound the area?** (claim 4) A: "the area holds in every row", both methods, κ 1, 1.5, 10, 0.1 at `d`
   0.3, 0.99, 0.9999. B-M3: it misses for κ 0.8 to 1.5, at κ = 1 from `d` 0.72 by the quadrature, up to 0.93, the last
   it tables. B says that it holds from 0.95 up and calls 0.3 too low to see it, so the runs do not clash: A sampled on
   both sides of B's range. The conclusions do.
3. **Does every enclosure hold the truth?** (claim 2) A: "held". B: held on the surface, "broken off it" (M2, M3). A does
   not say that it had a loop with an open junction. On faces whose edges lie on the surface they agree.
4. **Was any measure wrong?** A: "No measure that I could produce was wrong". B: two enclosures that miss silently and a
   wrong derivative. A does not say that it read a derivative.
5. **Do the two methods part in value?** (claim 5) A: "No two values parted". B-M2: on a rectangle with a gap the two
   enclosures are disjoint. Different inputs.
6. **Does the band refuse a sound face?** (claim 5) A-M1: yes, by the closed form, for a small cap near the pole at κ ≥ 10.
   B: "held otherwise", on faces "in, under and past the band", and "no wrong refusal" on its 570 faces. B does not say
   whether it had small caps with a tilt near the band.
7. **What the cap's refusal says.** (claim 8) A-m6: "a quadrature input is outside the certified inventory … re-mint a
   missing stored cache". B: "a spheroid's edge whose area integral the panels do not settle". Perhaps the two parts of
   one message, the variant's text and its argument. Neither reached it.
8. **The most panels at 100:1.** A: 343, at the section (π/2, 1e-6). B: 251, at tilt 1.5 and `d` 0.05. Past it, A has 423
   at 300:1, and B 255 at κ = 1000 and "at most 455" to κ = 1e±6. The sections differ, so all may be true; B's figure is
   not the worst inside the range. Time: 0.37 s in A (dev build), under 0.11 s in B (release).
9. **Is the far flux a fault?** Both measure the miss (A 2e-9 to 7e-9 at scale 0.2; B 5e-8 at 30 m, κ 0.1), and both say
   that a closed body's volume is unharmed. A counts claim 4 as broken for it. B says that "this is not an error" under the
   README's definition. Both find the sentence true at the centre or origin only.
10. **How much the straddling panel leaves unstated.** A: at most about 1e-21, worst at κ 100 and `h` 0.1. B: no more than
    1e-16 at `h` 0.2 and κ 100, and about 1e-27 at panels that settle. Different `h`; both say that no enclosure or digit
    is at risk. A calls claim 3 "not settled", B "held but for m5".
11. **From where the fit refuses exact near-pole sections.** A-n3: κ ≥ 30 at scale 1000. B-m1: κ ≥ 1e4. Sizes differ;
    perhaps only apparent. The causes given differ too: a bound that grows with the size (A), a quotient of extremes (B).
12. **Boxes** (claim 7, held in both). A: κ ≥ 10 refuses at 1e-11, and κ 100 in one section at 1e-13. B: 1e-12 holds, and
    1e-10 for κ ≤ 0.1. Compatible but for B's silence on refusals at 1e-12 or below.
13. **How many halving loops.** A: a second one. B: "a third", though it names two. Wording.

They agree on claims 1, 6, 7 and 10; that the loosened row needs 3.33 and passes at 4; that the slack's `4·|κ − 1|` and the
quadrature edge's distance from its circle are unpinned; and that the author's oracle agrees with their own.

## 5. Counts

| | A | B |
|---|---|---|
| findings | 16 (1 MAJOR, 7 MINOR, 8 NOTE) | 19 (3 MAJOR, 6 MINOR, 10 NOTE) |
| bilateral | 10 (0, 6, 4) | 13 (0, 4, 9) |
| of these, in part | 2 (m4, n4) | 3 (n3, n7, n10) |
| unilateral | 6 (1, 1, 4) | 6 (3, 2, 1) |
| unilateral, demonstrated | 2 (M1, n3) | 5 (M1, M2, M3, m1, n9) |
| style items, counted apart | 22 | 16 |
| style, bilateral / unilateral | 11 / 11 | 7 / 9 |
| mutants run | 15 | 20 |
| mutants killed | 6 | 12 |
| mutants surviving | 9 | 8 (one equivalent, by B's word) |

The rows differ. A ran 3 of its mutants against `geom-brep` and `sweep`, and 12 against `geom-brep` alone. B ran its own
against two test files of `geom-brep`, without the unit tests in `src` or `sweep`.

Survivors in both, 5: the rate `4·|κ − 1|`; the quadrature edge's distance from its circle; the truncation's left-out bound;
the latitudes' fall-back; the mean sine off a rectangle. In A only, 4: the panel's remainder; the half-panel jet; the
truncation's pad; the fit's upper bound from four points. In B only, 3: the fit's lower bound; the rectangle's own form; the
mean's sign (equivalent).

**Candidates under rule 6 (a) to (d): four, separate defects**: A-M1, B-M1, B-M2, B-M3. Each is unilateral, MAJOR, of class
code, and demonstrated by execution as its report says. For (e): A says that its context was compacted once and that nothing
was cut short. B says that one off-surface run stopped early on an error of its own script. Neither reports a relaxed method
or a glimpse of the other's findings.

## 6. Where I was unsure

- A-n3 against B-m1: both are sound edges refused by the upper bound of `on_the_spheroid`, and B-m1 also names exact
  sections near a pole. The causes given differ, and neither report shows that one repair would mend both, so they are coded
  as two. As one, in part: A 11 bilateral and 5 unilateral, B 14 and 5.
- A-M1 is class code because the routing is at fault by A's account, though A's heading is a claim that breaks. Read as
  claim only, it would leave the candidates.
- A-m4 matches three findings of B (m3, n8, n10), and is counted once in A and three times in B. That is most of why B has
  more bilateral findings than A.
- Which of A's two truncation mutants (the left-out bound, the pad) is B's `left` cannot be told from the text. One is
  counted as shared.
- A-n4 and B-n7 are bilateral only through lines of the other's claims table, and A-n6, B-n3 and B-n6 only through style
  items. Were those not to count, A would have 8 bilateral and 8 unilateral, and B 10 and 9.
- B-n3 against A-S15: one sentence, two faults in it (out of date for a section; the wrong cause for a dual). Rewriting it
  would likely mend both, hence "part".
- A-n5 against B-n5: charging per panel mends both; charging per edge would mend B's better than A's. Coded as one.
- A-m2 and B-n1 are coded "claim", since both say that no volume is wrong. "Code" is possible for A's.
- A-n7 against B-m4: both concern the README page, but A wants the lane described and B the strip's rule cited. Two.
- B's claim 4 also reports a flux miss at κ = 0.01 that it "did not trace". It has no number or severity, and is not counted.
- Several of A's style items restate its own findings (S10 to S13, S16, S17, S19). They are counted as style all the same.
