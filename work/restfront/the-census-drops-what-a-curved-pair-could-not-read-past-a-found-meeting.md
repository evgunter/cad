---
id: the-census-drops-what-a-curved-pair-could-not-read-past-a-found-meeting
kind: issue
title: the census drops what a curved edge pair's reading refused once it found one meeting
status: open
opened: 2026-12-23
priority: P2
cost: M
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
does.

**Two line edges reach it too**, where they lie on different plane records
(`lines_meeting`, `crates/topo/src/census.rs`). Two sides `y = 0` and one
leaving at `0.1` radians from a corner 25 ε short of the first's, crossing
halfway: the table places the crossing, then refuses the end 1.2 ε off the
other side, and pass 5 hears of the crossing alone. In 214 readings of this
kind, on bodies undeclared or with the two faces declared a contact, the
vertex passes read that end and the body stays undecided
(`shallow_runs::an_end_in_the_gap_off_the_other_line_leaves_the_body_undecided`).
That is another pass's reading, and not this one's.

**A body reaches it and validates clean.** The table has a second refusal,
`MeetRead::Stretch`: an end rests within ε of the other edge, and the
crossing lies in that end's stretch and not within the zero of the end. No
end is then in the gap, so no vertex pass escalates. PR 10658's review found
it: 1,288 of the 23,636 dropped refusals it read are of this kind, and three
bodies validate clean with one, once their contacts are recorded. A pose, at
ε = 1e-9: a side `y = z = 0`, and a second edge at `1.065e-2` radians that
crosses it at `0.968` of an overlap 2,709 ε long, `0.205` ε off it. C5
(`crates/geom-brep/README.md`, "Two curves") says that such a stretch
escalates, so what is owed is an undecided body. The chain that read these
pairs before reads them clean too.

Owed: `interior_meeting` hands the flag on, and a caller whose pair is
recorded refuses unless the two edges stand apart past the found meeting.
`geom_brep::curve_pair::apart_past_ends` asks that of an end two edges
share; asked past a meeting inside both, it is the reading owed where the refused
place is another. Where it is the found meeting's own stretch, as in the pose
above, the refusal is owed as it stands. First
rows that reach it: the pose above, recorded, and two arcs that cross once
and near each other again elsewhere, recorded.

`crates/sweep/src/loft/stacking.rs`, `arc_pair_meets`, reads `found` and
drops the fault too, and says why at `clearance`: an undecided arc pair
is the embedding certificate's
(`work/lathe/self-overlapping-spines-build-and-validate.md`). It is not
this row's.

## 2026-12-25: how often two line edges reach it (`censusread/small-sine`)

An end in the band of the other edge, and the two crossing clear of it. The
chain, which reads the pairs on one plane record, leaves such a pair undecided
(`segment_fuzz::a_distance_in_the_band_leaves_the_chain_undecided`). The table
answers a definite crossing, and the end's refusal is dropped:

| ε | out | pairs | table's crossings, `f64` | `Interval` |
|---|---|---|---|---|
| 1e-6 | 900 m | 763 | 679 | 679 |
| 1e-9 | 900 m | 509 | 470 | 457 |
| 1e-12 | 1 m | 430 | 408 | 207 |
| 1e-12 | 900 m | 424 | 405 | 207 |

The pairs are those of 12,000 a line (`segment_fuzz::a_pair_far_out`) that cross
within ε/2 with the nearest end 2ε to 9ε from the other edge. The chain answered
none of them.

It also happens beside an end within ε. Two starts 3ε apart along edges a
fortieth of a radian apart, each within 0.7ε of the other's line, cross 25ε on.
Which of the two starts touches is in the band, so both refuse, and the crossing
stands. About two such pairs in 120,000 drawn at ε 1e-6.

The end rule for a surface escalates at such a run (`curve_pair::span`,
`Span::place_root`), so the curve pair departs from it: `meet` holds
the refusal beside the crossing, and the census drops it. Over boxes a few pairs
answer a crossing in one order of the edges and none in the other, by a review of PR 11045 (`Interval`, ε 1e-12,
900 m out). None of the 12,000 above does.
