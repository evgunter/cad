---
id: a-tapped-plate-cut-in-two-is-not-checked-whole
kind: issue
title: A threaded part cut into two pieces refuses the census: no curved face of one piece is parted from the other's
status: closed
closed: 2027-01-02
opened: 2026-12-26
priority: P2
cost: M
---

A plate tapped M6 x 1 and cut in two by a square slab through its middle
comes back with the right volume and a closed mesh, and passes
`validate_geometric`. `validate_pseudomanifold` refuses it with 33
`CensusUndecidable` findings, each `MayOverlap`: "a curved face of one is
within reach of the other, and the kernel cannot yet tell whether curved
faces of two parts touch" (`crates/topo/src/census.rs`). A thread cut in two
does the same. A plain bored plate cut in two passes in 4 ms, so it is the
threads' spline walls and not the two pieces.

The pieces need not be near: they stood 0.55 mm apart, and 0.2 mm.

Time, in an optimised build (opt 2), default tolerance, upright and leaning:

| | census | reports of a general reading |
|---|---|---|
| one turn, two pieces | 1.0 to 1.4 s | 144 |
| three turns, two pieces | 6.9 to 9.5 s | 144 |

A reviewer's debug build had not finished the same check in 17 minutes.

**The answer is known.** The two pieces lie on either side of the slab that
parted them, and the square faces that the cut made say so: each wall's part
is held between the heights of its own rims. Failing that, two walls of one
screw meet only where the section meets itself moved
(`work/newverbs/the-self-crossing-check-reads-a-screw-wall-turn-by-turn.md`),
which is the same question asked of the parts of one wall. That row's reader
should be asked here too.

## Done when

The census passes a tapped plate and a thread cut in two, at one turn and at
three, with no report of a general route.

## Closed

Each piece's walls are covered over the heights of their own rims
(`geom_brep::screw_stand::screw_cover`), and two faces with an axis each are
read along it (`census::depth_gap::across`), so the census parts the pieces. At
one turn and at two, upright and leaning, a thread and a tapped plate cut in
two pass in about a second in a debug build, and so they do at three
(`crates/sweep/tests/a_part_beside_a_thread.rs`,
`a_thread_and_its_hole_cut_in_two_are_checked_whole`).
