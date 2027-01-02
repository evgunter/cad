# Review of PR 12452, frozen head `cc3d6772c6aa`

## Verdict

**APPROVE-WITH-FIXES.** 0 MAJOR, 5 MINOR, 5 NOTE. No pair was cleared that crosses, no answer
moved between the two orders, and the record is whole. The fixes are to the cost's account, to
one missing row and to prose.

Line numbers are of the frozen head. "The old order" is the carriers first, which a probe switch
on the report branch (`probe_ORDER=1`) gives in the same binary. No second worktree at the base was
built.

## MAJOR

None.

## MINOR

**1. The spans are not always the cheaper reading, and the page says that they are.**
`crates/geom-brep/src/curve_pair/plane.rs:740-746` (`spans_are_cheaper`: the carriers "take some
tens to hundreds of times as long"), and the PR body ("its time is not in its corners").
DEMONSTRATED, by `editor-core/tests/probe_drive.rs`, 8 leaves, at opt-level 1, now and before:

| sketch | box | now | the old order | spans asked, answered |
|---|---|---|---|---|
| half ellipse and its chord, the axis turns (`along = (1, 0.3 + s)`, factor 1.7) | ±1e-5 | 0.37 to 0.43 s | 0.12 to 0.15 s | 1, 1 |
| the same | ±1e-3 | 0.34 to 0.40 s | 0.11 to 0.14 s | 1, 1 |
| the same | ±0.1 | 5.9 to 7.7 s | 4.6 to 5.2 s | 6, 0 |
| two ellipse arcs back to back, centres (0, -1) and (0, 1), the second's factor `1.5 + s` | ±1e-5 | 6.4 to 7.9 s | 6.3 to 7.6 s | 1, 1 |
| the same | ±1e-3 | 6.0 to 6.4 s | 6.3 to 6.6 s | 1, 1 |

The first was run four times, and is nearly three times slower each time **though the spans
answer**. The second is a close sibling of the PR's headline sketch (4.3 s to 0.15 s) and gains
nothing. Four stacks sampled over its 6 s were all in `beside.rs`, `parted_by_lines` →
`run_beside` → `runs_on`, so the time is the spans' own reading at `Sym<Interval>`. At ±1e-7 the
same sketch takes 0.02 s for 6.25 s, so the gain is real where it is had.

**2. What a failed try costs is not said.** `plane.rs:655-659`. DEMONSTRATED (`probe_cost`, and
mode 12 alone). A try that shows nothing costs up to 5 to 8 s at `Sym<Interval>`: 12 of 6,526 draws
took more than 5 s. I did not find out what stops it there. Measured against the carriers on the
same pair: 29.7 s for 22.4, 27.5 for 21.8, 17.1 for 13.5, 6.9 for 5.0. The worst ratio is on cheap
pairs, 0.36 s for 0.015 (a sharp corner with a line of 7.5e-7 m). So it is an addition of seconds
and not a blow-up. Of the spike: mine (`(s, 0.999 + s)` under the roof) asks the spans 17 times over
±0.1, and 4 answer. Its time was 3.0 to 3.3 s by either order, so I did not reproduce 22 s for 18.

**3. No row holds the pair whose box leaves open whether the two are one curve.**
`in_one_plane_rows.rs:3146-3152`, `pose.rs:4168`. DEMONSTRATED. The new row has pairs that are
shown two and pairs that are shown one, and none undecided, which is the case that
`shown_two_curves` is written for (`Some(false)`, and not "not `Some(true)`"). Mutants 6 and 16
(ask the spans wherever the two are not shown *one*) pass the new row, the 140 rows of its
neighbours and, for 16, all of `curve_pair::` but one row that is red at the frozen order too.
Mutant 16 is wrong: in 307 of 6,422 draws of an ellipse and its near twin, `InOnePlane::meet` says "two
curves" with nothing open where a drawn member says "one". The code as built does that in none (claim 3).
`profile` would not see it, since a clear pair keeps no open reading.

**4. The row that says "over a box" has no box.** `in_one_plane_rows.rs:3087-3094, 3149`.
DEMONSTRATED by reading the values: `answered::<Interval>` builds every number by `from_f64`, so each
is a point. The claim that the two readings "say one thing" is compared only there. At boxes with
width it is held by nothing in the tree. It is true: see claim 2.

**5. Prose left with the old order.** BY-INSPECTION.
`crates/profile/src/meeting.rs:255` lists the roads that a box goes past, "the carriers before the
spans": for an ellipse's corner it is now the other way round, and a clear pair's carriers are not
read. `plane.rs:620-622`, the first sentence of `closed_or_parted`'s doc, still gives the
old order as what the function does, and the new one comes last as an addition.

## NOTE

1. **`took_in` is not lost in practice.** `plane.rs:84-85` and the PR body say that it "is not
   told". In every pair I drew where the carriers took something in (60 + 12 + 10 + 23 at
   `Interval`, 28 at `Dual<Interval>`), the spans did not clear it, and the answer named it in both
   orders. By reading, a leg that `Joined` passes leaves the other's band inside the vertex's own
   ring. So the sentence warns of a difference that I could not produce. DEMONSTRATED for the draws.
2. **"At a point" is a matter of the scalar and not of the width.** `plane.rs:89, 740, 744`.
   `Dual<Interval>` has its value's `Witness::Exact` and takes the new order, as does an `Interval`
   of no width. The brief says that nothing moves at `Dual`. That is so of `Dual<f64>`. At
   `Dual<Interval>` 1,948 whole answers, derivatives included, were the same and 1,288 stayed open.
   No row covers it. DEMONSTRATED.
3. **The PR's own fuzz sees one of three mutants of what it guards.** `boxed_joint_fuzz.rs:627`.
   Red with the spans always "apart" (11) and with the rest of a leg unread (14, as its doc says).
   Green where the halves of a pair that shares both ends are not read across each other (13), which
   is the step peculiar to two shared ends, and where `Joined` is always true (15). My population
   gives 18 and 2 false clears for those. The code under it is not this PR's. DEMONSTRATED.
4. Four conditions or steps can go without a red row: the shared-end test in `spans_first`
   (mode 4; cost only), the second direction of the spans' reading (7), the run kept sealed when it
   shows nothing (8), and not asking the spans twice (10; cost only). DEMONSTRATED on the rows named
   under claim 7.
5. `arc_held_rows::two_arc_held_ellipses_through_one_point_meet` is red in my build
   (a = 1e6, `Interval`, `CarrierRead::Gap`, a pose that `REFUSING` does not list). It is red in the
   old order too, so it is not this change's. I built at opt-level 1, and did not look further.

## The claims

1. **No pair is cleared that crosses: held.** Own population and oracle (`profile/src/probe_probe.rs`):
   ellipse with line, circle and ellipse, near twins; smooth, sharp, folded, slivers and lenses; one
   or both ends shared; ends up to a zero off; arcs from about 1e-6 to 70 m; ratios from 0.02; boxes to
   a tenth in place, size, ratio and turn, wide ones for slivers too. With the carriers off:

   | ε | draws | spans asked | cleared | cleared and wrong |
   |---|---|---|---|---|
   | 1e-9 | 8,396 and 1,486 | 16,368 | 9,254 | 0 |
   | 1e-6 | 12,074 | 18,482 | 10,820 | 0 |
   | 1.37e-12 | 6,103 | 10,158 | 5,478 | 0 |

   `Interval` and `Sym<Interval>` both. The oracle was shown to see: mutants 13, 14 and 15 give 18, 2
   and 2 false clears.
2. **The same answer in both orders: held.** Whole `Meetings` by `Debug`. `Interval`: 4,499 pairs of
   an ellipse with a line, and 2,432, 3,268 and 3,182 of all kinds at the three ε, the same. None
   changed between open and answered, and none answered otherwise. `Sym<Interval>` is thin, since the
   carriers are slow there: 37 the same, 20 both open, none other. Who reads `took_in`: in
   production `profile/src/meeting.rs:316` alone, which refuses a profile on an end or a touch in it.
   See NOTE 1.
3. **`shown_two_curves` is enough: held.** 5,900 draws of an ellipse and its near twin at `Interval`, of
   which 1,703 pairs answer. Each of the 355 that the spans answered is of two curves at every drawn
   member. In all 249 whose members differ, and in 34 more where all say "one" and the box does not, the
   carriers answer and leave `EdgePairPose::OneCurve` open. Without the condition (mode 5), 374 boxes say
   "two" with nothing open where a member says "one". `Sym<Interval>`: 106 draws,
   15 by the spans, all of two, and the 4 whose members differ left open.
4. **Nobody else's answer moves: held, with NOTE 2.** `f64` and `Probe` are `Inexact`. By reading,
   `InOnePlane::sharing` has one production caller, `profile/src/meeting.rs`.
   `geom-brep/src/outline.rs:476` shares no end, and so keeps the old order.
5. **The record: held.** 10 sketches driven over ±1e-7, 1e-5, 1e-3 and 0.1, in both orders: receipts
   the same, and every `f64` member drawn of each certified leaf gives the nominal's record. **The
   guided replay by itself**, `Sym<Interval>` over the whole box: where it answers, its rows are
   `f64`'s one for one (56 to 112 rows) with nothing open. Where it is refused, both orders refuse
   alike. Six more that I wrote, five of them two ellipses with a smooth joint, do not build at their
   nominal, so the PR's own first sketch was not replayed. Two siblings of it that meet at corners were.
6. **Cost: the account does not hold.** MINOR 1 and 2. Over whole draws it gains much: 300.6 s to
   16.1 over 16 pairs, one of them 257.6 s.
7. **The tests can go red: mostly.** On the new row: red for the old order (1), no scalar
   condition (2), no ellipse condition (3), no one-curve condition (5) and no points told (9). Green
   for 4, 6, 7, 8 and 10. With 4, 6, 8 and 16 the 140 rows of `in_one_plane_rows`, `answer_rows`,
   `joint_rows` and their neighbours are green too. 7 and 10 were run on the new row alone.

## Spec deviations

Reported by the PR: the guided replay was not run (run here, claim 5), and wide boxes were not drawn
for slivers (drawn here, claim 1). Not reported: MINOR 1's slower sketch, and `Dual<Interval>`.

## Rubric

- Idiom and structure: **4**. One helper for the vertices, one predicate for the order. The two
  readings of the spans and the two near-equal reasons share one function awkwardly.
- Test quality: **3**. The route and the one-curve condition are pinned. The box and the undecided
  case are not.
- Honesty of docs and comments: **3**. Careful about limits, and general about a gain that is not.

## Style

Questions exercised: Q1 to Q8.

**The ones that matter most are 1, 2 and 3.**

1. **Q6, `plane.rs:740-743`.** "Some tens to hundreds of times as long" is a measurement in a doc, and
   the function is named for it. Nothing takes it again, and it gives no reason why not. The same
   numbers stand in the tracker row and the PR body, which are dated, and this one is not. Likely a
   class: cost claims in `plane.rs` ("one reading can take a minute", :680) have no register either.
   `sure`
2. **Q4, `plane.rs:69-89` and `:620-634`.** The module page has a paragraph on reading a refusal again
   from the spans, then one that turns the order round for one kind, then "at a point the carriers are
   asked first". A reader has to compose three paragraphs to learn which reading runs. Each was added by
   one change, and no one has rewritten the whole. `meeting.rs:255` is the same class in another
   crate. `sure`
3. **Q3, `in_one_plane_rows.rs:3087-3152`.** One row asserts two things: which reading answers, and that
   two readings agree. The first goes by whether a `BesideRead` name is in the log, so it also goes
   red if the carriers ever use one of those questions. The second has points for boxes (MINOR 4).
   The name tells only the first. `likely`
4. **Q7, `plane.rs:656-659, 697`.** `spans_first` is read twice, sixty lines apart, for two things: to
   ask first, and then to skip a second asking. The later `if spans_first || !(open && …)` needs
   the reader to recall that the closure was already run. A three-way outcome of the first asking would
   have carried it. `likely`
5. **Q1, `plane.rs:655` and `:696`.** Two `why` strings, both starting "a member shown apart has no
   meeting, and its box", justify the one drop at two calls. They differ in the second half only, and
   could drift. `likely`
6. **Q1, `pose.rs:4168-4182`.** `shown_two_curves` and `whether_one_left_open` above it are the same
   match over the same pair of `as_line`, with the same two `conic_of` and `one_curve`. One asks
   "surely two?" and the other "maybe one?". When the spans fail, the same pair's one-curve reading is
   also taken again inside `closed`. `likely`
7. **Q5, `pose.rs:4166-4167`.** "Two lines are not asked" and then answers `false` for them, which is "not
   shown to be two". A caller who reads the name will take it for a fact about the lines. Only
   `spans_are_cheaper` keeps two lines away today, and nothing says so. `likely`
8. **Q7, `plane.rs:649-654`.** The closure `parted` holds an inner closure also named `parted`, shadowing
   it. It was so before. It now runs from two places, so it is read more. `unsure`
9. **Q1, `plane.rs:660-666`.** The five-field `Meetings` with four empty fields is written out by hand
   again, as it is where the refusal is turned into an answer. A constructor for "these points and
   nothing else" is missing. `likely`
10. **Q3, `boxed_joint_fuzz.rs:627-727`.** Every ellipse is axis-aligned over one horizontal chord, and only
    heights move. So turn, place and the ratio of a turned ellipse are never in the box. The premise
    (`draws >= 30`) is asserted only at the default budget or more, so a smaller budget can test nothing
    and pass. `likely`
11. **Q1, `boxed_joint_fuzz.rs:685-700`.** The judge re-derives the arcs' heights that the builder above
    it also derives (`low`, `high`, `root`), in different words. An error in the shared model would
    fool both. The older rows in the file have a judge that samples the built segments. `unsure`
12. **Q2, `plane.rs:81-89`.** Nine lines of page for a three-clause condition. The sentence on
    `took_in` ("is not told, as it is not from a refusal") took me several readings. `likely`
13. **Q8, `geom-brep/README.md:735-736`.** "For the cost alone" is put at the end of a bullet on whether
    two spans are apart, which has become the page's home for the order too. `unsure`
14. **Q7, `curve_pair.rs:891`.** `at_vertices` beside the local `at_vertex` closure in
    `closed_or_parted` (a test of one meeting) reads alike and means another thing. `unsure`

## What I executed, and what I did not

Executed, with debug assertions on, opt-level 1: the population fuzz with its mutants, old against new,
at `Interval`, `Sym<Interval>` and `Dual<Interval>`; `probe_cost`; the PR's new row and its fuzz under the
mutants; `geom-brep`'s `curve_pair::` rows; the drives and replays. All are on this branch, switched by
`probe_ORDER` (the modes are listed at the head of `probe_probe.rs`).

Not executed: the `ci` suites, clippy and the gates, which the PR reports and I did not repeat;
`topo`; a build of the base. Cut short: one cost run on pairs that share both ends ended without its
tally; conic pairs at `Sym<Interval>` in both orders are few; several hours went to waiting
for the build slot. Other lanes used the machine, so single times carry noise of a tenth or more.
