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
sliver band that is logged as undecided, and `edge_gap::Gap::bounded`
reads the edge as met on the gap at the foot. So a leaf whose answering
ray does this is refused, and wrongly named a terminal sliver. Never a wrong certificate.

## Measured (2026-12-24, on PR 10504 with PR 10499 merged)

At `f64` and ε 1e-9, over the rays of `sweep`'s
`rays_in_band_of_a_curved_edge_read_it_once`, each cast with a record
open: 153 of 252 read `Side(Out)`, and 61 of those leave `SpanRead::On`
undecided and nothing else. `CarrierRead::Clear`, which each of them left
too, is off the record since PR 10499.

A document is driven into it on the branch `attempts/curved-edge-sign`.

## The fix

In `curved_edges::passes`, with `Span::read` unchanged. The edge is
already met on the gap at the foot, an upper bound, asked whether it is
past the band (`edge_gap::Gap::bounded`). Where that is within, the span's
record goes, since the answer rests on none of it, and stays otherwise.

## Read 2026-12-26 (nothing run)

Still so in this checkout, and the fix has moved a little. In
`curved_edges::passes` the `Err(SpanRefusal::Carrier(..))` arm now reads the gap by
`Reach::under(CarrierRead::Gap, ..)`. Its `Reach::Within` branch answers
`Passes::Inside(s, Ok(gap))` with nothing around `span.span().read(r, near, band)`
that takes that reading's record off. That branch is the one the fix is for;
`Reach::Unplaced` answers with the carrier's refusal and has to keep it.
