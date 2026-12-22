---
id: census-reads-two-arcs-sharing-a-vertex-by-meets-stretches-not-their-largest-distance
kind: issue
title: the census reads two curved edges that share a vertex by curve_pair::meet's stretches, not by their largest distance, which geom-brep now computes for props
status: open
opened: 2026-12-12
priority: P2
cost: M
---



DESIGN `[topology.census]` reads two cells that share a vertex by one
number: "their largest distance over the shorter cell, beyond what they
share". The neighbourhood of what they share, where every pair is
within the band, is excluded.

## What the census does today

For curved edges, `topo::census`'s pass 5′ (`sweep_curved_edge_edge`,
`census::curved::interiors_meeting`) reads the pair through
`geom_brep::curve_pair::meet`. That reader decides meetings point by
point and folds a run nowhere definitely off the other span into a
stretch that escalates. It computes no largest distance.

## The door that exists now

ONEROUND's sphere-cusp unit (`oneround/sphere-cusp`) needed the number
itself, for props' cusp premise on a sphere loop's junctions. It is now
`geom_brep::span_gap_from_below`, in `extent.rs`: the farthest of one
span's samples from the other span, past a given distance of the other
span's ends, read from below, with how far the first span reaches past
those ends. Its doc states why the reading is a lower bound.

## Owed

The census reads the same door for a curved pair that shares a vertex,
so there is one reading of the number.

- A definite reading is legal.
- In band refuses.
- Zero is a coincidence.
- Where neither cell reaches past the band of what they share, the
  census reads no number.

Whether `meet`'s stretch logic and this number can disagree on a pair is
not known. Run both over the census's curved rows before switching.

Not done in the unit that filed this, which leaves topo's census as it
stands.
