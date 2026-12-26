---
id: a-curved-edge-met-in-band-keeps-its-carriers-escalation-beside-the-answer
kind: issue
title: a curved edge met in band keeps its carrier's escalation beside the answer
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P1
cost: M
pr: 11018
branch: attempts/curved-edge-sign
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

## Closed (2026-12-25, PR 11018)

A met edge leaves one verdict under `CarrierRead::Gap`, whichever reading
showed it, and the carrier's escalation goes where the distance at the place
the ray is read at is within the band. No reading of the ends goes with it: the span refuses on
its carrier alone only where both ends' chords and sides are decided. The
driven cut is `a_cut_whose_side_is_read_past_a_cylinders_edge_in_band_certifies_whole`.
