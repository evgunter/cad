---
id: two-copies-of-one-cut-edge-are-measured-as-sector-bounds
kind: issue
title: Two copies of one cut edge, as the bounds of two sectors at a corner, are read against each other by their fitted tangents
status: open
opened: 2026-12-24
priority: P0
cost: M
---


Traced by the guard lane, 2026-12-24, on #10706's head `1454d4179cd` with
main merged in. Not reproduced since.

## What

The union of the two halves of a torus (`R` 2, `r` 1, about `y`) cut by the
plane `x = 1.7` refuses at the least ε, 1.37e-12, in both operand orders:
`Escalated`, `Coincidence(SectorSide, Moot)`, on `EntersRead::Enters` with
margin −4.0e-12. At the corner `(1.7, 0.9539, 0)` each half has the cut edge
as a bound of its sector. The two are one fitted spline of 2332 control
points, one list the other reversed with no difference.
`boolean::sectors::bounds_overlap` still reads which side of the partner's
sector the bound leaves on, by its end tangent
(`within_curve_signs`, `curve_side`, `charged_side`), and that is in band.

The same reading stops, at the same ε, not traced:

| R | r | plane `x =` | margin |
|---|---|---|---|
| 2 | 1 | 1.2 | 2.8e-12 |
| 2 | 1 | 2 | 3.6e-12 |
| 2 | 1 | 2.6 | 1.4e-12 |
| 2 | 0.5 | 2 | −3.0e-12, 2.3e-12 |

At 1e-9 and 1e-6 none of the five stops here.

## Where an answer could come from

`sectors::one_run` tells two copies of one edge from two curves, and
`one_segment` asks it for a germ's two edges. `bounds_overlap` does not ask.
Two bounds that are one edge leave the corner along each other, with no
side to read.

## Done when

The five poses pass this corner at the least ε, 1e-9 and 1e-6 in both
orders, or refuse at another reading, with a row that is red without the
question.
