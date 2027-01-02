# Blind coding: reports A and B on PR 12425

Instrument: `DUAL-REVIEW-PROTOCOL.md`, rules 6 and 7. "(part)" means that some of the finding matches and the rest does
not; such a finding counts as bilateral, and its unmatched rest is listed in section 2. Two findings are one defect only
where one repair would mend both. "Demonstrated" is taken from what the report says; nothing was re-run. A's findings are
A-m1 to A-m5 (its MINOR 1 to 5) and A-n1 to A-n8 (its NOTE 1 to 8). B's are B-m1 to B-m4 and B-n1 to B-n9, its own labels.
A's style items keep their numbers, as A-S1 to A-S10. B's have none, and are numbered here in report order, B-S1 to B-S8.

## 1. Correspondence

Both reports are of head `1364ca2c734f`.

### Report A (APPROVE-WITH-FIXES)

| A | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| m1 | MINOR | at `DualInterval`, the area's **value** of a face with an edge aslant leaves out `slack.area`, and the truth stands outside | code | yes (measured) | UNILATERAL | near B-m3 and B-n5 (sections 4 and 7) |
| m2 | MINOR | values at `f64` and `Interval` moved, and the body does not say so | claim | yes | BILATERAL | B-m4 MINOR, same severity |
| m3 | MINOR | the sense, the axis and the centre can be broken with every row of the new suite green | test-gap | yes (mutants) | BILATERAL | B-m1 MINOR, same severity |
| m4 | MINOR | `with_the_rate_of` is `SpanLocate::read_exactly`, and the gate's exception is not needed | contract-API | yes (replaced, rows pass) | BILATERAL (part) | B's claim 6 and B-S1, **no severity** |
| m5 | MINOR | DL1 does not license leaving the rule's error out of an enclosure | doc | no (by inspection) | BILATERAL (part) | B-m2 MINOR, same severity |
| n1 | NOTE | `with_no_lane` lets a construction select by whether a scalar carries a tangent, against DL5.3 | contract-API | no (by inspection) | UNILATERAL | |
| n2 | NOTE | `Sym<Dual64>` is shut out of `curved_face*` | contract-API | yes | BILATERAL | B-n4 NOTE, same severity |
| n3 | NOTE | `HALVINGS`' comment is false on very long shapes | doc | yes (a port) | BILATERAL | B-n2 NOTE, same severity |
| n4 | NOTE | no row holds `CLEAR` | test-gap | yes (mutants) | BILATERAL | B-n8 NOTE, same severity |
| n5 | NOTE | "found by that question alone, at every ε" is not so far past: the one-loop face meets another refusal first | doc | yes | UNILATERAL | |
| n6 | NOTE | the rows at tier 3 accept any refusal | test-gap | yes | BILATERAL | B-n3 NOTE, same severity |
| n7 | NOTE | the rule's work is charged to no budget | code | no (by inspection) | UNILATERAL | |
| n8 | NOTE | the enclosure row allows a miss of 1e-13, and no row holds the truth in the enclosure | test-gap | no (by inspection) | UNILATERAL | |

### Report B (APPROVE-WITH-FIXES)

| B | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| m1 | MINOR | the tests hold no rate of the place or axis, no `AGAINST` face, no backward edge beside an aslant one, no second loop | test-gap | yes (mutants) | BILATERAL (part) | A-m3 MINOR, same severity; the backward edge in A's claim 10 |
| m2 | MINOR | the text leans on "a dual certifies nothing" for more than DL1 says | doc | no (by inspection) | BILATERAL (part) | A-m5 MINOR, same severity |
| m3 | MINOR | the truth stands outside a `DualInterval` **rate** where an edge is off its place by part of the band, and the module does not say so | code (the repair asked for is a sentence) | yes (measured) | UNILATERAL | near A-m1 (sections 4 and 7) |
| m4 | MINOR | the body does not say that main's values moved | claim | yes | BILATERAL | A-m2 MINOR, same severity |
| n1 | NOTE | past 1000:1 oblate the area's rate in the ratio loses its digits | code | yes | UNILATERAL | |
| n2 | NOTE | `HALVINGS`' comment is wrong on a prolate spheroid | doc | yes (a port) | BILATERAL | A-n3 NOTE, same severity |
| n3 | NOTE | the refusals at tier 3 are not asked what they are | test-gap | no (by inspection) | BILATERAL | A-n6 NOTE, same severity |
| n4 | NOTE | `Sym<Dual<_>>` is shut out of every curved face | contract-API | yes (compile probe) | BILATERAL | A-n2 NOTE, same severity |
| n5 | NOTE | for an aslant face a dual's value is the rule's and not the plain run's bits, which parts from DUAL-DESIGN | contract-API | no (by inspection) | UNILATERAL | A's claim 4 reads the contrary (section 4) |
| n6 | NOTE | the wide rates at `DualInterval` reach further than the row says | claim | yes | UNILATERAL | |
| n7 | NOTE | an edit to `rule.rs` alone does not run the five rows that hold the rates until the night | test-gap | no (by inspection) | UNILATERAL | |
| n8 | NOTE | `CLEAR` is held by no row between 3 and 8 | test-gap | yes (mutant) | BILATERAL | A-n4 NOTE, same severity |
| n9 | NOTE | a real face is refused as `SenseContradicted` | code | yes; cause not traced | BILATERAL (part) | A's claim 1, last paragraph, **no severity** |

### Style (none carries a severity)

| A style | coding | counterpart |
|---|---|---|
| S1 two spellings of "this value, that tangent" | BILATERAL (part) | B's claim 6; its own m4 again |
| S2 `face` is a second copy of `spheroid_face_rounds` | UNILATERAL | B's rubric praises a copy taken out (section 4) |
| S3 the bound speaks of spheroid edges on every surface's door | BILATERAL | B-S1 |
| S4 `with_no_lane(ruled).flatten()` | BILATERAL | B-S4 |
| S5 "never calls either closure" is held by underscores alone | UNILATERAL | |
| S6 two `HALVINGS` | BILATERAL | B-S6 |
| S7 the mutants in the doc comments are prose | UNILATERAL | |
| S8 the body's "in every parameter" | BILATERAL | B-m1; its own m3 again |
| S9 `carried.rs`'s note on `Round::great` and `dual.rs` do not name each other | UNILATERAL | |
| S10 `certified_again`'s inverse of a conic | UNILATERAL | |

| B style | coding | counterpart |
|---|---|---|
| S1 a spheroid's detail is a bound on every curved face | BILATERAL | A-S3; in part A-m4 |
| S2 `by_plane` is described as what it is not for a meridian | UNILATERAL | |
| S3 a third fixture of planes cutting a stretched sphere | UNILATERAL | |
| S4 `with_no_lane(ruled).flatten()` | BILATERAL | A-S4 |
| S5 `reads_by_quadrature` is asked more than once of one face | BILATERAL (part) | A's claim 7 |
| S6 two `HALVINGS` | BILATERAL | A-S6 |
| S7 `with_the_rate_of` does not carry a poisoned value into the tangent | UNILATERAL | |
| S8 `a_dual_measures_a_spheroid_cut_aslant` holds the area's rate against the same rule's values | UNILATERAL | |

## 2. Unilateral findings

A's, not in B:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| A-m1, the aslant area's value without its slack | MINOR | code | yes, a measured wrong enclosure at three ratios, by 2.2e-9 at 0.1 |
| A-n1, `with_no_lane` against DL5.3 | NOTE | contract-API | no |
| A-n5, the one-loop sentence | NOTE | doc | yes, at 3000 ε at each ratio, and at 90 ε at 0.1 |
| A-n7, no budget | NOTE | code | no |
| A-n8, the enclosure row | NOTE | test-gap | no |

B's, not in A:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| B-m3, a rate outside its enclosure in the band | MINOR | code | yes, six of some 4,000 enclosures, by 28 widths in the case quoted; ε = 1e-9 alone |
| B-n1, digits lost past 1000:1 oblate | NOTE | code | yes; "no regression", but for a lune |
| B-n5, an aslant face's value is another number | NOTE | contract-API | no; "latent" |
| B-n6, the width of the rates | NOTE | claim | yes; "no finding against the PR" |
| B-n7, the slow rows | NOTE | test-gap | no |

Unmatched rests of bilateral findings, not counted above:

| rest | raised under | class | demonstrated |
|---|---|---|---|
| A-m4: the door exists already, needs no new bound, and every row passes with it | MINOR | contract-API | yes |
| A-m5: nothing enforces "far under the rounding" for a box, whose panels are chosen at its middle | MINOR | doc | no |
| B-m1: the second loop on not read; one older row kills it | MINOR | test-gap | yes (mutant) |
| B-m2: `Real::left_out` says the same of a dual on main already | MINOR | doc | no |
| B-n9: a circle through the south pole, at every ratio, and one random face | NOTE | code | yes |

## 3. Bilateral headline and severity

**Neither report has a MAJOR, and both give APPROVE-WITH-FIXES.** Both open their summary with "The rates are right." They
share three MINORs at the same severity: the tests leave out the frame and the sense (A-m3, B-m1), the body is silent that
main's values moved (A-m2, B-m4), and DL1 is asked to carry too much (A-m5, B-m2). Each has one MINOR that the other does
not raise, and both are of an enclosure in the band: the value in A-m1, the rate in B-m3.

Severity differs in:

- the exception in the gate for the tangent set by hand: MINOR in A (m4), a line of claim 6 and style in B;
- the face refused as `SenseContradicted`: NOTE in B (n9), a line of claim 1 in A;
- the body's "in every parameter": style in A (S8) as well as inside A-m3, inside a MINOR in B (m1);
- the edge's direction: inside a MINOR in B (m1), a line of claim 10 and of the rubric in A;
- the edges classified once more at a dual: a line of claim 7 in A, style in B (S5).

Same severity: A-m2 and B-m4, A-m3 and B-m1, A-m5 and B-m2 (MINOR); A-n2 and B-n4, A-n3 and B-n2, A-n4 and B-n8, A-n6 and
B-n3 (NOTE).

## 4. Contradictions on a fact

1. **Can the truth stand outside a `DualInterval` enclosure: of the rate?** **A direct contradiction as worded.**
   A, claim 2: "the rate held, the value broken (MINOR 1). At points the truth is in every rate's enclosure."
   B-m3: "The truth stands outside a `DualInterval` rate where an edge is off its place by part of the band", with the
   flux's rate "read as `[−0.8332164934796, −0.8332164934737]`" where it "is `−0.8332164933099`".
   A's list of what it drew (claim 1) names no edge off its place within the band, and its one probe in the band
   (`review/off_band.py`) reports areas alone, so A's sentence may be true of its faces and too wide as written.
   *Settles it:* B's face (sines −0.3 to 0.6 over 1.1, ratio 1.5, a side `3e-10` off the centre, ε = 1e-9) read once at
   the head and held to A's oracle; and whether both oracles mean the same truth for an edge in the band.
2. **The same question, of the value.** **Different faces, and both can be true.**
   A-m1: "`by_the_rule` does not [add `slack.area`], and for an edge aslant its value is the area"; the truth is outside by
   2.2e-9, 3.7e-11 and 1.4e-12. A adds: "The flux of the same face does add its slack".
   B-m3: "The value's enclosure holds the truth at the same face, by the strip that `Stretch::slack` adds."
   B's side is a plane beside the centre, and its example is the flux; A's edge is a plane leaning 1.3, and its number is the
   area. B's wider words are limited: "no miss outside the band" (claim 2) and "565 faces of 565 outside the band"
   (claim 4). So B does not report having looked at an aslant area in the band, and does not deny A-m1.
   *Settles it:* whether `rule.rs:231-245` adds the area's slack, by reading, and A's cap at ratio 0.1 run once.
   Taken together, the reports say that in the band the value can miss on an aslant face's area and the rate can miss on a
   side near a meridian. Neither says whether the rate misses on A's cap.
3. **Has the hand-set tangent a door already?** **They agree that the exception can go, and differ on whether the door exists.**
   A-m4: "`EdgeRule::with_the_rate_of` is `SpanLocate::read_exactly`"; "It is a method of a supertrait of `Decide`, so
   `measure` can call it with no new bound"; "every row passes, the bit-for-bit one included".
   B, claim 6: "there is a way with no exception. A door beside `Real::meet_readings`, in `dual.rs`, which is already 'one's
   value, the other's tangent', **would be** in the gate's home and ask no new bound of thirty signatures."
   B speaks of a door to be made, or of `meet_readings` as its model ("which is already" can be read of either), and never
   names `read_exactly`. The verdicts on the claim differ too: "broken" in A, "true" in B, though A also says that the gate's
   reason "is true of the code as it stands".
   *Settles it:* read `geom-core/src/spline/locate.rs:309-320` and `dual.rs:1549-1558`, and make A's replacement with the
   gate's exception removed. B-S7 (a poisoned value not carried into the tangent) should be asked of `read_exactly` as well:
   A says that the two "have one body", so it may share the fault.
4. **Is a dual's value the plain run's, bit for bit, on every face?** A, claim 4: "held at both duals on every face read,
   against `f64` and `Interval` of this head". B, claim 4, limits this to "every face that the closed form reads", and B-n5
   says that on an aslant face the two "agree and [are] not one bit for bit". A's own m1 shows other numbers than the
   certified quadrature's on aslant faces, so A's sentence is likely of closed-form faces. *Settles it:* one aslant face at
   `Interval` by the certified quadrature and at `DualInterval`, compared in bits.
5. **Did the moved values move for the better?** A-m2: of 67 held to the oracle "26 came nearer the truth and 41 did not".
   B-m4: "the head is the better one in the band … and the same elsewhere … So it is an improvement". The sizes differ as
   well: at most 2.1e-11 in A, `6e-10` in B, both on slivers. *Settles it:* A's 41 by size, and by whether an edge is in the
   band; if all are roundings, both hold.
6. **What changed in the older rows** (claim 9). A: "Each change is the bound, `a_cut_spheroids_body` apart, which gains a
   row, and `carried.rs`'s own test, which follows the meridian's new frame." B: "Read whole: each is the bound alone."
   *Settles it:* the diff of those two files.
7. **Is a wide box ever read?** A, claim 2: read "at widths from 1e-13 to 3e-10" (169 of 300), and one of 400 wider ones,
   "one parameter, 1.7e-4 wide". B: "At 1e-10 and wider every one of these faces refuses … so wide boxes do not arise."
   B's sentence is of its own 73 faces, and its conclusion is general. *Settles it:* A's one face.
8. **The walk at its full depth.** A-n3: a great circle takes 426 panels at 3e7 and "720 from 1e8 on", and claim 3 has "720
   at any ratio". B-n2: "some 1,000 panels" on "a circle through the pole", and claim 3 has "some 1,015 at any ratio". Both
   are ports, and the circles may differ. At 1e6 they agree (346, 348). The onsets (1e8 in A; "about `4e7` to `7e7`" in B)
   are compatible, since A gives nothing between 3e7 and 1e8. *Settles it:* a count inside the kernel on both circles.
9. **The rule's own error** (claim 2). A: "at most 5e-22 of the value's scale and 1.2e-20 of a rate's" (270 circles, 1e-3
   to 1e3). B: `9e-20` for the value, `2.2e-19` and `2.5e-18` for rates (550 circles, 1e-6 to 1e6). Ranges and scales
   differ, and both put it under the rounding. *Settles it:* B's worst circle in A's script.
10. **The worst error of a rate** (claim 1). A: 9.5e-14 of the face's size within a unit of the origin, 8.3e-9 at 1e5. B:
    `1.3e-12` near the origin, `4e-10` on a sliver of 1e-5, `2e-8` at 5,000. A also drew slivers to 1e-5, but gives the
    area's rate alone. Both say "held". *Settles it:* B's sliver in A's oracle.
11. **Is the one-loop sentence true** (claims 8 and 11)? A-n5: not at 3000 ε. B holds claim 8 "as the body says it" and
    claim 11 with another clause open; the one distance that it names is 12 ε, where A also finds the sentence true. An
    omission, and not a denial.
12. **Is a copy added or taken out?** A-S2: `face` "is a second copy of `aslant.rs`'s `spheroid_face_rounds`". B's rubric:
    "the shared `measured` takes out a copy". Both can be true of different copies. *Settles it:* reading the two functions.
13. **May a construction choose by the scalar?** A-n1 holds that the tree says not to ask it (DL5.3). B-S1 takes it as the
    way of the tree: "The choice is of the scalar, as `left_out` and `meet_readings` are". A reading, and not a measurement.
    *Settles it:* DL5.3's words.
14. Apparent only. With the question off, A has the one-loop row "red" at three ε where B has the face "pass" at all three:
    a face let through is the row gone red. A has `CLEAR` green at 2 where B's range starts at 3: B tried 3 and 1 (killed),
    and not 2.

They agree that the rates are right to 100:1, that main's are wrong on many of the same faces, that the head is right where
the surviving mutants are wrong, that the sense and axis mutants survive geom-brep's and the cut body's rows, that the
centre's is caught by `a_dual_measures_a_spheroid_cut_aslant`, and that no caller takes a dual's enclosure as certain.

## 5. Tally, rule 6 (a) to (e)

**No candidate.** Neither report raises a MAJOR, so (a) fails for every finding, and (b) to (d) decide nothing.

For the record, the two unilateral MINORs by the same words:

| | (a) unilateral, raised as MAJOR | (b) class | (c) dedup | (d) by execution |
|---|---|---|---|---|
| A-m1 | unilateral; **not MAJOR** ("Not a MAJOR, since no caller reads a `DualInterval` area as certain") | code | one defect | yes, a measured wrong value |
| B-m3 | unilateral; **not MAJOR** | code, or doc by the repair it asks for | one defect | yes, a measured wrong value |

For (e), what the orchestrator has to weigh. Neither report says that it was interrupted, cut short or relaxed in its method,
or that it saw the other's findings. A says that it did not read the PR's other reviews, and that the PR had no comments when
its body was read again. B says nothing on the point. Whether the briefs were alike cannot be seen from here.

## 6. Counts

| | A | B |
|---|---|---|
| findings | 13 (0 MAJOR, 5 MINOR, 8 NOTE) | 13 (0 MAJOR, 4 MINOR, 9 NOTE) |
| bilateral (MAJOR, MINOR, NOTE) | 8 (0, 4, 4) | 8 (0, 3, 5) |
| of these, in part | 2 (m4, m5) | 3 (m1, m2, n9) |
| unilateral (MAJOR, MINOR, NOTE) | 5 (0, 1, 4) | 5 (0, 1, 4) |
| unilateral, demonstrated | 2 (m1, n5) | 3 (m3, n1, n6) |
| style items, counted apart | 10 | 8 |
| style, bilateral / unilateral | 5 / 5 | 4 / 4 |
| mutants named in the report | 17 | 16 |
| mutants red in some row that was run | 13 | 13 |
| mutants surviving every row that was run | 4 (sense, axis, `CLEAR` at 4 and at 2) | 3 (sense, axis, `CLEAR` at 3) |

The mutants are the coder's count from the text. A states "16 mutants on the first and 5 or 6 on the others"; on the first
suite 14 can be named (9 red in claim 10, "the ends or the height" taken as two and the edge's direction included; 3 in m3;
2 in n4), which leaves 2 without a name. The other 3 are the tier 3 question turned off in three ways. B states no total: 5
are in m1's table, 9 are killed in claim 10, 1 is in n8, and 1 is the question turned off.

Red by another suite than the new one: the centre (both reports, by sweep), the edge's direction (both, by older rows), and
the second loop (B, by one older row). On the new suite alone A has 5 survivors besides the edge's direction.

The rows differ. A ran the new suite, two older spheroid suites, and the cut-body and hole suites of sweep. B ran all 44
`spheroid_face` rows of geom-brep, slow ones included, and for the sense mutant sweep's other 44 `spheroid` rows.

Survivors in both, 2: the sense and the axis. `CLEAR` was lowered in both, to different numbers.

## 7. Where I was unsure

- **A-m1 against B-m3.** Both are an edge off its place in the band, outside a `DualInterval` enclosure, and both say that
  the text names only the rule's own error (A: "This is another term"; B: it "names the one error that does not matter and
  not the one that does"). They are coded as two, since adding `slack.area` mends the value and leaves the rate, whose strip
  has a zero tangent by B's account. But the repair that B asks for is a sentence, and one sentence on the band could answer
  B-m3 and A's complaint of the body. As one, each report would have 9 bilateral and 4 unilateral, and no unilateral MINOR.
- **A-m1 against B-n5.** If a dual took the certified quadrature's value and only the rate from the rule, that one repair
  would mend both. The narrower repair of A-m1 would not mend B-n5. As one (MINOR and NOTE), each would have 9 and 4.
  With B-m3 joined as well, A would have 9 and 4, and B 10 and 3.
- **A-m4 against B's claim 6.** Bilateral only through a line of B's claims and a style item, neither with a severity. A
  demands that the door in place be used; B says that a way exists. Were that not to count, A would have 7 bilateral and 6
  unilateral (2 MINOR), and A-S1 would be unilateral (4 / 6 in style). B's counts would not change.
- **B-n9 against A's claim 1.** A has "a face of one loop aslant that holds both poles", B a face whose circle passes through
  the south pole. The refusal is the same, but the shape may not be, and A gives no severity. As unmatched, B would have 7
  and 6.
- A-n4 and B-n8 are one gap, though A tried 4 and 2 on the new suite and B 3 on 44 rows.
- A-n8 is near B-m3, since a row that held the truth in the enclosure could have shown it. They are two repairs.
- A-m3 and B-m1 are coded as one each, though each holds several gaps; B's second loop is the only part without a match.
- Classes: A-m2 and B-m4 ("claim") could be "doc". A-m4 could be "code". A-n1 and B-n5 ("contract-API") could be "claim".
  B-m3 could be "doc". None touches the tally, as nothing is a MAJOR.
- A-S1, A-S8 and part of A-S2 repeat the report's own findings, and are counted only as style.
