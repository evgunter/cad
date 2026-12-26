---
id: a-crossing-past-a-boxed-corner-validates-for-a-circles-arc
kind: issue
title: Over Interval, validate accepts a loop whose line crosses a circle's arc past their corner
status: review
opened: 2026-12-26
priority: P0
cost: M
branch: ovoid/boxed-corner-crossing
pr: 11655
---

`Profile::validate` at `Interval` answers `Ok` for a loop of lines and a circle's arc
that crosses itself in every member of its box. It is so on main at `0a7ddb942d4`. At
`f64` the same loop is `NonSimple`.

**The loop.** An arc about the origin, radius 1.5, from phase −0.1 to 0.7 (sweep 0.8);
its end corner moved out along the normal by `off`; a line from there back over the
arc, turned inward from the arc's tangent by `t` and of length `t`; a closing line. The
line crosses the arc at about `off / t` from the corner. The corner is computed in
`Interval` as the arc's end + `off`·normal, so `off = [0.9, 0.9]`ε is a box about
1e-16 wide.

| ε | `off` | `t` | the crossing, at least | `Interval` | `f64`, both ends |
|---|---|---|---|---|---|
| 1e-6 | [0.5, 0.9]ε | 30√ε | 17ε | `Ok` | `NonSimple` |
| 1e-9 | [0.5, 0.9]ε | 300√ε | 53ε | `Ok` | `NonSimple` |
| 1.37e-12 | [0.5, 0.9]ε | 300√ε | 1,424ε | `Ok` | `NonSimple` |
| 1.37e-12 | [0.5, 0.5]ε, [0.9, 0.9]ε | 30√ε, 300√ε | 1,424 to 25,631ε | `Ok` | `NonSimple` |

At 1e-6 and 1e-9 the thin boxes refuse. Where a wide box does not answer `Ok`, it
escalates.

**Where.** `candidates` (`crates/profile/src/seg.rs`) reads each crossing of the two
carriers against the two spans. Here `Gate::LineSpan` is undecided for the crossing: its
margin is an enclosure from about −1e-6 to 1e-6 at 1.37e-12, far wider than the band.
`end_in_stretch` then lets the line's own end at the corner settle it as a miss, since
that end is on the arc's carrier and is nearer than the other crossing. That holds of a
candidate within the band of the end. It does not hold of one whose place is known only
to a box that reaches far past it. With that settling taken out (a trial), each `Ok`
above becomes `Escalated`. Taking it out altogether is not the fix: what it is there for
was not looked at.

The arc against an arc goes through the same function, and was not run.

An ellipse's arc does the same through the planar reader, for a cause of its own
(`not_at_the_found`, `crates/geom-brep/src/curve_pair/pose.rs`).

## What the fix found

The same holds at `f64`, and of an arc against an arc: main validates such loops at all
three ε, among them a leg back over an arc of 6.2 rad from a corner 0.7ε off it. The
undecided span is then an arc's near a full turn, whose margin is compressed. The corner
now settles only a crossing that stands within the band of it, or behind it
(`Gate::CrossingPastVertex`).

**Every one of these crossings is shallow.** The settle already holds the corner within ε
of both carriers, so between the corner and the crossing the two part by at most ε: 0.5ε
and 0.9ε in the table above, and at most 0.998ε in 60,000 draws at each ε. So main's `Ok`
is wrong if a crossing far along is a fault whatever its depth, and within the tolerance if
only a lobe deeper than ε is. The fix takes the first reading. Which is meant is not
settled here.
