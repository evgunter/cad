---
id: the-widths-of-a-cell-or-a-piece-are-read-as-signs-in-the-certificate
kind: unit
title: the certificate reads a sign where it multiplied a rate by a cell's or a piece's width (decision 1 of PR 8533, the third kind of length)
status: dispatched
opened: 2026-12-06
priority: P1
cost: M
branch: embed/widths-as-signs
---



## Ruling

`docs/DESIGN.md` `[topology.tiers]` (Ev, PR 8533, 2026-12-06): a
certified pair of cells is proved to meet only on what the cells
share; no rate in that proof is multiplied by a length; each reading
it stands on is a sign, read off its enclosure and held against no
band, or a distance.

## What the unit makes true

The sites of the certificate that prove something of one face alone
and still multiply a rate by the width of a cell, or of a piece of an
edge's span, read that rate's sign off its enclosure:

- a corner's other edge leaves toward its face (`leaves_graph`, the
  corner walk's rise, `leaves_line`);
- a chart curve advances one way along a chart axis (`advance`,
  `column_advance`);
- a chart is one-to-one over a cell (`monotone`);
- the corner's leans at `SELF_INTERSECTION_CORNER` (`ray_inside`'s
  lean times an edge's length, the strip end, the line-and-curve
  corner).

The sites and their counts are in
`five-more-injectivity-margins-are-levered-at-a-cell-of-the-sweep`.
That row's note of 2026-11-24 kept `ray_inside`'s lever as "a face's
own extent"; the sentence above is later and governs.

## Not this unit

- The cusp, and every reading beside a tangent contact:
  `beside-a-tangent-contact-the-certificate-reads-a-sign-and-a-depth`.
- A corner of one face whose edges meet at a straight angle, where
  the rate is zero at the vertex and no sign exists:
  `a-corner-of-one-face-whose-edges-meet-at-a-straight-angle-is-read-at-first-order-and-never-decided`
  (with the designers).
- Tier 3's runs:
  `no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`.

## Measured before the unit (2026-12-06, probe `embed/no-run-gate-signs-probe` @ 8a16efc1aa, switch S1, on the no-run head)

Over 270 pinned rows and the tour walk: two refusals change the
reading that refuses (first order to second order: a cone cut through
its base, a pencil's cut below its walls' seam), nothing newly
certifies, no pinned must-refuse body turns `Embedded`, one tour
receipt moves. On the filleted box corner the pair plane `2v1` ×
cylinder `9v1` certifies; the body still refuses at the straight-angle
corner, which is not this unit's.
