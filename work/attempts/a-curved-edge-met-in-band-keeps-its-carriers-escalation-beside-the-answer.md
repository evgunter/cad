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
takes off the record. No document has been driven into it.

## The fix, as far as it is known

The ray asks whether its point lies past the band of the carrier, and
not for a sign. A carrier's distance is read by two bounds, so *past* is
the lower bound's and *within* the upper bound's. The census reads the
same span and does need the sign, so the span reading needs the question
from its caller. That file is the one-sided lane's.
