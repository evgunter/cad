---
id: a-line-in-from-an-edge-of-a-moved-face-is-left-open-by-the-side-it-runs-along
kind: issue
title: A line in from an edge of a moved face is left open by the side it runs along
status: open
opened: 2026-12-25
priority: P2
cost: E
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
always has a diagonal inside it, whose middle serves unless it is in band. So it is a face with a curved side: the corner
that a round of radius `r` leaves, two sides square to each other and an arc
bulging to their corner, has all four such points outside or on its boundary,
and its two sides run along each other's lines in.

**No document is known to reach it.** Plates with a square hole, cut by a slab,
that turn, slide or do both (angle 0 and 0.3, ± 1e-3 and ± 1e-5) certify in one
leaf because a centroid or a chord answers first, and not because the lines are
read as parallel.

**The means that was built**: the sine asked by itself before the meeting is
read, `StandsRead::AcrossParallel`. It was taken out, as no document needed it.
Asked one-sided (24e944ff0b) it does not hear the symbols' zero: a turned square
left 8 meetings open. Asked through `decide` (40532c41ad) it is meant to, and no
run of that square there was seen to the end.

**Done when** the corner that a round leaves, flush with the other operand and
moved by a parameter, certifies over its box, with a row.
