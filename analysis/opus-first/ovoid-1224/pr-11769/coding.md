# Blind coding: reports A and B on PR 11769

Instrument: `DUAL-REVIEW-PROTOCOL.md`, rules 6 and 7. "(part)" means that some of the finding matches and the rest does
not; such a finding counts as bilateral, and its unmatched rest is listed in section 2. Two findings are one defect only
where one repair would mend both. "Demonstrated" is taken from what the report says; nothing was re-run or judged for
truth. A's findings are A-J1 (MAJOR), A-m1 and A-m2 (MINOR) and A-N1 to A-N7. B's are B-m1 to B-m5 (MINOR) and B-n1 to
B-n7. Style items keep their own labels, A-S and B-s.

## 1. Correspondence

### Report A (NOT-MERGEABLE-AS-IS)

| A | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| J1 | MAJOR | `meet` says "no meeting" with nothing open over a box where every member crosses; a drawn ci row goes red in about half of its draws (cause given: `window.rs:635`, untouched by the PR) | code | yes (seeds on base and head; a pair made by hand) | UNILATERAL | B says the contrary (section 4, 1) |
| m1 | MINOR | the body claims an effect that the drive's scalar, `Sym<Interval>`, already had at the merge-base | claim | yes, for the row's own pair | UNILATERAL | B's claim 2 has a consistent measurement, and draws nothing from it |
| m2 | MINOR | "an undecided chord stays on the record" is pinned by no row | test-gap | yes (surviving mutant) | BILATERAL | B-m2 MINOR, same severity; B-s10 |
| N1 | NOTE | the changed expectation is right and its words are not: not "the line's end alone", and a run did join | doc, and claim | yes | BILATERAL (part) | B-m4 **MINOR** |
| N2 | NOTE | the verdict log moved in nearly every `f64` reading, and the body does not say so | claim | yes | BILATERAL | B-m1 **MINOR** |
| N3 | NOTE | the chord is asked even where the other span does not hold the end, so a pair that is clear leaves `EndChord` open | code | yes | BILATERAL | B-n3 NOTE, same severity |
| N4 | NOTE | one name is given with the reading open, and topo's reader drops the escalation | contract-API | yes (the reader by inspection) | BILATERAL | B-m3 **MINOR** |
| N5 | NOTE | the filed row's "that decides that the two spans cross" is false: four signs alike, spans apart | doc | no (arithmetic) | BILATERAL | B's claim 8, first bullet (no severity) |
| N6 | NOTE | the proposal's signed distances are rounded at a point scalar, and an end in the band leaves its sign open | doc | no | BILATERAL (part) | B's claim 8, third bullet (no severity) |
| N7 | NOTE | the seven-row and one-row counts in the first work row are of an older scratch tree | doc | no | UNILATERAL | near B-s15, another row and another measurement |

### Report B (APPROVE-WITH-FIXES)

| B | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| m1 | MINOR | the verdict record moved at `f64` in nearly every pair, and the body does not say so | claim | yes | BILATERAL | A-N2 **NOTE** |
| m2 | MINOR | "an undecided chord stays on the record" is pinned by nothing run | test-gap | yes (surviving mutant) | BILATERAL | A-m2 MINOR, same severity |
| m3 | MINOR | the name on an undecided chord is taken as decided by a reader that drops the record; in six readings a flag that the base raised is gone | contract-API | yes (the reader by reading) | BILATERAL (part) | A-N4 **NOTE** |
| m4 | MINOR | the changed row's comment is true of one order only | doc | yes | BILATERAL | A-N1 **NOTE** |
| m5 | MINOR | the changed row's new answer leaves `MeetRead::OverGap` open, and neither row nor body says so | claim | yes | UNILATERAL | |
| n1 | NOTE | in a general frame the new answers arrive only for boxes under about 3 ε | claim | yes | UNILATERAL | |
| n2 | NOTE | two spans of one line: the box lists the ends, every member lists the run alone | code | yes | BILATERAL | A's claim 2, "a run's ends listed over the box and not at the member" (no severity) |
| n3 | NOTE | the chord is read whether or not the end is on the other span; nothing pins either way | code | yes | BILATERAL | A-N3 NOTE, same severity |
| n4 | NOTE | the spline walk reads an end on its own span too, and has no tracker row | code | no | UNILATERAL | A's claim 7 says only that the walk is untouched |
| n5 | NOTE | the spec's Done-when is narrowed | claim | no | BILATERAL | A's "Spec deviations" (no severity); they differ on whether it was reported (section 4, 3) |
| n6 | NOTE | a line that clears the arc by less than its box's width stays undecided | code (B: no defect) | yes | UNILATERAL | |
| n7 | NOTE | the filed row's input table is as stated, so far as seen | none (a confirmation) | in part | UNILATERAL | near A-m1, which confirms one line of it at `Interval` |

### Style (none carries a severity)

| A style | coding | counterpart |
|---|---|---|
| S1 the module's first bullet still says "on both spans" | UNILATERAL | near B-s3 and B-s4, the same stale premise at other lines |
| S2 `a_candidate_with_no_window…` drives ends through `Found::read` | BILATERAL | B-s8 |
| S3 the start rule is held twice in `span.rs` | BILATERAL | B-s2 |
| S4 `EndCandidate`'s `bool` is branched on at every use | BILATERAL | B-s5 |
| S5 the message "left open" on a line that asserts a meeting | UNILATERAL | |
| S6 the profile row's widths are at `Interval` alone | UNILATERAL | |

| B style | coding | counterpart |
|---|---|---|
| s1 `read` and `read_end` are near twins | UNILATERAL | near A-S2 |
| s2 the start rule is spelled three times | BILATERAL (part) | A-S3, which has two of the three |
| s3 `curve_pair.rs:2131`, a stale premise | UNILATERAL | near A-S1 |
| s4 `Meeting::point`'s doc, a stale premise | UNILATERAL | near A-S1 |
| s5 `of_second: bool` | BILATERAL | A-S4 |
| s6 `feet` returns candidates | UNILATERAL | A's rubric says that `feet` drops the name, another point |
| s7 three things named `read` in ten lines | UNILATERAL | |
| s8 a row feeds ends through the old door | BILATERAL | A-S2 |
| s9 the new row passes `&[]` for `vertices` | UNILATERAL | |
| s10 the chord row asserts the name and never the record | BILATERAL | A-m2 MINOR |
| s11 `ends_read` copies the first lines of `closed` | UNILATERAL | |
| s12 `own_end`'s precondition is unstated | UNILATERAL | |
| s13 `EndChord` now carries two questions | UNILATERAL | |
| s14 `pose.rs:885` states the rule without its condition | UNILATERAL | |
| s15 the filed row contradicts itself; its measurement has no home | UNILATERAL | near A-N7 |
| s16 the order of verdicts depends on which span holds the end | UNILATERAL | near A-N2 |
| s17 the README page says nothing of the rule | UNILATERAL | |

## 2. Unilateral findings

A's, not in B:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| A-J1, a wrong "no meeting" with nothing open, and a ci row red by draw | MAJOR | code | yes |
| A-m1, the drive already had the effect claimed | MINOR | claim | yes |
| A-N7, stale counts in the first work row | NOTE | doc | no |

B's, not in A:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| B-m5, the changed row's answer leaves `OverGap` open | MINOR | claim | yes |
| B-n1, the reach is narrower in a general frame | NOTE | claim | yes |
| B-n4, the walk has the same fault and no row | NOTE | code | no |
| B-n6, clearance under the box's width is undecided | NOTE | code | yes |
| B-n7, the input table confirmed | NOTE | none | in part |

Unmatched rests of the findings coded in part, not counted above:

| rest | raised under | class | demonstrated |
|---|---|---|---|
| A-N1: the body's "It still joins no run" is false; only the row's direct call of `run_joins` is | NOTE | claim | yes |
| A-N6: the signed distances of ends are themselves rounded at a point scalar | NOTE | doc | no |
| B-m3: in six readings the base set `undecided` and the head does not | MINOR | contract-API | yes |
| B-s2: a third spelling, in `closed`'s arm for named vertices | style | code | not said |

B's claim 8 also has, with no severity and not counted: tangency, two ellipses with four roots, the root's boxes still
being consumed, the gap as the only guard at a point scalar, and shallow crossings left out of the measurement. A has
none of them.

**Tally candidates, rule 6 (a) to (e): one, A-J1.** (a) Unilateral and MAJOR. (b) Code. (c) One defect as A tells it, by
`window.rs:635`; seed `0x3ed9…` stays red with that line changed, and A calls it another kind with no cause found, so it
may be a second defect under the one heading. (d) By execution: a red ci row and a measured wrong value. (e) Neither
report says that it was cut short, given a relaxed method, or had a glimpse of the other. A stopped `probe_sym` at 75
pairs, for slowness. The orchestrator should weigh that A puts the cause in code that the PR does not touch, and says
that at `Sym<Interval>` the wrong answer is there at the merge-base; at plain `Interval` A says that the PR removes the
open reading beside it. B has no MAJOR, so it gives no candidate.

## 3. Severity disagreements on bilateral findings

| defect | A | B |
|---|---|---|
| the verdict log moved | NOTE (N2) | MINOR (m1) |
| the changed row's words | NOTE (N1) | MINOR (m4) |
| a name given with the reading open, and dropped by a reader | NOTE (N4) | MINOR (m3) |
| the four signs do not prove a crossing | NOTE (N5) | no severity (claim 8) |
| an end in the band has no decided side | NOTE (N6) | no severity (claim 8) |
| a run's ends listed over the box only | no severity (claim 2, "benign") | NOTE (n2) |
| the Done-when narrowed | no severity (spec deviations) | NOTE (n5) |
| the chord row asserts no record | inside MINOR (m2) | MINOR (m2), and style (s10) |

Same severity: A-m2 and B-m2 (MINOR), A-N3 and B-n3 (NOTE). Where both give a severity and differ, B's is the higher.
The verdicts go the other way, on A-J1 alone.

**Headline.** The reports share no blocking defect. The leading shared finding is the unpinned chord record, MINOR in
both. A's one blocking finding is absent from B, whose claims 2 and 5 say that no such case was found.

## 4. Contradictions of fact, claim by claim

1. **Claim 2, every member; and claim 5.** A: broken. A box answers "no meeting" with nothing open where all members
   cross, or where members refuse. B: held as far as tested; "none with nothing open that a member answers otherwise,
   none a member refuses", and "Disagreements all carry an open reading or `undecided`". The populations differ, and so
   may the set: A's pair was *answered* at the base, with readings open, while B's 15,400 are answers that the base
   *refused*. B's sentence on disagreements is wider than that set, and does clash.
2. **Is the ci suite green at the head?** (claim 9) A: the drawn row is red at 10 of 20 seeds in a row at ε 1e-9, and
   the base at none. B: the whole ci suite passed at ε 1e-9, and `quiet` passed it too; B names no seed and no red of
   that row. A says that its own run and the body's were lucky draws. B's three surviving mutants were also run on
   `curve_pair`'s rows, which by A hold this row: several green draws together would be unlikely at A's rate (the
   coder's inference). B does not say whether a seed was fixed.
3. **Was the narrowed Done-when reported?** (spec) A: the split is disclosed in the body, "the edit of the criterion is
   not". B: "reported by the PR", "declared in the body and in the row". They may mean different things by it.
4. **What the chord-record mutant turns red** (claims 4, 9). A: one red of 688, J1's row, at a seed red without the
   mutant. B: it survives everything. Reconciled if 2 is; both conclude that nothing pins it.
5. **Which sentence of the body is untrue.** A: "No answer was wrong" is not so, since the base's answer was wrong with
   a reading open beside it. B quotes the same sentence and faults only what it leaves out (the verdicts).
6. **Does the change do what it says?** A-m1: at the drive's scalar the pair was already clear. B's verdict: it "does
   what it says where it matters". The measurements agree: B found no difference between base and head at
   `Sym<Interval>` in 549 readings.
7. **`Sym<Interval>`** (claim 2). A: 75 random pairs without a contradiction, then clean wrong answers on a pair made by
   hand, at base and head. B: held, "`Sym` thinly", with no check against members. A gap in B, no clash of
   measurements.
8. **Claim 8.** A: "not settled". B: "mostly held; not settled where it says 'not worked out'". They agree on the
   counterexample, so the difference is one of label.
9. Apparent only:
   - The share of `f64` readings whose log moved is 99.3% in A (at each of three ε) and 79,922 of 80,000, or 99.9%, in B
     (at 1e-9 alone). The draws differ.
   - The boxed crossing at ±1e-6: A reads it as a crossing at `Sym<Interval>` and undecided at `Interval`; B-n7 has it
     undecided through `profile`, and does not name the scalar.
   - The chord row: A calls it sharp, B says that it asserts too little. A's m2 grants B's point.

They agree on claim 1 (answers, names, order and escalations the same at `f64`; the verdicts not), on claim 3 with the
same two shapes by order, and on claims 4, 6 and 7.

## 5. Counts

| | A | B |
|---|---|---|
| verdict | NOT-MERGEABLE-AS-IS | APPROVE-WITH-FIXES |
| findings | 10 (1 MAJOR, 2 MINOR, 7 NOTE) | 12 (0 MAJOR, 5 MINOR, 7 NOTE) |
| bilateral (MAJOR, MINOR, NOTE) | 7 (0, 1, 6) | 7 (0, 4, 3) |
| of these, in part | 2 (N1, N6) | 1 (m3) |
| unilateral (MAJOR, MINOR, NOTE) | 3 (1, 1, 1) | 5 (0, 1, 4) |
| unilateral, demonstrated | 2 (J1, m1) | 4 (m5, n1, n6; n7 in part) |
| style items, counted apart | 6 | 17 |
| style, bilateral / unilateral | 3 / 3 | 4 / 13 |
| mutants run | 8 | 6 (one of them the body's first) |
| mutants red | 5 | 3 |
| mutants surviving | 3 | 3 |

Five of the seven pairs are finding against finding: m2/m2, N1/m4, N2/m1, N3/n3 and N4/m3. The other two on each side
(A-N5 and A-N6; B-n2 and B-n5) match a passage of the other report that carries no severity.

Survivors in both, 2: the chord's escalation dropped (`chord_off_record`, `quiet`), and the chord asked only where the
other span holds the end (`asked_only_where_on`, `lazy`). In A only: `chord_off_carrier`. In B only: `both`. A counts
`chord_off_record` as surviving though J1's row was red over the 688, being red at that seed without it. A ran 345 rows
for each mutant, and all 688 of `curve_pair::` for two; B ran 1,868 for each, and the whole ci suite for `quiet`. A ran
none of the body's four mutants, and B only the first.

## 6. Where I was unsure

- A-N5, A-N6, B-n2 and B-n5 are bilateral only through passages with no severity. Were those not to count, A would have
  5 bilateral and 5 unilateral findings, and B 5 and 7.
- A-J1 holds two things: the wrong answer and the red row. A gives them one cause for most seeds, so they are one here.
  Class "code"; the red row alone would be test-gap.
- A-N4 against B-m3: A's reader is `meet_unlogged` and B's `meet_unlogged_past`, both in `census/curved.rs`. Taken as
  one path. "contract-API" is the coder's choice; "code" would do as well. Neither report states a class.
- A-N3 against B-n3: A's case is a short boxed line at `Interval`, B's an arc with near ends at `f64`. The same lines
  are cited and the same change of code would close both, so they are one.
- A-S1 against B-s3 and B-s4: one stale premise at three places. A asks for the other places to be looked at, but names
  neither of B's. Coded unilateral, since each sentence needs its own repair. As one class, A's style would be 4 / 2 and
  B's 6 / 11.
- A-m1 against B-n1: both say that the gain is smaller than the body lets one think, A by scalar and B by frame. Coded
  as two.
- B-n7 finds no fault, and B-n6 says that it is no defect. Both are counted because B numbers them as NOTEs.
- B's verdict says that one sentence of the *body* is false in its letter ("record"), while B-m1 and its rubric give
  that wording to the *brief*. Coded by B-m1, as an omission of the body.
