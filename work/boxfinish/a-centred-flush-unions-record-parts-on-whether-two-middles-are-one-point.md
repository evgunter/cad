---
id: a-centred-flush-unions-record-parts-on-whether-two-middles-are-one-point
kind: issue
title: A block flush inside another and centred on it is never certified over its slide: the union asks whether the middles of their edges are one point, which holds at the nominal alone
status: open
opened: 2026-12-24
priority: P1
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
