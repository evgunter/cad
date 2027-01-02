---
id: a-round-part-joined-to-its-host-first-refuses-the-slab-across-both
kind: issue
title: A rod in a tube or in a vee refuses the slab across them where the two are joined first, and builds in the other orders
status: open
opened: 2026-12-29
priority: P1
cost: M
refs: [a-union-over-two-pieces-with-arc-sides-that-touch-refuses-a-joined-touch]
---

Found by the review of the lane on
`main-red-a-slab-union-builds-a-face-whose-ring-touches-its-outer-loop`, and
measured again on its branch at ε 1e-9.

## What

The slab is `x −2..2, y −1.5..1.5, z 0.3..0.6`, the parts stand on
`z −0.5..1.5`, and every rod is an extruded circle of two arcs:

- **a round tube**, radii 1 and 0.7 (seams at 0.3), and a rod of radius 0.3
  about `(0.4, 0)` (seams at 0.9), which touches the bore along a line;
- **a vee**, the outline `(−1,−1) (1,−1) (1,1) (0,0) (−1,1)`, and a rod of
  radius 0.5 about `(0, √½)` (seams at 0.7), which rests on both its sides;
- **a square tube**, sides ±1.2 and ±0.9, and a rod of radius 0.5 about
  `(0.4, 0.1)` (seams at 0.7), which touches one wall.

| order | round tube | vee | square tube |
|---|---|---|---|
| (host + rod) + slab, and slab + (host + rod) | `JoinedTouchUnsettled` | `JoinedTouchUnsettled` | `JoinedTouchUnsettled` |
| (host + slab) + rod | builds, 6.804424507 | builds, 10.035176878 | builds, 9.219176878 |
| (rod + slab) + host | builds, 6.804424507 | builds, 10.035176878 | builds, 9.219176878 |

The finding is `CensusUndecidable`: a curved face of one is within reach of the
other, and the census cannot tell whether they touch. In the round tube it is
of a face that is not of the pair that the refusal names. A rod that
fills a square tube, touching all four walls, builds in every order, its seams
off the touches (`a_rod_in_a_square_tube_builds_in_every_order`).

The touch is on record in all of these. What is not read is a face of the rod
or of the host beside the one that touches. That is the refusal's own words, and
not traced. The refusal is the one that
`work/selftouch/a-union-over-two-pieces-with-arc-sides-that-touch-refuses-a-joined-touch.md`
has from drawn parts, with the reader that it waits for.

## Done when

All three build in every order, to the volumes above.
