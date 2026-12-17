---
id: tier-3-keeps-a-tie-whose-first-order-angle-lies-inside-the-band
kind: issue
title: tier 3 keeps a tie whose first-order angle lies inside the band, where it escalates one at an edge's end
status: open
opened: 2026-12-06
priority: P3
cost: M
design: true
refs: [8533]
---


## The finding

`tied_vertex::tied` keeps a pair of edges as a tie unless the sine of
their angle times the shorter extent is decided Positive, so a tie
whose first-order angle lies inside the band is kept, and `read_tie`
then decides only the sagitta at the arm. At an edge's end the same
situation is escalated: `dihedral::read_dihedral` classes an end
`Smooth` only where the first order reads Zero at the folded arm, and
an in-band reading is `WedgeVerdict::InBand`. So tier 3 accepts at a
vertex what it refuses along an edge. (Read on main, 2026-12-06, by
the three designers of the lengths fork; none ran anything.)

It is not a soundness hole today: `injective::tied_parted`'s `level`
refuses those ties in the certificate, and under the lengths fork's
recommendation the certificate's depth reading bounds the conceded
crossing whatever tier 3 kept.

## The question (design)

Should tier 3 refuse a tie whose first-order angle is in the band?

- **For**: one rule at an end and at a tie; an in-band angle is
  ambiguous by `[topology.tiers]`' own reading of the band.
- **Against**: it refuses valid ties whose small angle opens the same
  way as the bend, which cross nowhere; it bounds a depth with an
  angle × arm, the kind of stand-in PR 8452's ruling removed from the
  certificate; and it bounds the depth at the vertex only, not over a
  cell.

Two of the three designers lean against or withdrew it; one would do
it as a consistency fix. It was left out of the lengths fork's `[ev]`
PR because that fork's text does not depend on it. It goes to
designers and then to Ev on its own if a body turns up that the
difference decides.
