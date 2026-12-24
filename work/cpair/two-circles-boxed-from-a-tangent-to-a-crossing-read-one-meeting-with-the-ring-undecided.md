---
id: two-circles-boxed-from-a-tangent-to-a-crossing-read-one-meeting-with-the-ring-undecided
kind: issue
title: Two circles boxed from a tangent to a crossing read one meeting: a ring the box leaves undecided is taken as the found meeting's, and a second meeting is dropped
status: closed
opened: 2026-12-23
closed: 2026-12-23
branch: boxfinish/an-undecided-ring-is-no-ring
priority: P1
cost: M
refs: [a-fillets-tangent-joint-is-solved-again-over-a-box-after-the-census-found-it]
---

Found by the class sweep of
`a-fillets-tangent-joint-is-solved-again-over-a-box-after-the-census-found-it`
(`boxfinish/an-arc-pairs-level-angle-over-a-box`), which leaves this path
as it was.

## What is wrong

`geom-brep` `curve_pair.rs` `ringed_by` answers "ringed" wherever the
candidate's distance from a found meeting is *not decided past the band*
(`curve_pair_meet_same`, `!= Ok(Positive)`). At `f64` that is C5's ring:
the distance is at most the escalation. Over a box it is also every
distance whose enclosure straddles the band, so a candidate that is the
found meeting at one member and a second meeting at another is dropped,
and `meet` answers `Ok` with one meeting.

**Measured** (ε 1e-9, `Sym<Interval>`, shipped rules, `meet` in both
orders). A circle of radius 0.5 about the origin on `[0, 3]`, and one of
radius 0.3 through its end `J = (0.5, 0)`, its centre `J + 0.3·(cos t,
sin t)`, held at `J` and on its own arc `[−3, 0]`, `t` boxed:

| `t` | read |
|---|---|
| `[0, 1e-3]`, `[1e-9, 1e-3]`, `[0, 0.1]` | `Ok`, one meeting, `curve_pair_meet_same` left undecided |
| `[1e-7, 1e-3]`, `[1e-4, 1e-3]`, `[0.05, 0.1]` | refused (`curve_carrier_gap`) |
| `[1e-3, 0.1]` | one order `Ok` with one, the other refused |

At `t = 1e-3` the circles meet again at `J`'s reflection across their
line of centres, `3.75e-4` m from `J` and on both arcs. The same two
circles tangent inside read alike.

**Read, not driven:** `topo`'s `census::curved::meet_unlogged` (ledger row
F54) forwards a meeting's escalations only where it refuses, so there the
undecided ring is dropped with an `Ok` and the census reads the pair
clean.

**A line and a conic reach it too** (PR 9951's first review). A line and
a circle boxed from a tangent to a crossing refuse, since the
reflection's window is read before the ring is
(`found_meeting_rows::a_box_from_a_tangent_to_a_crossing_is_refused`).
But where the circle's arc comes round to a boxed gap short of a turn,
its two ends are one meeting at the gap's narrow end and two at its wide
end, and the box reads one: radius 0.5, the line through the arc's start
in the tangent there, gap `[1e-8, 1e-7]`; and `0.02` out of the plane, gap
`[1e-8, 9e-8]`. Pinned red by
`found_meeting_rows::a_circle_come_round_to_a_boxed_gap_is_not_one_meeting`.

## Owed

An undecided ring is no ring: the candidate is held as undecided and
refuses, or its distance is posed so that a box whose members agree
decides it. `ringed`'s callers that read "ringed" as "nothing to do"
(`Found::offer`, `Found::read_with`, `Found::finish`) and `reflected` are
each to be asked which side is the safe one.

## Whether it reaches a document (2026-12-23, ε 1e-9)

**None found.** Two half-discs hinged at a shared rim vertex and turned
from a kiss to an overlap, driven with one leaf on the deletion's tree:
assembled (outside and inside, either side, equal and unequal heights),
united and cut, over up to five boxes each. Every leaf is refused: the
same pair leaves many other readings undecided (`bool_pair_gap`,
`census_backstop_*`), and the Booleans refuse on their tangent locus. So
the silence is masked there, not harmless.

On main, read and not driven: only the census's `meet_unlogged` drops the
escalation. `meet`'s other callers leave it on the node.

**The line and the arc come round: not drawable as tried.** A ring with a
radial slot `w` wide, alone, beside a block with an edge through the
arc's start, and cut by it: at every member tried with `w` from 1.2e-8 to
1e-6 the profile refuses (`NearFullArc`), so the boxes there do not start.
At `w = 1e-3` it builds and the gap is no ring's. An arc a Boolean leaves
that nearly closes was not tried.

## What a ring that keeps the undecided case costs

A probe reads the ring in three: within the escalation at every member
(`Indeterminate::edge_reach().above` false, which is the whole gap at
`f64`), past it, or open. An open ring's candidate is read, dropped where
it is off a span or at a span end a found meeting is at, and otherwise
held as undecided; a held refusal is masked only by a closed ring.

- All 48 readings above whose box holds the kiss go from `Ok` with one
  meeting to refused, and the tangent joints boxed by radius up to ± 1e-2
  keep theirs.
- No ring was left open in 223 of the corpus's evaluations over 1e-4 boxes
  (up to six variables a document, 45 documents and studies; 17 more were
  cut at 60 s).
- **One row is lost:**
  `one_spline_rows::a_boxed_rail_meets_the_edge_it_ends_on_at_a_cost_its_pieces_set`.
  The walk's polished pair beside the shared vertex reads its gap
  undecided, so its place at that vertex is not reached.

## The same shape elsewhere in `curve_pair`

- `Found::finish`: an undecided ring hides a held refusal.
- `walk.rs`, the meetings beside a shared run: an undecided ring drops one.
- `walk.rs` `longer`: documented as "may be longer than the band", and
  true only where that is decided, so an undecided part and its returns
  are skipped (read, not measured).
- `reflected` is safe: an undecided ring goes on to the angle, and an
  undecided angle reads both roots.

**Closes when** the table's first row refuses in both orders and no
document that certifies loses its certificate for it.

## Closed (2026-12-23)

A ring has three answers and each caller matches them (`Ring`): an open
ring's candidate is read, and refuses unless it is off a span
(`Found::offer`); an open ring hides no held refusal (`Found::finish`), and
drops no meeting beside a shared run. The table's first row refuses in both
orders (`found_meeting_rows::two_circles_boxed_from_a_kiss_to_a_crossing_refuse`),
and the circle come round to a boxed gap refuses.

**The rail row was lost to a witness and not to the polished pair.** The
edge's witness halfway to the foot of the rail's far end, a foot past the
edge's own end, is the shared vertex at one member of the box and off the
rail at the rest. A foot past a span ends no overlap, so
`Span::witness_params` holds each foot to its span. That also certifies
the corpus's `kitchen_sink#v19` with the box-scalar leaf deleted.
