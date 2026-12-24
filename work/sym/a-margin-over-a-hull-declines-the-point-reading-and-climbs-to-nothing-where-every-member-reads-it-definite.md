---
id: a-margin-over-a-hull-declines-the-point-reading-and-climbs-to-nothing-where-every-member-reads-it-definite
kind: issue
title: A margin whose graph holds a hull declines the point reading and climbs every rung to nothing, where it reads definite at every sampled member: 192 foot gaps on the tour's first drive
status: open
opened: 2026-12-05
priority: P2
cost: M
---


Found by the gap-after-clear lane's trace (BOXFINISH), 2026-12-05, on
`boxfinish/wall-roots` at `dc6e62d553`, the tour's first drive with the
switch's box arm off. The instrument was local and is not in the tree.

## What happens

`sym::point` declines its whole reading on a `SymOp::Hull` node (its
module doc: "a hull (a function of enclosures, not of the reals they
stand for)"). A margin built over a value read through a hull is
therefore never refuted at the point, whatever it reads there, and
`Sym::decide_sign` climbs the ladder for it. The ladder can only prove
`Zero`, the margin is no identity, and the decision ends undecided as
it began.

On the drive that is every `curve_carrier_gap` the tier climbs for:
192 asks, all from `topo::solid_contain::curved_edges` through
`geom_brep::curve_pair::span`'s `read` and `Foot::on_carrier`
(`crates/geom/src/curves/on_carrier.rs`), all on circles, none
answered. Ladder time 7.1 to 7.2 s of 290 to 298 s of leaf time on a
quiet machine (two runs), 39 to 41 of the climbs at 100 ms or more.
They are 192 of the drive's 812 unanswered climbs and 7.1 of their
7.8 s. On main at `ffb39e17b4` the same 208 asks cost 0.85 to 0.98 s:
the graphs under them are smaller there (the wall's roots are not yet
bounded, PR 7724).

## Four traced asks

| | nodes | hulls | the value over the box | ladder |
|---|---|---|---|---|
| 1 | 439 | 8 | `[0, 9.757e-3]` | 13 ms |
| 2 | 399 | 9 | `[0, 9.757e-3]` | 5 ms |
| 3 | 4,098 | 8 | `[0, 5.391e-3]` | 135 to 186 ms |
| 4 | 4,098 | 8 | `[0, 5.391e-3]` | 135 to 258 ms |

Band `(1e-9, 1e-8)`, two parameters, brackets 6e-5 and 5e-5 wide (3e-5
and 2.5e-5 on the two larger graphs). The plain form of each is
`sqrt(a + b + c)` over three atoms, not the zero form. The larger
graphs hold 206 `Max`, 47 `Min` and 158 `Sqrt` nodes.

The point reading returns nothing for all four, and nothing at any
member either, because the walk has no value for a hull. With a hull
read as the hull of its two operands' readings (a diagnostic of the
trace, not a claim that this is sound), each graph reads, at the
leaf's point, at five members along the box's diagonal and at its four
corners, between `[1.78e-4, 3.20e-3]` and `[1.93e-4, 3.05e-3]`: no
reading reaches within 1.7e-4 of zero, 17,000 escalation bands away.
So at every sampled member the gap is definite, and the box's
`[0, 9.8e-3]` is width, not a point of the box at which the foot is in
band.

## Where the hulls come from

The foot's angle. `geom::Azimuth::near` reads a direction whose
enclosure reaches zero length as the whole window about its reference
(`crates/geom/src/azimuth.rs`, the `enclosure_hull` of
`reference ± π`), and `geom_core::Period::run_from` hulls both runs at
a tie (`crates/geom-core/src/period.rs`). In the traced asks the foot's
parameter reads `[-24.9, 27.4]`, eight turns wide.

## The question

Whether a hull can be read at a point. The trace's reading (the hull
of the operands' point readings) is right where the real value is one
operand's or lies between them: the angle window and the period's two
runs are both that. It is not right for a hull that covers a gap
between samples only through its operands' widths over the box (a
spline's pieces hulled over the spans a box locates), where the
operands at a point are points and the real value can lie outside
their hull. So it would need the hull's minter to say which kind it
is, or a second op.

Until then the cost is bounded by how many margins reach a hull: on
this drive, 192.

In the suites (the same lane's census of every `Foot::on_carrier`
call, `ci` set of `geom`, `geom-brep`, `topo`, `sweep` and
`editor-core`'s whole suite): 135,291 calls under a symbolic session,
none with a gap the value leaves undecided and the tier climbs for (8
are refuted at the point), so no suite row reaches this; the tour's
drive with the box arm off does.

Not this row: why the ray's foot is that wide at the caller
(`work/inside/a-rays-foot-on-a-curved-edge-reads-millimetres-wide-over-a-box-of-hundredths.md`).

## Merged from `a-margin-through-a-hull-declines-the-point-reading-and-climbs` (2026-12-24, tracker clean-up)

**An answer to the question.** A `Hull` is `Poly::indet(indet_hull(..))` in the normal form (`sym.rs`, `combine`): an unconstrained unknown. A zero form is zero whatever value the unknown takes, so it may be read at any one point of its own enclosure. No kind of hull has to be told from another. The node table stores no value, so the hull's enclosure has to be recorded when it is minted (`Sym::enclosure_hull`).

**An earlier reading** (2026-11-24, box arm off, after refute-first), every climb through a hull:

| predicate | asks | refuted | climbed | ladder time |
|---|---|---|---|---|
| `curve_carrier_gap` | 4,816 | 1,608 | 3,208 | 43.9 s |
| `curve_carrier_clear` | 12,536 | 9,488 | 3,048 | 3.0 s |
| `azimuth_near_cut_side` | 5,452 | 4,812 | 640 | 1.5 s |
| `period_near_mark` | 5,448 | 2,240 | 3,208 | 0.3 s |

No hull-declined ask was ever proven `Zero`.
