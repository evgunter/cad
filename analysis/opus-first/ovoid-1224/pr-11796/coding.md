# Blind coding: reports A and B on PR 11796

Instrument: `DUAL-REVIEW-PROTOCOL.md`, rules 6 and 7. "(part)" means that some of the finding matches and the rest does
not; such a finding counts as bilateral, and its unmatched rest is listed in section 2. Two findings are one defect only
where one repair would mend both. "Demonstrated" is taken from what the report says; nothing was re-run. A's findings are
A-M1 to A-M5 (MINOR, by A's own labels: **"M" is not MAJOR**) and A-N1 to A-N9 (NOTE). B's are B-1 to B-7 (MINOR) and B-N1
to B-N7 (NOTE). A numbers its style items S1 to S17; B's have no numbers, and are numbered here in report order.

## 1. Correspondence

### Report A (APPROVE-WITH-FIXES)

| A | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| M1 | MINOR | no row holds the corner's root (`roots_from`); the row that says it does stays green without it | test-gap | yes (mutants) | BILATERAL | B-1 MINOR, same severity |
| M2 | MINOR | the smooth-joint refusal's words are given to loops whose curves cross again elsewhere | contract-API | yes | BILATERAL | B-4 MINOR, same severity |
| M3 | MINOR | six marks and notes link the row that the PR closes | doc | no (by inspection, `git grep`) | BILATERAL | B-6 MINOR, same severity, the same six places |
| M4 | MINOR | four more things have no row that goes red: the cap, the size of `near`, the far ends read first, the carriers' reading at `f64` | test-gap | yes (mutants) | BILATERAL (part) | B-7 MINOR (`near`), B-N3 **NOTE** (far ends), B-1 MINOR and B-N5 **NOTE** (`f64`); the cap has none |
| M5 | MINOR | the module doc of `plane.rs` names `apart_past_ends` where the code calls `parted_past_ends` | doc | no (by inspection) | BILATERAL | B-S3 (**style**, no severity) |
| N1 | NOTE | a refused pair costs about ten times more, in a debug build | code | yes | BILATERAL (part) | B's claim 3 (no severity) |
| N2 | NOTE | a shallow corner's own crossing can stand far along the legs, and reads as the corner | code | yes (40 digits) | UNILATERAL | B's claim 4 says otherwise (section 4) |
| N3 | NOTE | two newly clear pairs, 1 km out, that A could not settle | code | measured, not settled | UNILATERAL | near B's claim 1 (section 7) |
| N4 | NOTE | the carriers' own oddities, unchanged by the PR: order, pose, two lines that cross 90 ε on, `EndOff` | code | yes | BILATERAL (part) | B's claim 7 (no severity), order and reversal alone |
| N5 | NOTE | where the new readings lean on PR 11769's reading of a window; the arc of nearly a whole turn, now excused over a box | code | in part (one measurement) | BILATERAL | B-N7 NOTE (the leaning), B-N4 NOTE (the arc), same severity |
| N6 | NOTE | `own_ends_clear` and `Joined` are stricter than the body says is needed | claim | yes (under M4) | UNILATERAL | B-N3 says the contrary of the first (section 4) |
| N7 | NOTE | the body's sentence on what is still refused is loose for one row of its table | claim | no | UNILATERAL | |
| N8 | NOTE | the brief names a DESIGN clause that does not exist | doc (the brief, not the PR) | no (`git grep`) | UNILATERAL | |
| N9 | NOTE | A's first oracle looked for a crossing only beside a corner | method, not the PR | n/a | UNILATERAL | B tells the like of its own judge (section 7) |

### Report B (APPROVE-WITH-FIXES)

| B | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| 1 | MINOR | the rows for the corner's root stay green with it off or broken | test-gap | yes (mutants) | BILATERAL | A-M1 MINOR, same severity; its `f64` part is A-M4's fourth bullet |
| 2 | MINOR | a smooth run-on whose second leg is short is refused though its legs part, far past "some 100 ε in radius" | code | yes | UNILATERAL | A's claim 2 says "held" (section 4) |
| 3 | MINOR | "which no closed profile can hold" is not so: a loop of three segments holds one | claim (with a refusal of a valid pair behind it) | yes | UNILATERAL | |
| 4 | MINOR | the smooth refusal's new words are untrue of the loops that mostly reach it at a run-on | contract-API | yes | BILATERAL | A-M2 MINOR, same severity |
| 5 | MINOR | the census now refuses shallow corners that it cleared, on a curved face above all; not said | code | yes, "on the shared reading, not on a body" | UNILATERAL | A's claim 4 says otherwise (section 4) |
| 6 | MINOR | "*Not yet*" points at the row that the PR closes | doc | yes ("by search") | BILATERAL | A-M3 MINOR, same severity |
| 7 | MINOR | a guard of the parted reading can be dropped, answers become false, and no row goes red | test-gap | yes (mutants) | BILATERAL (part) | A-M4 MINOR, second bullet, and only for the size of `near` |
| N1 | NOTE | the body's counts are of lines and arcs alone; with ellipse arcs a refused fold that parts is common | claim | yes | UNILATERAL | |
| N2 | NOTE | `a_corner_that_is_refused_has_a_far_end_in_the_band` draws no short leg by a long arc, and takes a new seed each run | test-gap | no (it passed) | UNILATERAL | |
| N3 | NOTE | `own_ends_clear` can be dropped and no row goes red | test-gap | yes (mutant) | BILATERAL | A-M4 **MINOR**, third bullet |
| N4 | NOTE | an arc 0.16 ε short of a whole turn newly answers clear over a box; no defect | code | yes | BILATERAL | A-N5 NOTE, second bullet, same severity |
| N5 | NOTE | the slender arc's row asserts `is_ok() \|\| !NonSimple` | test-gap | no (its mutant is in B-1) | BILATERAL | A-M4 **MINOR**, fourth bullet; A-S2 (**style**) |
| N6 | NOTE | the differential's shares of refusals stand though refusals fell | test-gap | no (by inspection) | UNILATERAL | |
| N7 | NOTE | the spans' reading does not lean on PR 11769's window; `roots_from` does | code | no | BILATERAL | A-N5 NOTE, same severity |

### Style (none carries a severity)

| A style | coding | counterpart |
|---|---|---|
| S1 the "Red … where" that is no longer true | BILATERAL | B-S1, B-1; its own M1 again |
| S2 `got.is_ok() \|\| !matches!(…)` | BILATERAL | B-N5, B-S1; its own M4 again |
| S3 the refusal-to-`Meetings` literal, twice | UNILATERAL | |
| S4 "a meeting at a shared vertex", four closures | UNILATERAL | |
| S5 `plane.rs:74` names the wrong function | BILATERAL | B-S3; its own M5 again |
| S6 `shown`, `positive` and `plane.rs:573` | UNILATERAL | near B-S5 (section 7) |
| S7 the measurements in the comment on `PARTED_VISITS` | BILATERAL | B-S7 |
| S8 the body's cost figures have no register | BILATERAL (part) | B-S7 ("about 30 ms"); the body's figures are A's alone |
| S9 the joint of about 100 ε has no open row | UNILATERAL | near B-2 (section 7) |
| S10 links to a row by path from code | BILATERAL | B-6; its own M3 again |
| S11 `closed_or_parted` uses a record that it drops | UNILATERAL | |
| S12 `runs` calls `far()` twice; the sign of `over` | UNILATERAL | |
| S13 `own_ends_clear` presented as a shortcut | UNILATERAL | B-N3 finds the same words right (section 4) |
| S14 `what_the_spans_answer_parts_for_good` draws no ellipse | UNILATERAL | |
| S15 256 readings in the row, 4,096 in the reader | UNILATERAL | |
| S16 the ending chosen by one far flag | BILATERAL | B-4; its own M2 again |
| S17 the body's "No answer it gave … has moved" | UNILATERAL | |

| B style | coding | counterpart |
|---|---|---|
| S1 (Q3) three rows whose stated red is not red | BILATERAL | A-S1, A-S2, A-M1; its own 1 again |
| S2 (Q7) `roots_from` and `named_in` for very little | UNILATERAL | A-M1 weighs the same fact the other way (section 4) |
| S3 (Q5) promised and not done: `plane.rs:69-76`, `plane_differential.rs:875`, `validate.rs:299-310`, README 575 | BILATERAL (part) | A-M5 and A-S5 (`plane.rs`), A-M2 (`validate.rs`); the other two places are B's alone |
| S4 (Q1) one quadratic written twice in `pose.rs` | UNILATERAL | |
| S5 (Q1) `shown` beside `attempt` | UNILATERAL | near A-S6 |
| S6 (Q4) `validate.rs:708`, the doc of `smooth`, is stale | UNILATERAL | |
| S7 (Q6) measured numbers with no register | BILATERAL | A-S7, A-S8; `beside.rs:556` is B's alone |
| S8 (Q7) one share for both legs | UNILATERAL | its own 2 again |
| S9 (Q2) `leave_apart`'s doc | UNILATERAL | |
| S10 (Q8) `pose.rs`'s module docs are too long | UNILATERAL | |

## 2. Unilateral findings

A's, not in B:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| A-N2, a corner's own crossing far along the legs | NOTE | code | yes, 40 digits; A holds the answer right |
| A-N3, two unsettled clears | NOTE | code | measured, not settled; "In neither does anything cross" |
| A-N6, two conditions stricter than said | NOTE | claim | yes; "Sound, and at the band's edge" |
| A-N7, a loose sentence of the body | NOTE | claim | no |
| A-N8, a clause id in the brief | NOTE | doc | no |
| A-N9, A's first oracle | NOTE | method | n/a |

No MINOR of A's is unilateral.

B's, not in A:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| B-2, a short second leg | MINOR | code | yes, through `Profile::validate` at 1e-6, four ellipses |
| B-3, a closed profile that holds the excluded corner | MINOR | claim | yes, one loop given; 11, 15 and 29 refused pairs in 300,000 loops a tolerance, shared with B-2 |
| B-5, the census refuses more | MINOR | code | yes, on `apart_past_ends`; no body and no `topo` row |
| B-N1, folds with an ellipse arc | NOTE | claim | yes, 71 of 700 judged part |
| B-N2, a row that cannot meet B-2, on a new seed each run | NOTE | test-gap | no |
| B-N6, the differential's shares | NOTE | test-gap | no |

Unmatched rests of bilateral findings, not counted above:

| rest | raised under | class | demonstrated |
|---|---|---|---|
| A-M4: `PARTED_VISITS` cut from 4,096 to 16, every row green | MINOR | test-gap | yes |
| A-M4: skipping the far ends moves 2 of 3,000 answers | MINOR | test-gap | yes; B-N3 found none moved |
| A-N1: the before and after of one pair (14 to 26 ms, then 139 to 153 ms), and boxed 0.5 to 0.6 s | NOTE | code | yes |
| A-N4: two lines that cross 90 ε on, cleared by the carriers; `EndOff` at `f64` alone; a lens with two answers by order | NOTE | code | yes |
| A-N5: `closed_or_parted` is opened by what the windows held | NOTE | code | no |
| B-1: `plane_differential.rs:417` named as a second row that cannot go red; the angle at no turn (mutant 4) | MINOR | test-gap | yes |
| **B-7: the far part of `b` against the near part of `a` (`beside.rs:228`), dropped: 15 more clears, the 14 judged all false** | MINOR | test-gap | yes |
| B-7: the cross check with two shared vertices (`beside.rs:241`), dropped: 1 more, false | MINOR | test-gap | yes |
| B-7: that `near` doubled gives 3 false clears (A has only that the rows stay green) | MINOR | test-gap | yes |

## 3. Bilateral headline and severity

**Neither report has a MAJOR, and both give APPROVE-WITH-FIXES.** They share the untested corner's root, the smooth
refusal's words and the six stale links, each MINOR in both. All five of A's MINORs have a counterpart in B, one of them in
part and one only as style; three of B's seven have none in A. A says of M1: "A stricter reader could rank M1 as blocking.
I did not".

Severity differs in:

- `own_ends_clear` without a row: MINOR in A (part of M4), NOTE in B (N3);
- the slender arc's assertion: MINOR in A (part of M4) and style (S2); NOTE in B (N5), and inside its MINOR 1;
- the module doc's wrong name: MINOR in A (M5) and style (S5); style in B (S3);
- the cost of a refused pair: NOTE in A (N1), a line of claim 3 in B;
- the carriers' dependence on order and reversal: NOTE in A (N4), a line of claim 7 in B.

Same severity: A-M1 and B-1, A-M2 and B-4, A-M3 and B-6, A-M4 and B-7 for what they share (MINOR); A-N5 with B-N4 and
B-N7 (NOTE).

## 4. Contradictions on a fact

1. **Does the PR move any answer of the shared census reading (`apart_past_ends`)?**
   - A, claim 4: "`apart_past_ends` on 7,034 of my pairs gives the same answer with the condition and without, in both
     directions (3,275 apart, 3,759 not)".
   - B-5: "Where `topo` gives no plane (edges on a curved face), the walk has no side to read there, so the answer goes
     from apart to not shown. Over my hard draw 60 of 14,693 went so at 1e-6 and 110 of 7,330 at 1.37e-12; at `f64` none
     did where a plane is given. Over a box of ±1e-3 ε at 1e-9, 12 of 216 did with no plane, and 5 of 216 with one".
   - As general statements they conflict: A's is "none moves", B's is "some do, one way". As measurements both can be
     true. A does not say whether it gave the call a plane, at which scalar it read, or at which ε. If A gave a plane and
     read at `f64`, its result is B's own "none did where a plane is given". If A gave no plane, or read over a box, the
     two disagree, unless A's draw is only milder. A's comparison is the condition on against off; B does not say what
     its "before" is.
   - A's result does not refute B-5, since B names cases and A names none of that kind. Neither ran `topo`, so neither
     shows that a body's answer moves.
   - What would settle it: (i) read A's call for the plane, scalar and ε; (ii) replay B's
     `review/cases/census-no-plane-1e-6.txt` (line 2 first) and `census-boxed-1e-9.txt` with the condition on and off;
     (iii) run A's 7,034 with no plane, and over a box; (iv) find which callers in `topo` pass no plane, and run its rows.
   - What B claims is also double: of 58 judged, 26 "were false before … so the new condition is right", and 32 "part for
     good and are now refused".
2. **Does reading the far ends first (`own_ends_clear`) change an answer?**
   - A-M4: "It is not only 'the cheaper thing to find': 2 of 3,000 pairs are then answered that the head refuses, both
     parting at 10.02 ε to 10.10 ε". B-N3: "nor does any answer of 40,000 change: it looks to be a saving and no
     condition."
   - A shows an existence and B an absence, over another draw, so A's two pairs decide it if they are real. Settle by
     replaying them with the call dropped. It bears on A-N6 and A-S13.
3. **Is what is refused refused for the PR's reason?** (claim 2)
   - A: "held … of 217 simple closed loops at 1e-9, 216 validate, and one is refused at its junction's turn as before. A
     triangle with a short side I did not draw by itself." B: "broken, by findings 2 and 3. On lines and arcs drawn as the
     PR draws them it holds".
   - A names the gap that B's cases fall in, and B's table is at 1e-6, so A's numbers do not contradict B's; its "held"
     does. Settle by replaying two rows of B-2's table and B-3's loop.
4. **How far from its vertex can the crossing of a newly clear corner stand?** (claim 4)
   - A-N2, of three lenses newly clear: "the two carriers change side once near each vertex, between 7e4 ε and 7e5 ε, at
     20 ε, and between 260 ε and 2,600 ε along". B: "where both have run `over` within the escalation of the end, a
     crossing is within the escalation of it. No newly clear pair crosses."
   - B's sentence may be about distance across the legs, or only about what the condition admits; A's is about distance
     along them. A calls the clear "the right topology", so the answer is not in dispute, but the argument is. Settle by
     putting `c6017`, `c592` and `c7603` through B's judge.
5. **Do `Sym<Interval>` and `Interval` agree?** (claim 9) A: the four scalars "give the same answer on each of the first
   77 loops at 1e-9". B: in two runs cut short "the few that differed were refused by `Interval` and answered by `Sym`".
   Loops against pairs, so both can be true; B's cases are not cited by file. Settle by replaying them.
6. **Are the rows green at the head?** A-M1: `two_arc_held_ellipses_through_one_point_meet` "fails as on main" at 1e-9.
   B: "All are green at 1e-9 with no mutant", of the rows that it lists. A ran all of `curve_pair::` and B a part, so both
   hold if that row is outside B's sets. Settle by its module.
7. **What is `roots_from` worth?** A-M1: "The change is not dead", 69 of 9,000 boxed readings. B-1 and B-S2: 9 and 7 of
   5,000, "very little". The rates are about 0.8 and 0.2 in 100 over different draws and boxes. The judgement differs, and
   not a fact.
8. **How a new answer depends on pose** (claim 7, "held" in both). A: 0 of 9,000 by order; 3 at `f64` and 1 boxed of 1,500
   by pose, "all at 1.37e-12 and the band's edge". B: none swapped or mirrored; 8 run backwards and 5 moved, of 8,212,
   "each at an end off its carrier or by rounding far out". The causes differ; the pairs may too.
9. **The slowest reading.** A: 139 to 153 ms at `f64` and 0.5 to 0.6 s boxed. B: "The slowest took 139 ms in my build".
   Different draws; B does not name its scalar. Neither checked the body's 33 ms.
10. Apparent only.
    - A-M2 has 2 of 250 loops at 1e-9 that cross and get the words, and B-4 has 243 of 243 judged run-ons: the first is a
      share of all loops drawn, the second of refused run-ons.
    - B-4 finds that every refused run-on at 1e-9 crosses or comes back, and B-2 that short ones at 1e-6 are refused though
      they part. Both are B's, of different draws and ε.
    - The census's walk in place of the line reds "14 rows and more" in A and nine in B: the row sets differ.
    - The arc of nearly a whole turn is "the excuse of" an open row in A-N5, and "No defect of this PR's" in B-N4. Both
      say that `f64` answered it so before.

They agree that no false clear was found that the PR brings (each with a few far-out pairs set apart), that no loop
validates that should not, that the cap falls back to the refusal, that no answer of the carriers' moved, that no rounding
is charged, that five rows hold the `Joined` condition, and that claim 10 is broken in part.

## 5. Tally, rule 6 (a) to (e)

**No finding meets (a).** Neither report raises a MAJOR, so there is no candidate by the rule's words. The three unilateral
MINORs and the unmatched guard of B-7 are set against the rest of the rule for the orchestrator's use; no re-ranking is
proposed.

| | (a) unilateral, and raised as MAJOR | (b) class | (c) dedup | (d) by execution |
|---|---|---|---|---|
| B-2 | unilateral; raised as MINOR: not met | code | one defect; B-S8 is the same | yes: valid joints refused through `Profile::validate` |
| B-3 | unilateral; raised as MINOR: not met | claim as raised (excluded); code if read as the refusal behind it | apart from B-2 by cause; the loop counts are shared | yes: one loop, and counts |
| B-5 | unilateral; raised as MINOR: not met | code | one defect | yes on the shared reading; not on a body; contested by A's claim 4 |
| B-7, its guard at `beside.rs:228` | the finding is bilateral in part, this rest is B's alone; raised as MINOR: not met | test-gap | one with its second guard, if one set of rows would hold both | yes in that a mutant gives false clears; it survives, and no row was shown gone red |

(e), for the pair as a whole, is the orchestrator's to weigh. A: the container "restarted once and took the first run of
the population with it", and "one mutant run of 45 minutes wrote nowhere … and was run again"; it stopped its four-scalar
run at 77 loops because it was slow. B: "A restart of the container stopped my processes once and nothing was lost", two
first builds were cut short, one of them "a 2 s check that I ran outside the build slot by mistake", and it cut two `Sym`
runs short. Neither says that its review was ended early, that its method was relaxed, or that it saw the other's findings.

## 6. Counts

| | A | B |
|---|---|---|
| findings | 14 (0 MAJOR, 5 MINOR, 9 NOTE) | 14 (0 MAJOR, 7 MINOR, 7 NOTE) |
| bilateral (MAJOR, MINOR, NOTE) | 8 (0, 5, 3) | 8 (0, 4, 4) |
| of these, in part | 3 (M4, N1, N4) | 1 (7) |
| unilateral (MAJOR, MINOR, NOTE) | 6 (0, 0, 6) | 6 (0, 3, 3) |
| unilateral, demonstrated | 3 (N2, N3, N6; N3 not settled) | 4 (2, 3, 5, N1) |
| tally candidates | 0 | 0 |
| style items, counted apart | 17 | 10 |
| style, bilateral / unilateral | 7 / 10 | 3 / 7 |
| mutants run against the rows | 13 | 19 |
| mutants red | 6 (1, 3, 4, 11, 12, 20) | 7 (2, 6, 10, 13, 16, 18, 21) |
| mutants surviving | 7 (2, 5, 6, 7, 8, 9, 14) | 12 (1, 3, 4, 5, 7, 8, 11, 12, 15, 17, 20, 22) |

A's run with both readings off (25) is a combination, red in the row of M1, and is not counted; A speaks of a switch "of 14
mutants" and names 13 besides it. The rows differ: A ran eight sets under each mutant, and all of `curve_pair` and
`profile` under 5; B ran three sets, and two more under eight of its mutants. Both ran mutants at 1e-9, B some at the other
two as well.

Survivors in both, 6, matched by description (A's number, B's): the root off (5, 1), the two roots swapped (6, 5), the
naming (7, 3), the corner's reading at `f64` (8, 15), the own ends (2, 8), `near` larger (14 by ten, 17 by two). In A only,
1: the cap (9). In B only, 6: the angle at no turn (4), a meeting on the other side (7), `beside` meetings (11), a fault
read as a refusal (12), and the two guards (20, 22). Red in both, 4: no `Joined` condition (1, 2), its sign (11, 16), a
refusal's found meetings (3, 10), the walk for the line (4, 13).

## 7. Where I was unsure

- **A-M4 against B-7.** They share only the size of `near`. B-7's headline, a guard whose loss gives false answers, is not
  in A, and rows for `near` would not hold it. Were B-7 coded unilateral, B would have 7 and 7, with four unilateral
  MINORs; A's count would not change, since M4 still matches B-N3 and B-1. The tally would not move: it is MINOR.
- **A-M4 is four things in one.** Split, three would be bilateral and the cap a unilateral MINOR, the only one of A's.
- **A-M5** is bilateral only through a clause of a style item of B's. Were style not to count, A would have 7 and 7, with
  one unilateral MINOR.
- **A-N1 and A-N4** are bilateral only through lines of B's claims that carry no severity. Were those not to count, A
  would have 6 and 8.
- **A-N3** is coded unilateral. B's claim 1 sets apart "three with a coordinate or radius past 1e4 m, and one 9.985 ε apart
  850 m out, which is `f64`'s rounding there", which may be the same effect. If so, A would have 9 and 5.
- **A-N6 and A-S13** speak of the guard in B-N3 but say the contrary, so they are unilateral and contradicted. A-N6's
  `Joined` half (pairs that part and are refused) is also near B-5's 32 pairs, the same condition by another caller. One
  looser condition might mend both; neither report says so. Read so, A would have 9 and 5 and B 9 and 5.
- **A-N8 and A-N9** are of the brief and of A's own tool, not of the PR. B tells the same of its judge ("missed clean
  crossings between its samples at first") under claim 1. Left out, A has 12 findings, 4 unilateral.
- **B-3's class.** Raised against a sentence of the body, a doc comment and the row, so "claim"; its loop is also a valid
  one that the reader refuses, though `seg` validates it today, so "code" can be argued. Not in the tally either way.
- **B-3 against A-N7:** both find the account of what is still refused loose, in different sentences. Coded as two.
- **A-M2 and B-4** are coded "contract-API", since a caller is given a wrong recourse; "doc" can be argued.
- **B-2 against A-S9:** A says that the joint of 100 ε has no open row, B that the size is understated. A row would not mend
  the refusal, so they are two.
- **A-S6 against B-S5:** both name `shown` at `beside.rs:661`, A beside `positive` and `plane.rs:573`, B beside `attempt`.
  Coded as two. As one, style is 8 / 9 in A and 4 / 6 in B.
- **A's mutant 7** ("`named_in` skipped") could be B's 3 or 4; the shared count is 6 either way.
- A-S1, S2, S5, S10 and S16, and B-S1, S3 and S8, repeat the report's own findings, in whole or in part, and are counted
  only as style.
