---
id: the-ends-places-row-is-red-on-a-seed-that-reads-a-decided-crossing-undecided
kind: issue
title: The census's segment fuzz is red on a seed at eps 1e-6: a crossing whose ends decide it reads undecided
status: open
opened: 2026-12-26
priority: P2
cost: E
---

`topo`'s `census::segment_fuzz::the_ends_places_decide_a_crossing_across_the_box`
is red on a drawn seed:

    CAD_FUZZ_SEED=0x3b6fdaeef1dafa35 CAD_FUZZ_EFFORT=1 CAD_TOLERANCE_EPS=1e-6

Two edges of 0.014 and 9.3, at the fuzz's own ε of 1e-12, read in both orders:
`Undecided` where the row's table says `Deciding`. One end stands 1.9e-11 off the
other's line, just past the band's edge at 1e-11, and the least that the two
lines' angle leaves is 9.5e-13. **It refuses and does not answer wrongly.**

It came up in a full run of `census::` on 2026-12-26 and is red the same way at
7c59be1ec11, on no change to that reading. Whether the reading or the row's table
is too strict was not looked at.

**Done** when the seed is green, kept as a row of its own.
