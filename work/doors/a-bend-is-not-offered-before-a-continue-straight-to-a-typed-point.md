---
id: a-bend-is-not-offered-before-a-continue-straight-to-a-typed-point
kind: issue
title: viewer: no bend is offered at an arc's corner where a "continue smoothly" and a "line to" a typed point follow the arc
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [a-paths-bend-has-no-button-of-its-own]
---

Found by the review of PR 10981, to the left and to the right alike. A
line, an arc that leaves it at a corner, `continue smoothly` and `line to`
a point is a common way to draw a pipe. The sweep is refused at the corner,
and **bend smoothly there** is not offered.

**The cause.** The bend turns the arc's end and its heading
(`sketch::corner_arcs`), and the typed point stays where it is. It is then
off the line that the run goes on along, so the path itself refuses
(`PathError::ContinuationTargetOffRay`): with a leg of 100 mm and an arc
of 40 degrees at 30 mm, leaving at 10 degrees, the point misses by 21 mm.
The path did not fail before, so the press raises a failure, and an offer
that raises one is not made (`Bench::bend`).

A `line to` straight after the arc has no such trouble: it reaches the
point from wherever the arc ends, by a corner of its own.

**What a person is told today** is the corner's refusal, with its words on
`continue smoothly` and `arc`. Followed by hand, they meet the path's
refusal next.

**An arc past help stops the bends after it** (the same review). Where a
bend is too tight for the section at 20 mm too, `Bench::bend` leaves that
arc's step and those of every arc after it. They still end at their
points, and their starts have moved, so they are redrawn: of arcs drawn at
50, 4 and 30 mm, one press leaves 50, 50.6 and 72.5. It would be better to
bend the arcs beyond the one past help as they were drawn.

**The question**: a point that somebody typed stays where they typed it
(DOORS, on PR 10981), so the step cannot keep both the point and the
straight run. Either the press writes the `line to` as a `line of length`,
as long as it is drawn, and its label says that the typed point goes; or
nothing is offered, and the refusal says why.

**Done when** the corner before such a step has an offer that builds, or
says what stands in its way; and an arc after one past help keeps the
radius it was drawn with.
