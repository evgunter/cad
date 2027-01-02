# Blind coding: reports A and B on PR 12452

Instrument: `DUAL-REVIEW-PROTOCOL.md`, rules 6 and 7. "(part)" means that some of the finding matches and the rest does
not; such a finding counts as bilateral, and its unmatched rest is listed in section 2. Two findings are one defect only
where one repair would mend both. "Demonstrated" is taken from what the report says; nothing was re-run. A's findings are
A-m1 to A-m5 (MINOR) and A-n1 to A-n5 (NOTE). B's are B-1 to B-3 (MINOR) and B-N1 to B-N8 (NOTE). Style items are A-S1 to
A-S14 and B-S1 to B-S8, by the reports' own numbers.

## 1. Correspondence

### Report A (APPROVE-WITH-FIXES)

| A | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| m1 | MINOR | the spans are not always the cheaper reading, and the page says that they are | claim | yes (timed) | BILATERAL (part) | B-N8 **NOTE**: the same sentence, `plane.rs:742` |
| m2 | MINOR | what a failed try costs is not said | claim | yes (timed) | BILATERAL | B's last spec deviation, and its claim 6 (no severity) |
| m3 | MINOR | no row holds the pair whose box leaves open whether the two are one curve | test-gap | yes (mutants 6 and 16 survive) | UNILATERAL | |
| m4 | MINOR | the row that says "over a box" has no box | test-gap | yes ("by reading the values") | BILATERAL | B-3 MINOR, same severity |
| m5 | MINOR | prose left with the old order: `meeting.rs:255`, `plane.rs:620-622` | doc | no (by inspection) | BILATERAL | B-2 MINOR, same severity |
| n1 | NOTE | `took_in` is not lost in practice, so the page warns of a difference that was not produced | doc | yes, for the draws | BILATERAL (part) | B's claim 2 (no severity): the fact, and not the fault |
| n2 | NOTE | "at a point" is a matter of the scalar; `Dual<Interval>` takes the new order, and no row covers it | doc | yes | BILATERAL (part) | B-N4 NOTE, same severity |
| n3 | NOTE | the new fuzz is green under mutants 13 and 15 | test-gap | yes (mutants) | UNILATERAL | near B-N3 (section 7) |
| n4 | NOTE | four conditions or steps can go without a red row (4, 7, 8, 10) | test-gap | yes (mutants) | BILATERAL (part) | B-N1 NOTE, same severity |
| n5 | NOTE | `arc_held_rows::two_arc_held_ellipses_through_one_point_meet` is red in A's build, in both orders | code | yes (a red row) | UNILATERAL | B says that its rows all pass at the head (section 4) |

### Report B (APPROVE-WITH-FIXES)

| B | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| 1 | MINOR | the record holds the route, in its open readings; the body and `curve_pair.rs:80-90` do not say so | claim | yes (9,746 of 30,382 pairs) | UNILATERAL | A's claim 5 says "held" (section 4) |
| 2 | MINOR | three docs still say the old order | doc | no (by inspection) | BILATERAL (part) | A-m5 MINOR, same severity |
| 3 | MINOR | the unit row's "over a box" is over no box | test-gap | no (by inspection) | BILATERAL | A-m4 MINOR, same severity |
| N1 | NOTE | nothing goes red when the shared-end test is dropped, or when the spans are asked twice | test-gap | yes (mutants) | BILATERAL | A-n4 NOTE, same severity (its modes 4 and 10) |
| N2 | NOTE | the new fuzz judges a crossing only where both lobes are deeper than the escalation | test-gap | no (by inspection) | UNILATERAL | near A-S10 and A-S11 |
| N3 | NOTE | the fuzz does not always catch the mutant that it names (4 seeds of 6) | test-gap | yes (mutant, by seed) | UNILATERAL | near A-n3 |
| N4 | NOTE | "at `Dual` nothing moves" holds over `f64` only | claim (the brief's) | no (by inspection) | BILATERAL | A-n2 NOTE, same severity |
| N5 | NOTE | the README leaves out the condition on two curves, `README.md:735` | doc | no (not labelled) | UNILATERAL | near A-S13, same lines |
| N6 | NOTE | an answer can depend on which span is named first | code | yes; "none of it is this PR's" | UNILATERAL | |
| N7 | NOTE | an oracle must read an ellipse arc as it is run, and not as stored | claim (method) | not labelled; met in a run | UNILATERAL | |
| N8 | NOTE | "some tens to hundreds of times as long" is true of one scalar and not of the other | claim | yes (timed) | BILATERAL (part) | A-m1 **MINOR** |

### Style (none carries a severity)

| A style | coding | counterpart |
|---|---|---|
| 1 a measured claim with no register | BILATERAL (part) | B-S4; "one reading can take a minute" (:680) is A's alone |
| 2 three paragraphs to learn which reading runs | BILATERAL (part) | B-S1; the module page's make-up is A's alone |
| 3 one row asserts two things, and has points for boxes | BILATERAL (part) | B-S5, on the boxes only |
| 4 `spans_first` is read twice, for two things | BILATERAL | B-S2 |
| 5 two `why` strings that could drift | UNILATERAL | |
| 6 `shown_two_curves` and `whether_one_left_open` are one match | UNILATERAL | |
| 7 two lines "are not asked" and get `false` | BILATERAL | B-S8 |
| 8 a closure `parted` inside `parted` | UNILATERAL | |
| 9 an empty `Meetings` written by hand again | BILATERAL | B-S3 |
| 10 the fuzz's ellipses are all axis-aligned; its premise is not asserted at a small budget | UNILATERAL | |
| 11 the fuzz's judge re-derives the builder's heights | UNILATERAL | near B-N2 |
| 12 nine lines of page for a three-clause condition | BILATERAL (part) | B-S7; the sentence on `took_in` is A's alone |
| 13 the order's place in the README | UNILATERAL | near B-N5 |
| 14 `at_vertices` beside `at_vertex` | UNILATERAL | |

| B style | coding | counterpart |
|---|---|---|
| S1 the old order is told in several places | BILATERAL | A-S2, A-m5; its own 2 again |
| S2 `spans_first` does two jobs | BILATERAL | A-S4 |
| S3 the same empty answer written by hand | BILATERAL | A-S9 |
| S4 a measured claim with nothing that takes it again | BILATERAL | A-S1; its own N8 in part |
| S5 the name of a test promises what it does not hold | BILATERAL | A-S3, A-m4; its own 3 again |
| S6 the tracker row keeps its question beside its answer | UNILATERAL | |
| S7 a paragraph that argues more than its code | BILATERAL | A-S12 |
| S8 `shown_two_curves` answers false of two lines | BILATERAL | A-S7 |

## 2. Unilateral findings

A's, not in B:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| A-m3, the pair undecided as to being one curve | MINOR | test-gap | yes: mutants 6 and 16 pass the new row and 140 neighbours; 16 is wrong in 307 of 6,422 draws |
| A-n3, the fuzz green under 13 and 15 | NOTE | test-gap | yes: A's own population gives 18 and 2 false clears for them. "The code under it is not this PR's" |
| A-n5, a red row in `arc_held_rows` | NOTE | code | yes, at opt-level 1; red in the old order too, and not looked into |

B's, not in A:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| B-1, the open readings in the record | MINOR | claim | yes; "Nothing live moves" |
| B-N2, the fuzz's coarse crossing | NOTE | test-gap | no |
| B-N3, the fuzz misses its named mutant on some seeds | NOTE | test-gap | yes |
| B-N5, the README's missing condition | NOTE | doc | no |
| B-N6, the order in which spans are named | NOTE | code | yes; the same with the order off |
| B-N7, the `f64` model and an oracle | NOTE | claim (method) | not labelled; no fault in the PR |

Unmatched rests of bilateral findings, not counted above:

| rest | raised under | class | demonstrated |
|---|---|---|---|
| A-m1: a sketch nearly three times slower though the spans answer, and a sibling of the headline sketch that gains nothing; the body's "its time is not in its corners" | MINOR | claim | yes |
| A-n1: that `plane.rs:84-85` warns of something that does not occur | NOTE | doc | yes, for the draws |
| A-n2: the words "at a point" at `plane.rs:89, 740, 744`, and that no row covers `Dual<Interval>` | NOTE | doc, test-gap | yes |
| A-n4: the second direction of the spans' reading (7), and the run kept sealed when it shows nothing (8) | NOTE | test-gap | yes; 7 on the new row alone |
| B-2: `curve_pair.rs:407-410`, when `took_in` is empty | MINOR | doc | no |
| B-N8: about nine times at `Interval`, about twice in the tracker row's table; neither scalar nor build is named | NOTE | claim | yes (the table is the author's) |

## 3. Bilateral headline and severity

**Neither report has a MAJOR, and both give APPROVE-WITH-FIXES.** They share two MINORs at the same severity: the unit row
without a box (A-m4, B-3) and the prose left at the old order (A-m5, B-2). Each has one MINOR that the other lacks: A-m3,
the undecided pair, and B-1, the open readings.

Severity differs in:

- the cost sentence: MINOR in A (m1), NOTE in B (N8), which calls it "fair" at `Sym<Interval>`;
- the cost of a failed try: MINOR in A (m2); in B a spec deviation and lines of claim 6, with no severity;
- `took_in` never lost: NOTE in A (n1), a line of claim 2 in B.

Same severity: A-m4 and B-3, A-m5 and B-2 (MINOR); A-n2 and B-N4, A-n4 and B-N1 (NOTE). A-m4 is marked demonstrated and
B-3 by inspection, on the same reading of `from_f64`.

## 4. Contradictions on a fact

### The cost of the new order

1. **Is anything much slower?** A-m1: "nearly three times slower each time **though the spans answer**" (0.37 to 0.43 s
   for 0.12 to 0.15, run four times). B, claim 6: "No pair found that is much worse". B's is a report of what it found,
   over pairs at `Interval` and 17 at `Sym<Interval>`; A's is a drive. B drove "a half ellipse on its chord" too, and
   gives no times for its drives. *Settles it:* A's sketch (`along = (1, 0.3 + s)`, factor 1.7, ±1e-5 and ±1e-3) timed
   in both orders in one release binary on a quiet machine, with the corner pairs timed by themselves.
2. **What does a failed try cost?** A-m2: "costs up to 5 to 8 s at `Sym<Interval>`", "29.7 s for 22.4, 27.5 for 21.8,
   17.1 for 13.5, 6.9 for 5.0", worst ratio "0.36 s for 0.015". B: "A failed try costs little", "1.3 s of 94 s over the
   five pairs that it did not settle", and at `Interval` "about 3 %". B had one pair of A's kind, "50.3 s for 39.4", and
   on a second run "71.3 for 74.9, so that is the machine's noise". A says "an addition of seconds and not a blow-up", so
   the split is on size. A's 6,526 draws against B's five pairs is a likely cause. *Settles it:* A's four pairs and B's
   one, the try timed alone, repeated, in release.
3. **Do two ellipse arcs that share both ends gain?** A-m1: a "close sibling of the PR's headline sketch" "gains nothing"
   (6.4 to 7.9 s for 6.3 to 7.6), its time in the spans' own reading. B: the saving is "largest where two ellipse arcs
   share both ends at `Sym`: 0.1 s for 144.8 in one pair". Both can be true, of different pairs; A too has 0.02 s for
   6.25 at ±1e-7. B drove none of these. *Settles it:* A's sketch and B's pair in one binary, by width of box.
4. **Is "some tens to hundreds of times" true at `Sym<Interval>`?** A-m1 denies it as a general claim. B-N8: "the sentence
   is fair there", with "one gained nothing" of 17. *Settles it:* the same runs, and whether the sentence is of a typical
   pair or of every pair.
5. **The spike's 22 s for 18.** No contradiction. A: its own spike took "3.0 to 3.3 s by either order, so I did not
   reproduce" it. B: "NOT SETTLED", with "an earlier pair of runs took 22 s for 21" from the body. Neither ran the
   author's. *Settles it:* the author's spike, repeated in both orders.

### The open readings in the record

6. **Is the record the same by either route?** A, verdict: "the record is whole"; claim 5: "held", "receipts the same".
   B-1: the body's "A pair's log holds its answer and not its route" "is not true of the readings left undecided": 9,746
   of 30,382 pairs leave more of them with the order on, "3 to 88", and 50 leave fewer. A compared receipts, `Meetings`
   and replays, and does not say that it counted the open readings of a pair's log. B finds the same receipts, `Meetings`
   and replays. So both can be true of what each compared, and A's words are wider than its comparison. *Settles it:* the
   undecided readings in the log of `InOnePlane::meet` on A's population, in both orders.
7. **Is anything open where an answer stands?** A, of the guided replay: "where it answers, its rows are `f64`'s one for
   one … with nothing open". B: of the loops that validate, 138 of 5,774 at `Interval` and 8 of 140 at `Sym<Interval>`
   have "one reading open", the same in both orders. A's replays are of few sketches, so both can be true.
   Also A-m3 and claim 3 speak of "two curves" said "with nothing open" under mutants 5 and 16, where the spans answer;
   by B-1 about a third of such answers leave more open than the carriers'. "Nothing open" may mean
   `EdgePairPose::OneCurve` alone. *Settles it:* B's loops with one reading open, with that reading named, and A's
   definition of "open".
8. They agree on the consumer. A-m3: "a clear pair keeps no open reading" in `profile`. B-1: `profile::meeting::read`
   "drops what a clear pair left open".

### The unit row without a box

9. **How far does the gap go?** The fact is agreed. A-m4: "At boxes with width it is held by nothing in the tree". B-3: "No
   row in `geom-brep` compares the two answers over a box that has width". A's scope is the wider, and B does not say
   that a row elsewhere does it. A says of the claim "It is true", and B that the two answers "agree". *Settles it:* a
   search of `profile`'s rows for one that compares the two orders.

### `Dual<Interval>`

10. **Does anything move there?** B-N4: "'At `Dual` nothing moves' holds over `f64` only", by reading; `Dual<Interval>` is
    under its "read only". A-n2: it "takes the new order", and there "1,948 whole answers, derivatives included, were the
    same and 1,288 stayed open". Agreed on the order; on the answer B's heading reads as if something moved, and A
    measured that nothing did. *Settles it:* A's run, if it is accepted; B has none against it.
11. **Did the PR say so?** A, spec deviations: "Not reported: … `Dual<Interval>`". B-N4: "The body names `f64` and `Probe`,
    and so is right". Both can be true: the body is silent and not wrong. A also faults the docs' "at a point", and B
    does not. *Settles it:* the body and `plane.rs:89, 740, 744`.

### The pair left open as to being one curve

12. **Are the tests enough for the condition?** B, rubric: "Each condition that moves an answer has a row that goes red".
    A-m3: a weaker condition (ask wherever the two are not shown *one*) passes every row it ran, and is wrong in 307 of
    6,422 draws. Both find that dropping the condition altogether turns the new row red. B did not run the weaker one, so
    its sentence is wider than its table. *Settles it:* mutant 16 on the rows that B ran.
13. **Are the spans asked first of such a pair?** B, claim 3: "Near twins and circles stored as ellipses, over boxes whose
    members are one curve at some and two at others, are in the table above (3,049 asked first)". A, claim 3: each pair
    that the spans answered "is of two curves at every drawn member", and in "all 249 whose members differ … the carriers
    answer and leave `EdgePairPose::OneCurve` open". Read literally, B's sentence has the spans asked of pairs that the
    condition should keep from them, and B-N5 says that arcs "not shown to be of two curves are not". It more likely
    gives the count for the whole family. Both hold the claim. *Settles it:* of B's 3,049, how many have members of both
    kinds; any at all would be a fault in `shown_two_curves`.

### Others

14. **Does the new fuzz go red when the rest of a leg is unread?** A-n3: "Red … (14, as its doc says)". B-N3: "red on 4
    seeds of 6" for the second leg, 6 of 6 for the first, and one unseeded run of each passed. A names neither seed nor
    leg, so both can be true. A-n3's title says "one of three mutants" and its text has two red (11, 14) and two green.
    *Settles it:* mode 14 over B's seeds.
15. **Is the frozen head green?** A-n5: a row of `arc_held_rows` is red, at opt-level 1. B: "At the head itself, all pass:
    76 in `geom-brep`", from `in_one_plane_rows`, `beside` and `plane`, built unoptimised. B does not name
    `arc_held_rows` among its rows, so both can be true. *Settles it:* that row at the head, at both levels, or its CI
    result.
16. Apparent only. On `took_in`, both found that the spans clear no pair where the carriers took something in. A-n1 finds
    the page's warning needless, and B-2 asks that the field's own doc carry it as well: the fact is one, and the repairs
    pull apart. Counts of draws, clears and false clears under mutants differ with the populations.

They agree that no pair was cleared that crosses, that no `Meetings` and no replay differs between the orders, on who reads
`took_in`, on the callers of `InOnePlane`, and that `f64` and `Probe` keep the old order. Each has sketches with a
smooth joint that do not build at their nominal, and neither replayed the body's own first sketch.

## 5. Tally, rule 6 (a) to (e)

**No candidate.** Neither report raises a MAJOR, so (a) fails for every finding, and (b) to (d) are not reached.

For (e), what the orchestrator has to weigh; it is not decided here. Neither report says that its review was interrupted,
that its method was relaxed, or that it saw the other's findings.

- A: "Cut short: one cost run on pairs that share both ends ended without its tally", and "several hours went to waiting
  for the build slot".
- B: "Cut short: no drive of mine has two ellipse arcs that share both ends". It "waited 87 minutes for the build slot and
  gave up", so four sketches were "never compiled". Two seeds of its two-orders run, and one later run, were stopped.
- A built at opt-level 1 with debug assertions, and B unoptimised. Neither says that this was allowed or asked.

## 6. Counts

| | A | B |
|---|---|---|
| findings | 10 (0 MAJOR, 5 MINOR, 5 NOTE) | 11 (0 MAJOR, 3 MINOR, 8 NOTE) |
| bilateral (MAJOR, MINOR, NOTE) | 7 (0, 4, 3) | 5 (0, 2, 3) |
| of these, in part | 4 (m1, n1, n2, n4) | 2 (2, N8) |
| unilateral (MAJOR, MINOR, NOTE) | 3 (0, 1, 2) | 6 (0, 1, 5) |
| unilateral, demonstrated | 3 | 3 (1, N3, N6) |
| style items, counted apart | 14 | 8 |
| style, bilateral / unilateral | 7 / 7 | 7 / 1 |
| mutants run | 15 (modes 1 to 11 and 13 to 16) | 11 (10 in the table, and both legs' rests together, in N3) |
| mutants red | 7 (1, 2, 3, 5, 9, 11, 14) | 9 (the second leg's rest by the new fuzz on 4 seeds of 6, and by three older rows) |
| mutants surviving | 8 (4, 6, 7, 8, 10, 13, 15, 16) | 2 (no shared end; asked again) |

The old order is counted as a mutant in both. A's mode 12 is a timing mode and is left out.

The rows differ. A ran the new row under 1 to 10, 140 rows of its neighbours under 4, 6, 8 and 16, all of `curve_pair::`
under 16, and the new fuzz under 11 and 13 to 15. B ran `in_one_plane_rows`, `beside`, `plane`, `profile`'s library rows
and two slow rows of the fuzz. So A's 7 and 10 survive the new row alone, and 13 and 15 the new fuzz alone; A's own
population catches 13 and 15.

Survivors in both, 2: the shared-end test dropped (A's 4) and the spans asked twice (A's 10). In A only, 6: 6, 7, 8, 13, 15
and 16. In B only: none. Red in both by description: the order off, the scalar, the kind, the two curves, and the rest of a
leg unread. A's "no points told" (9) and B's "one shared vertex of two told" are near, and not the same.

## 7. Where I was unsure

- A-m1 against B-N8: both fault one sentence, but A says that it is false at `Sym<Interval>` and B that it is fair there
  and wrong at `Interval`. A sentence that gave scalar, build and exceptions would mend both; B's wording alone would not
  mend A's. As two, A would have 6 bilateral and 4 unilateral (2 MINOR), and B 4 and 7.
- A-m2 is bilateral only through a spec deviation of B's that has no severity, and B asks for the figure in the tracker row
  where A asks for it in the code's account. Were that not to count, A would have 6 and 4. B's counts would not change.
- A-n1 is bilateral only through a fact in B's claim 2, in which B finds no fault; one repair would mend nothing in B. By
  the repair test alone it is unilateral, and A would have 6 and 4. With m1, m2 and n1 all recoded, A would have 4
  bilateral and 6 unilateral (3 MINOR, 3 NOTE), and B 4 and 7.
- A-n2 against B-N4: A faults the docs and the missing row, and B only the brief. Coded as one, since both are the fact
  that `Dual<Interval>` takes the new order. As two, A would have 6 and 4, and B 4 and 7.
- A-n3 against B-N3: both say that the new fuzz is weak against mutants, but of different ones. A wider population mends
  A's, and more effort or fixed seeds B's. As one, A would have 8 and 2, and B 6 and 5.
- B-N2 against A-S10 and A-S11, and B-N5 against A-S13: the same fuzz and the same README lines, with other faults. Were
  they to match, B would have 7 bilateral and 4 unilateral.
- B-1's class: "claim" since what it would mend is the body and a module doc. It could be "contract-API", as B says that
  "the next caller that shares ends would split on them". The tally does not change, since it is a MINOR.
- A-m1's class could be "code", if the slower sketch is taken as the fault and not the sentence; A-n5's could be
  "test-gap". The tally does not change.
- A-m4 is demonstrated by A's label ("by reading the values"). By rule 6(d) it would be by inspection, as B has it.
- B-N7 finds no fault in the PR. Left out, B would have 10 findings and 5 unilateral.
- A-S1 to A-S3 and B-S1, B-S4 and B-S5 repeat the report's own findings, in whole or in part, and are counted only as
  style.
