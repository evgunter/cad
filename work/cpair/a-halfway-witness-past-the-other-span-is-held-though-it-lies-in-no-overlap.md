---
id: a-halfway-witness-past-the-other-span-is-held-though-it-lies-in-no-overlap
kind: issue
title: A witness halfway to a foot can lie past the other span, in no overlap, and its undecided reading refuses the pair in one order
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Found by the differential of PR 10022's second review.

## What is so

`crates/geom-brep/src/curve_pair/span.rs` `Span::witness_params` gives points
halfway between a span's ends and the feet of the other's. One of them lies in
any overlap longer than the zero, and the rest may lie in none. One that
stands in the band's gap past the other span is left undecided, and where no
run is found `Found::finish` refuses on it, unless a meeting's ring holds it.

**Measured**, `f64`, ε 1e-9. A circle of radius 5.28, `a` from 0 to a turn less
6 ε, `b` 6.8 ε long, 13.9 ε before `a`'s end. `meet(a, b)` refuses, on a point
3.56 ε past `b`; `meet(b, a)` answers one meeting, rightly. The feet are named
about each span's own middle, so the two orders ask of different points.

Over 40,000 random pairs of overlapping lines and circles, 96 answer in one
order alone. Not all are this: a meeting's point is its first span's, up to
the zero from the other's, and that moves its ring too. Holding only the spans'
own middles as undecided was tried when the count was 105: it left 30, and won
back about 200 answers of 76,214 in a denser draw. That passes over an
undecided reading, so it was not taken.

## Owed

A witness chosen inside both spans wherever they overlap, and none where they
do not. Then nothing is asked of a point in no overlap.

It costs answers and never gives a wrong one: each answering order was right
against the true overlap.

**Closes when** the pose above reads one meeting in both orders.

## 2026-12-24: two arcs of one conic ask no witness (BOXFINISH)

They are read by the length of their overlap (`curve_pair::arcs_run`), and the
measured pose reads one meeting in both orders
(`two_arc_rows::a_short_arc_inside_another_is_one_meeting_in_either_order`).
What is left is two lines whose overlap is not decided past the band, and two
spans of one spline: both still take their points from `Span::witness_params`.
The count of 96 is not taken again, so whether a line pair still answers in one
order alone is not measured.
