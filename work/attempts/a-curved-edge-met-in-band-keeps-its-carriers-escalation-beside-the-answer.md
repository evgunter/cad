---
id: a-curved-edge-met-in-band-keeps-its-carriers-escalation-beside-the-answer
kind: issue
title: a curved edge met in band keeps its carrier's escalation beside the answer
status: open
opened: 2026-12-24
priority: P1
cost: M
---


## The finding

A ray within the band of a line edge reads the edge and logs nothing
undecided (`k_stats::decide_past`). One within the band of a curved
edge, or of a line edge beside a curved face, reads it too
(`solid_contain::curved_edges`), and its answer keeps the escalation of
the carrier's reading. `curved_edges::passes` takes the point-on-span
reading (`geom_brep::curve_pair::Span::read`), which asks for the sign of
the point's distance from the carrier (`geom_brep::SpanRead::On`). In the
sliver band that is logged as undecided, and `edge_gap::Reach::on_carrier`
then reads it as the edge met. So a leaf whose answering ray does this is
refused, and wrongly named a terminal sliver. Never a wrong certificate.

## Measured (2026-12-24, the band-reading lane, PR 10504)

At `f64` and ε 1e-9, over the rays of `sweep`'s
`rays_in_band_of_a_curved_edge_read_it_once`, each cast with a record
open: 43 of those that read `Side(Out)` leave `SpanRead::On` undecided.
Most also leave `CarrierRead::Clear`, a one-sided test that
`a-one-sided-test-inside-a-search-logs-an-escalation-the-search-answers-past`
takes off the record. A document is driven into it below.

## Driven (2026-12-24)

The cut of `a_side_read_past_an_edge_in_band_certifies_interval` with the
wall from `V` an arc, its station toleranced ±0.1 m: refused at ±5 ε off
the ray, `SliverTerminal` naming `CarrierRead::Clear`, and certified in
one leaf at 0.5 ε and 20 ε. The node holds `SpanRead::On` in band beside
it, so taking the one-sided test off the record is not enough.

## The kept escalation masks a wrong reading, which `f64` shows

"In band, so met" is unsound here. `Foot::on_carrier` answers off by a
lower bound on the distance and on by an upper one (the gap at the foot).
Where the gap is decided past the band and the lower bound lies in the
sliver, the refusal is the *lower* bound's (`Unread::then`), and
`edge_gap::Reach::on_carrier` reads it as the edge met. At `f64`, on an
ellipse of semi-axes 1 and 3.2e-6 and a ray 1000 ε beyond its vertex, the
edge is met; from 12 ε to 40 ε it is unplaced, as it should be. It takes
a carrier whose lower bound is loose: a circle's and a line's two bounds
agree. No body has been driven into it. So the escalation must not be
dropped on `in_band` alone.

## The fix proposed

In `curved_edges::passes`, with `Span::read` unchanged: where it refuses
on the carrier, ask `k_stats::decide_past` of the gap at the foot, the
upper bound. Within is the edge met, and the span's record goes, since
the answer rests on none of it. Past, or across the band's edge, is
unplaced, and the record stays.
