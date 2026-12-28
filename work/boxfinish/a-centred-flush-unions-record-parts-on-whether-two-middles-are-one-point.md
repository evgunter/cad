---
id: a-centred-flush-unions-record-parts-on-whether-two-middles-are-one-point
kind: issue
title: A block flush inside another and centred on it is never certified over its slide: the union asks whether the middles of their edges are one point, which holds at the nominal alone
status: closed
opened: 2026-12-24
closed: 2026-12-24
pr: 10757
priority: P2
---

The blocks `[0, 2] × [0, 1]` and `[0.5, 1.5] × [0, 1]`, a metre high, the
second slid along x by `s`. Measured on main `428f31f417`, ε 1e-9,
`Sym<Interval>`, `s` a declared variable written on the placement's slide
and boxed alone:

| inner block | union | intersection |
|---|---|---|
| `[0.5, 1.5]`, centred, ±1e-2, ±1e-4 and ±1e-6 | builds; its record parts from the `f64` build's (13889 decisions, 15508 over the box), first at entry 12684; 36 `curve_pair_meet_same` and 8 `bool_overlap_cut_order` undecided | the `f64` record whole, 15374 |
| `[0.375, 1.5]`, ±1e-2 | the `f64` record whole, 13945 | whole, 15374 |

The same on PR 10113's head `01754d724d`, but for the counts.

**Why.** `curve_pair::ring` (`crates/geom-brep/src/curve_pair.rs`) asks
whether a meeting is one already found. Traced over ±1e-2, what it leaves
open is the distance between `x = 1` and `x ∈ [0.99, 1.01]`, at each
corner of the section: the middles of the two blocks' long edges. They
are one point at `s = 0` and at no other member. So the box is right to
leave it open, and the `f64` build's answer is an accident of the
nominal. The cut order's margins stand at the band's edge,
`[-1.0000000050e-8, -9.9999999392e-9]`, and are not traced.

**Who meets it:** a feature centred on another, over any range of its
place. A smaller leaf does not help the one that holds the nominal, so
that leaf is refused at every budget (inferred from the ±1e-6 run; no
drive was run).

What may cure it: a meeting taken inside a shared run is a witness that
the run has length, so two of them need no comparing, or the run's own
ends give the point.

**Done** when the centred pair takes the `f64` record over its slide, as
`editor-core`'s `a_flush_pair_unions_over_a_box_interval` holds the
off-centre one to.

## What hangs on it: nothing (2026-12-24)

A run of one curve is found by a point inside both spans, so one such point
answers and where the others stand is no question about the spans. Every
production reader of `Meetings` was read. Those that use the place of a witness
are `census::cuts_of`, which cuts an edge there (a cut inside a run only parts it in
two), and the census's readers of a run's sides and touch, which take the first
point inside both, as they did.

- **`curve_pair::closed` stops at the first witness inside both spans**, and one
  that an earlier witness left undecided refuses nothing. Its reading stays on
  the log, so the leaf is split and never taken: a member that decides it stops
  there and records otherwise. The centred pair then holds the `f64` record whole
  at ±1e-2, its union and its intersection.
- **The 8 cut orders came of the refusal** (read). `curve_face` answers a meeting
  that refused with a window the band's far edge wider than it, and
  `boolean/overlap.rs` cuts the edge at the window's ends, so one of them is
  compared with the edge's own end exactly at the far edge.
- **Two lines** are cured first by PR 10372 and what it carries, which reads their
  run by its length and asks no witness.
  What is left to this is two arcs of one circle or ellipse, and no document is
  known to need it: such arcs move along each other by a turn alone, and a disc
  turned on another is stopped before
  (`a-disc-turned-on-another-of-its-radius-is-refused-or-left-open-over-any-turn`).
  So the row went to P2.

**Siblings.** In `curve_pair` the other comparisons of points (`stretches`,
`run_joins`, `one_meeting_holds_one_end`) are of meetings and ends, which the user
drew. `walk::walked` reads the spans' middles too, and sets no `shared`, so it has
no run to stop for; over a box wider than a few ε it refuses a crossing whether
or not it is at a middle (measured, a line across a quadratic spline).

## Closed (2026-12-24)

The centred pair takes the `f64` record over its slide, pinned beside the off-centre
one. Two arcs stop at their first witness, pinned in `curve_pair`'s
`found_meeting_rows`.
