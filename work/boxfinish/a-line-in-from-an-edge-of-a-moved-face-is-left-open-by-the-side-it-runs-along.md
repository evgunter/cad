---
id: a-line-in-from-an-edge-of-a-moved-face-is-left-open-by-the-side-it-runs-along
kind: issue
title: A line in from an edge of a moved face is left open by the side it runs along
status: closed
opened: 2026-12-25
priority: P2
cost: E
branch: boxfinish/the-corner-a-round-leaves-certifies
pr: 11228
closed: 2026-12-25
---

`stands::across_edges` proposes points inside a face from where the line in from
each edge meets the other edges. In a square that a parameter slides or turns,
the line in from one side runs along the next at every member. The sine between
them is an identity's zero, but its enclosure over a box is no exact zero, so
the meeting is unbounded and is left undecided. At `f64` it proposes nothing:
it is no number in a face square to the axes, and in a turned one it is
rounding's, as far off as the sine is small, where no point is certified.
So the search is left open where it need not be.

**It matters where the answer is "no side", by reading.** A point that reads a
side closes the search, whatever was left open. Where the point found lies on
the other boundary, or none is found, `complex_side` answers `Against::NoSide`
with the open search beside it, and no box certifies on that. At `f64` that is
an answer its callers go on from: `loop_roles` takes the other loop's side for a
region flush with the other operand, and `shell_verdict` asks whether the shell
lies on one of the other's. So a moved face, flush with the other operand, whose
search comes to these lines certifies at no box.

**Which faces come to them.** Only those with no centroid of three consecutive
corners and no middle of two certified inside. A face with straight sides alone
always has a diagonal inside it, whose middle serves unless it is in band. So it
is a face with a curved side: the corner that a round of radius `r` leaves,
two sides square to each other and an arc bulging to their corner, has all four such points outside or on its boundary,
and its two sides run along each other's lines in.

**Measured, 2026-12-25, at 479aef104e.** The square `[1, 2]²` less a disc of
radius 1.005 about `(1, 1)`, extruded 0.5 and cut out of the bottom of a
3 × 3 × 1 plate, `s = 0 ± 1e-3`, six leaves at most:

| what moves by `s` | leaves |
|---|---|
| the tool, or the tool and the plate | none certified, 6 refused, the only escalations two of `StandsRead::AcrossMeeting` |
| nothing, or the plate | 1 |
| both, the tool the whole square | 1 |

At radius 1.02 the three corners' centroid is inside the face and answers first,
and each document certifies. That corner drawn as a bulge arc of
a sketch and moved stops earlier, in the extrude (`DescriptionUncertified`, a
stalled `AnalyticRung3` on the cylinder).

**The cure**: the sine is asked by itself, before the meeting that divides by it
and at every scalar, since a rule that only a box applied could pass a line that
a member's answer came from. The decision hears the symbols' zero and the
quotient does not. (40532c41ad asked it only where the meeting was no number,
which over a box is never the case here.)

**Done when** the corner that a round leaves, flush with the other operand and
moved by a parameter, certifies over its box, with a row.
