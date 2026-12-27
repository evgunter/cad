# PR 11769, second reading (frozen at bb647ecf628b68e2639489f00b7b8ef88ec817e5)

The body was read again before this was written, and the head had not moved.

## Verdict

**APPROVE-WITH-FIXES**: 0 MAJOR, 3 MINOR, 6 NOTE.

J1 is mended by its cause. Of 18,400 boxes that I read by the old window and by the
new, no box that the new one closes is contradicted by a member, on the count, the names,
the kinds, the places or the verdicts. Over the same pairs the old window gave 317 closed
"no meeting"s that a member crosses or refuses. The three fixes are to what the body says
of the callers, and to where the rows run.

A correction to my first report: it said that the drawn row is in the `ci` profile. It is
in the slow set, and was then.

## 1. J1

**The probe** (`crates/geom-brep/src/curve_pair/either_way_rows/rev2.rs`) reads each box
in one binary by the window as it is and as it was, and judges each closed box against
eight members (43 where the two windows part) on names, kinds, places and verdicts.

**My pair and its neighbours** (`rev2_hand`): lengths 0.003 to 0.1, half widths 1e-3 to
0.15, both orders, at `Interval`, `Dual<Interval>` with the box as its variable, and
`Sym<Interval>`: 32 boxes at three scalars. The old window closes most of them as "none"
(25, 25 and 18 of the 32); the new one closes none, and refuses each on `EdgePairPose::Basin` with
`MeetRead::Meets` open.

**A population** (`rev2_population`). "Crossing" is two conics put through one point or
near it, across planes, one arc short; the other two are the drawn row's own draws.

| scalar, draw | boxes | old closed | of those, wrong | new closed | of those, wrong | moved, every member clean as the old box |
|---|---|---|---|---|---|---|
| `Interval`, crossing | 6000 | 3208 | 193 | 2736 | 0 | 297 |
| `Interval`, `drawn` | 4000 | 1943 | 3 | 1898 | 0 | 41 |
| `Interval`, through a chord | 4000 | 1632 | 4 | 1611 | 0 | 17 |
| `Dual<Interval>`, crossing | 3000 | 1658 | 111 | 1410 | 0 | 147 |
| `Dual<Interval>`, through a chord | 1000 | 413 | 1 | 406 | 0 | 6 |
| `Sym<Interval>`, crossing | 400 | 252 | 5 | 246 | 0 | 1 |

**The price** is the last column: 1 to 2% of the closed boxes of the drawn row's own
population, 9% of one made to be hard, and 1 of 252 at the drive's scalar. Some of these
may have been wrong at a member that I did not draw. Splitting pays most of it: at
`Interval`, of 120 crossing boxes that the mend opened, about 44 of which were wrong, 65
close whole within 8 halvings, and of 45 from `drawn` 37 do, every part as the old box.
See N1 for what it costs at the drive's scalar.

**The other undecided-to-false places.** I read the list and every `prove`, `told`,
`compare`, `before` and `== Ok(Sign::Positive)` in `curve_pair`. I found no second fault.
One place is missing from the list (N3).

## 2. The drawn row's comparison

It is right. At seed 0x3ed9e6acafa8fd19 the box refuses the first way and closes by the
other. Every member answers by the first with `PairWindowRead::On` open, eleven times, and
by the box's way with nothing open. The box, the member by its own way and the member by
the box's way all say one meeting, start of the first on the second's inside, at a point in
the box's. Nothing is hidden there. Over 8,000 fresh pairs (`rev2_passed`) 3,467 boxes
closed, 53 of them by the other way, and no member needed the clause; all 17,330 members
that were held agree on names, kinds, places and verdicts. The row could ask more (N2).

## MINOR

**M1. The body's table of the callers leaves out the one that a body reaches.**
DEMONSTRATED. "Which callers could be handed it" names four. `topo`'s census door,
`meet_unlogged_past` (`crates/topo/src/census/curved.rs:859`), and the boundary pass
(`crates/geom-brep/src/curve_face.rs:754`) call `meet` on any two edges, across planes as
in one, and are in neither the table nor the text. Input (`rev2_body`,
`crates/topo/src/census/arc_interiors/rev2_rows.rs`): one `Body<Sym<Interval>>` with two
pieces closed by their chords: the unit circle about (0, d, 0) in z = 0 over ±len, and the
one about (2, 0, 0) in y = 0 over π ± 1; d in ±w, for (len, w) = (0.01, 0.02), (0.01, 0.05),
(0.003, 0.02), (0.03, 0.05) and (0.1, 0.1). With the old window, at each:

- pass 5′'s reading (`curved_meeting`) is **clear**, nothing on the record, where the member
  at d = 0 crosses, and the census reports it as an `UnrecordedContact`;
- `meet_off_joints` says `OnlyJoined`, where that member says `Meet`. Every door that moves
  a face's edges asks it (`edges_apart.rs`);
- `BoundaryEdge::meets` is `Some(false)`, where the member is `Some(true)`;
- the boundary pass has no meeting and nothing undecided, where the member has one.

With the new window `meet` refuses the same two edges of the body at (0.01, 0.02), so each of
the four is then undecided by its code. I could not watch the doors themselves say so: see N1.

So a body does show it, in four readers, at the scalar that the drive uses. I did not get
it through to a wrong solid either: the census of these two flat pieces refuses for
other reasons at every scalar. The fault is mended, so this is about the body: the table
should name the census and the boundary pass, which is where a reader of a past
certificate would look.

**M2. "The fault changes nothing there" is not so of the loft.** DEMONSTRATED for the
record, BY-INSPECTION for the door. `arc_pair_meets`
(`crates/sweep/src/loft/stacking.rs:606`) answers `false` both times, but it calls `meet`
with the log on, and nothing between it and `stacking_door` takes the log off. At
`Sym<Interval>` over my pair (len 0.003, w 0.02) the old reading left no escalation and the
new one leaves `MeetRead::Meets`. A leaf of a loft with such a pair was therefore clean on
main, and is now split or left open. That is the better answer, and a change. The body
should say it.
That the door answers alike for clear and undecided is no new fault: its docs say "Only
verified contact refuses", and leave the rest to the embedding certificate
(`work/lathe/self-overlapping-spines-build-and-validate.md`, P0, open).

**M3. No row of the `ci` profile goes red with the old line back.** DEMONSTRATED. With the
old window, 678 rows of `curve_pair` run and two fail:
`a_box_that_holds_a_crossing_is_not_answered_as_none` and
`fixed_draws_of_boxes_record_as_their_members_by_either_way`. Both are in the slow set
(`.config/nextest.toml:5940`), so is the drawn row, and a later PR that undoes the line and
edits none of the three is green until the nightly. The first row's `Interval` half is what
its name says, and is cheap: four boxes at some 5 ms a read, optimised. Its `Sym` half is what
takes the time. Split in two, the first half can stand in `ci`.

## NOTE

**N1. At the drive's scalar the mended pair costs seconds and a gigabyte to refuse, and in
the census's door it runs out of memory.** DEMONSTRATED (`rev2_cost`, `topo` at opt-level 0,
one pair of edges of M1's body in one session at the drive's budget, 4,096 terms and degree
128). For len 0.01, w 0.02 the old window's wrong "none" took 0.18 s and 0.12 GB; the refusal
takes 21 s and 0.96 GB, since the other way is read too. `meet_off_joints` then asks
`apart_past_ends`, which alone passed a limit of 9.5 GB; without a limit the kernel killed the
process at 12.4 GB. **It is not this PR's fault**: at w 0.001, which the old window refuses too,
the door dies in the same way with the old line. The row is
`work/boxfinish/a-loops-edges-left-unread-over-a-box-start-a-search-that-takes-gigabytes.md`
(P1, open). But the mend sends pairs there that main answered, wrongly or rightly, at once.
That row should have this pose, and the body a sentence.

**N2. The clause for the box's way could ask more, for nothing.** DEMONSTRATED.
`either_way_rows.rs`, `Boxes::draw`: a passed member is held to `(shared, count)` alone, where
every other member is held to the box's verdicts too. In the one known case the member's
own verdicts equal the box's, so `member.verdicts == left.verdicts` can be asked there as
well. And `Left` holds no names, kinds or places, for any member: a box that named the
wrong end would pass. All of them agree in my 17,330, so the row could hold them today.

**N3. The body's list of undecided-to-false places misses one.** BY-INSPECTION.
`return_steps` (`walk.rs:1603`): `beyond` is false where the order is undecided, and the foot
is then said to be on this run, although it may lie past its end. I found no wrong answer
from it: the point is on the carrier within the zero either way, and what is in doubt is
which side of a clamped loop's seam it is named on. Only splines come there.

**N4. The 200 fixed seeds hold no more of this fault than four of them.** DEMONSTRATED.
With the old window 2498, 2529, 2531 and 2590 go red and the other 196 do not. Those four
are 40 pairs of 2,000, so a fiftieth of the time. The 500 seeds from 90000 give 5 red, so a pair
catches it at about 1 in 800, and a fresh draw of 600 about every second time, as in my
first round (10 of 20). The four seeds and the fresh draw would hold as much of what is
known, always and not by chance. What the other 196 add is a fixed sample against a
fault that nobody has seen, which a fresh draw gives better, since it does not repeat.

**N5. The rows count points where their text says more.** BY-INSPECTION. The changed row's
comment is now true of both orders, but `end_rule_rows.rs` still compares the number of points
there and neither names nor `took_in`.

**N6. The walk's end row** (`a-spline-spans-end-is-read-against-its-own-span-by-the-walk`)
says "found by reading" and "not measured", which is so. No fault.

## The old findings

| finding | state |
|---|---|
| J1 (MAJOR) | mended, by its cause |
| m1, the headline claims what the drive had | done, in the body and in both rows |
| m2 and c6's m2, the undecided chord on no row | done; the row goes red (mutant 1 below) |
| N1 and c6's m4, the changed row's words | done (N5 above for what is left) |
| N2 and c6's m1, the verdict record moved | said in the body |
| N3 and c6's n3, the chord asked off the span | done, with a row |
| N4 and c6's m3, a name given with the chord open | left, and said in `own_end`'s docs and the body. The reason holds: which name is right is not decided there, and the census door's dropping of an answered record is its own rule |
| c6's m5, the new answer is not a closed one | said in the body and in the row's doc |
| N5, N6, the boxed crossing's proof | rewritten; the lower half of the ellipse is in the criterion now |
| N7, counts of an older tree | left, and dated by the row. Harmless |
| c6's n4, the walk | filed, P2 |
| S1, S2, S5 | done |
| S3, S4, S6 | left. S3's two places are now tied in words, S4 was unsure, S6 is said in the body |

## Mutants

One binary, a switch for each; `curve_pair`'s rows without `arc_held_rows`.

| mutant | red |
|---|---|
| none | none of 678 |
| the old window | the two rows of M3, and no other |
| 1, an undecided chord dropped from the record | `a_stop_is_the_start_only_within_the_zero_of_it` |
| 2, the stop never the start | the same |
| 3, the stop the start on an undecided chord | the same |
| 4, the chord asked of every end | the same, and `an_end_off_the_other_span_is_not_asked_which_it_is` |
| 5, an end's two parameters swapped | `an_end_is_offered_at_its_own_parameter_and_its_foot` |

These are the body's claims, and each holds. `the_way_a_box_closes_by_closes_its_members`
passes; I did not look for a mutant of it.

## What ran and what did not

Ran: everything above, at ε 1e-9, `geom-brep` at opt-level 1 and `topo` at 0, both with
debug assertions as the profile sets them; `python3 scripts/work.py lint` (0 problems).
The fixed row's 2,000 pairs took 33 s so.

Did not run: the `ci` profile or the slow set of any whole crate, clippy, the doc gate, the
other two ε, and the row's 200 s in a plain dev build, for which I take the
author's word. `misses`, the one production caller of `BoundaryEdge::meets`, was not driven
through a boolean. No loft was built. One `topo` build and two
runs of the body probe with the new window ended for lack of memory, the build on a shared
machine, the runs as N1 says. The build was repeated.
