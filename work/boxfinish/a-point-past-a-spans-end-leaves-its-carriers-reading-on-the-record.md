---
id: a-point-past-a-spans-end-leaves-its-carriers-reading-on-the-record
kind: issue
title: A point past a span's end leaves its carrier's reading on the record, so a box and its witness part with no decision turned
status: closed
opened: 2026-12-23
priority: P1
cost: H
branch: boxfinish/a-foots-reading-is-recorded-once
refs: [the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node]
pr: 9931
closed: 2026-12-23
---


## The finding

`Span::read` (`crates/geom-brep/src/curve_pair/span.rs`) asks whether a
point is on a span. It reads the carrier at the foot
(`Foot::on_carrier`, `crates/geom/src/curves/on_carrier.rs`) and then
the point's place against the span's ends. A point past an end is off
the span whatever the carrier read, so an undecided carrier reading is
superseded there (`k_stats::splice_superseded`) and a decided one is
spliced whole.

So for a point on the carrier past an end, `f64` logs
`curve_carrier_gap` Zero. A box a little wider than the band's zero
leaves the gap undecided, and logs `curve_carrier_clear` Zero where
that decides and nothing where it does not. Both answer "off the span".
The records differ with no decision turned, and the drive refuses the
leaf.

ERROR-DESIGN E6: a reader that tries readings in turn records its
answer once, and an attempt leaves nothing on the node.

The row `a_point_past_a_span_on_its_carrier_is_recorded_alike`
(`curve_pair/span_rows.rs`) shows it on a line and on an arc, at `f64`,
`Interval` and `Sym<Interval>`.

## Why now

Deleting the box-scalar sweep-leaf switch
(`delete-the-box-scalar-sweep-leaf-switch`) runs every union's census in
both lanes. `kitchen_sink` with one variable boxed by ±ε/16 certifies on
main and parts there from this cause for six variables (mint ordinals
22, 53, 77, 163, 165, 231).

## Measured on 163 (2026-12-23)

On the deletion's branch with the corner gap's prototype on
(`boxfinish/probe-corner-gap`, `GAP_MODE=1`): both lanes log 62,380
entries at the union, they part at entry 4,409 (`curve_carrier_gap` Zero
against `curve_carrier_clear` Zero), and only those two names differ in
count (778 against 768, 706 against 716). No escalation is left on the
node. The undecided gaps come from two readers: the curved edges'
meeting (`curve_pair::meet`) and the census's edge-face overlap
(`on_edge_interior_reading`).

- `splice_superseded` keeping nothing at all: still parts (`f64` keeps
  ten decided gaps the box has no counterpart for).
- `Foot::on_carrier` recording its answer once, alone: still parts.
- `Span::read` recording its answer once, alone: the records are equal.

## Closed

PR 9931. Whether a point is on an edge's carrier (`Foot::on_carrier`), on the
edge (`Span::read`) and near it (`Span::place`) is one question each, which
records its answer once and nothing of how it was reached. What is left of
the class has rows of its own: `Span::place_param` and
`onecopy/witness-params-names-a-foot-at-the-antipode-a-turn-apart-by-lane`,
where two lanes name one point's parameter a turn apart, and
`attempts/a-foot-taken-for-a-seed-or-a-place-logs-its-search`, the readers
that take a foot directly.
