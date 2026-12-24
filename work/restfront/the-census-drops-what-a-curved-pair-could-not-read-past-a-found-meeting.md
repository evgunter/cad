---
id: the-census-drops-what-a-curved-pair-could-not-read-past-a-found-meeting
kind: issue
title: the census drops what a curved edge pair's reading refused once it found one meeting
status: open
opened: 2026-12-23
priority: P3
cost: C
refs: [tier3-never-checks-a-planar-loop-is-simple, a-census-meeting-decided-before-a-refusal-still-forwards-the-refusals-escalations]
---

Found in the sweep of `MeetRefusal.found`'s readers that PR 9830's review
asked for. `curve_pair::meet` can refuse one place of a pair and decide
a meeting at another. In `crates/topo/src/census/curved.rs`,
`meetings_of` keeps the meetings on both interiors and answers `(found,
false)`, `false` being "this need not be all of them".
`interior_meetings` hands that flag on. `interior_meeting` and
`interiors_meeting` drop it, and with it the refusal, so pass 5′ and the
confirm of a curved edge–edge record read the first meeting and are
silent about the place the reader could not decide.

What it costs: a pair with no record is reported at the found meeting,
so the body refuses all the same. A pair with a record is confirmed at
the found meeting, and a second place in band, which may be a crossing,
passes tier 3′ unreported. On one planar face tier 3's self-meeting arm
now refuses such a second place (`loop_crossing`); on two faces nothing
does. No body reaching it is known.

**Two line edges reach it too**, where they lie on different plane records
(`lines_meeting`, `crates/topo/src/census.rs`). Two sides `y = 0` and one
leaving at `0.1` radians from a corner 25 ε short of the first's, crossing
halfway: the table places the crossing, then refuses the end 1.2 ε off the
other side, and pass 5 hears of the crossing alone. In 214 readings of this
kind, on bodies undeclared or with the two faces declared a contact, the
vertex passes read that end and the body stays undecided, so none is lost
today (`shallow_runs::a_refused_reading_of_two_lines_is_never_lost`). That
is another pass's reading, and not this one's.

Owed: `interior_meeting` hands the flag on, and a caller whose pair is
recorded refuses unless the two edges stand apart past the found meeting.
`geom_brep::curve_pair::apart_past_ends` asks that of an end two edges
share; asked past a meeting inside both, it is the reading owed. First a
row that reaches it: two arcs that cross once and near each other again
elsewhere, recorded.

`crates/sweep/src/loft/stacking.rs`, `arc_pair_meets`, reads `found` and
drops the fault too, and says why at `clearance`: an undecided arc pair
is the embedding certificate's
(`work/lathe/self-overlapping-spines-build-and-validate.md`). It is not
this row's.
