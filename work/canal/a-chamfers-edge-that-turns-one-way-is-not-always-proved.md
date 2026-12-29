---
id: a-chamfers-edge-that-turns-one-way-is-not-always-proved
kind: issue
title: A wide chamfer's edge that turns one way is not always proved to
status: open
priority: P2
cost: M
opened: 2026-12-29
refs: [a-chamfer-along-two-crossing-cylinders-refuses, a-chamfers-edge-that-turns-from-ridge-to-valley-stands-in-silence]
---

A chamfer's edge is a crease only where it is proved to turn one way along all of
it (C7, `crates/geom-brep/README.md`). Some edges that do turn one way are not
proved to, and are then undecided. Before PR 12083 they read as one crease, on the
word of the band's description.

**How often**, over random chamfers beside a cone or a ring at ε = 1e-6 (seeds 1
to 3 at effort 6 of the review's `sweep`, on `canal/probe-rev-band-edge-2`), each
edge read whole and in two pieces:

| Chamfer | Read | Undecided with the caps before | Undecided now |
|---|---|---|---|
| Ordinary | 897 | 6 | 0 |
| Steep or wide | 719 | 31 | 4 |

The difference is work. The walk halved a piece 6 times and read 64 more places
on an edge (`SPAN_HALVINGS` and `SPAN_STATIONS`,
`crates/geom-brep/src/edge_wedge.rs`). PR 12083 gives the edge of a band its own
limits, 10 and 256 (`BAND_HALVINGS` and `BAND_STATIONS`). The four that are left
are two edges:

- **A reading with no number** (`ContactRead::Crossing`): a ring out of a plane,
  the plane's edge. Ring about (−1.8281, −0.4060, −0.8045), axis
  (0.1374, −0.9741, 0.1792), radii 2.0381 and 1.3088, a setback of 0.7807. The
  sine that the band leaves the plane at is 0.34 at least.
- **A piece that ten halvings do not carry**: a ball out of a narrow cone, the
  cone's edge. Half angle 0.0527, ball of radius 0.5456 about
  (0.0940, 0.7496, 18.9503), a setback of 0.6529. The sine is 0.77 at least.

## Done when

Both are proved, or refused by what stops them. One way: the band's description
gives both feet, so the angle can be bounded from the supports, and not from the
normals of the fit.
