---
id: a-kiss-of-two-smooth-splines-on-one-loop-is-undecided
kind: issue
title: two smooth splines of one planar loop that meet at no angle (a kiss, a crossing at an inflection, two meetings close together) refuse undecided, since the walk names several points along one meeting and does not say they are one
status: open
opened: 2026-12-24
priority: P2
cost: M
---

**The finding.** Tier 3's self-meeting arm
(`crates/topo/src/loop_crossing.rs`) refuses a loop
`LoopSelfMeetingUndecided` (`Escalated(MeetRead::Stretch)`) where two
smooth edges of it, one of them a spline, touch inside both, or where one
spline edge touches itself so. Two more meetings at no angle refuse with it,
`Unread(Unsettled(Exhausted))`:

- **a crossing at an inflection**, `y = c·x³ + s·x` against `y = 0` for a
  slope `s` near 0 (over 840 sheets with `c` from 0.02 to 3 and `|s|` up to
  1e-4, 444 read as crossings, 376 undecided, none passed; the other 20
  are inside-out faces, which check 6 refuses and this arm does not read);
- **a touch with a crossing beside it**, `y = c·x²·(x − d)`, for `d` up to
  5e-3 (`c` 0.3 to 5): past the band between the two by less than about
  2e-8.

A crossing at an angle close beside a narrow crease of the edge is undecided
at ε 1e-12, where at 1e-9 it is read: the walk spends its budget beside the
crease first (`a_spline_edge_is_read_against_itself` takes either answer).

The page asks for a touch there
(`crates/topo/README.md`, "A face is one region"). It passes nothing and
reports no crossing, so the cost is a word: a touch refuses at the gate too,
unless a record of it is handed over.

**Why.** The pair is walked (`geom_brep::curve_pair::meet`). Its polish
converges slowly at a tangency, so the walk stops at several points along
one kiss, 5e-8 to 3e-7 apart in the rows below at ε 1e-9. Two meetings with
no point shown off between them do not settle (`MeetRead::Stretch`), and
nothing says that they are one.

**The rows that hold it**, in `crates/topo/src/loop_crossing_rows.rs`:
`a_spline_edge_touching_itself` ("the kiss") and
`a_spline_side_against_its_loop` (a side whose top stands on the far side, a
line or a spline), and
`a_spline_side_crossing_at_its_inflection_is_not_passed`.

**What would close it.** `geom_brep::curve_pair::beside_a_touch` already
takes a pair of points beside a touch to where the two curves run level. The
walk could take each of its points there and join the ones that agree. That
alone does not close the crossing at an inflection: the sides read at a
level pair beside it may lie apart, so the joined meeting is to be read by
which sides the two stand on where they leave the band.

**Priority.** P2: no door of ours is known to build such a body. A profile
holds lines and arcs only (`profile::Segment`), so no extrusion, revolution
or sweep draws a spline side. STEP import can read one in a foreign file,
and a cut of a spline wall by a plane can leave spline sides on one loop:
neither was searched for a kissing case, and no row of topo's holds one but
the sheets above.
