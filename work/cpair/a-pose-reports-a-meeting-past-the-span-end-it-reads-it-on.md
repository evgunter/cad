---
id: a-pose-reports-a-meeting-past-the-span-end-it-reads-it-on
kind: issue
title: A meeting read on an arc's end is reported at the carriers' root past that end, a different point in each order and up to 1.31 zeros off a span
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found in the review of the fix of
`two-meetings-the-ends-find-at-one-root-are-taken-for-both-roots`, in 4 of 40,000
draws, on main as on that fix. No meeting is missed or invented: both orders list
the same number.

## What is so, measured

A line and an ellipse's or a circle's arc in one plane. An end of the arc stands
`1.03`, `1.07` and `1.21 ε` off the line in three of the draws, in the band's gap,
so it is held and no meeting. The carriers' root lies `0.94`, `0.59` and `0.86 ε`
past that end. The root is read on both spans, on the arc AT its end
(`Hit::End`), and rings the held end away.

The point that is reported is not the arc's end and not on the arc:

| first span | the point is | off the arc | off the line |
|---|---|---|---|
| the arc | the arc's carrier at the root | `0.94`, `0.59`, `0.86 ε` | `0.48`, `0.98`, `0.99 ε` |
| the line | the line at the root's foot | `1.06`, `1.14`, `1.31 ε` | `0` |

So a meeting that says `End(Start)` can name a point that is not that end, that
is another point in the other order, and that is more than the zero from a span
it is read on.

## Where

`crates/geom-brep/src/curve_pair.rs` `posed` takes the first carrier's point at
the candidate's own parameter for a candidate with a window
(`WindowSpans::MayPass`). `PlaceRead` then reads that parameter at the span's end,
within the zero of it, and the point stays where it was.

## The question

**Which point does a meeting report when what met is an end of one span**, and is
it one rule in both orders? The end itself is a candidate for it: it is a point of
its span, and both orders name it. It is then up to the escalation from the other
span, as an end that a root's ring holds is.

Readers of the point: `topo`'s `boolean/reduce.rs` (a touch's point, and the
containment asked at it), `boolean/slit.rs`, `census.rs`, and `step-import`'s
`knot_split.rs`. None has been shown to turn an answer on the difference.

**Closes when** the rule is stated on `Meeting`, and a pose of the table above
reports one point in both orders.
