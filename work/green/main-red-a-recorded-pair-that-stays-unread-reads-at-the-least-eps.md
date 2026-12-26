---
id: main-red-a-recorded-pair-that-stays-unread-reads-at-the-least-eps
kind: issue
title: Main red at the least ε: a recorded pair that stays unread is not refused by the region door
status: open
opened: 2026-12-25
---

`sweep`
`a_rest_with_an_arc_is_one_record::a_recorded_pair_that_stays_unread_is_not_called_stale`
(`crates/sweep/tests/a_rest_with_an_arc_is_one_record.rs:161`) fails on main
at `02a611d3cbb` with `CAD_TOLERANCE_EPS=1.37e-12`, and passes at 1e-9
(2026-12-25, `probe.yml`, eps `least`; 1e-6 was not run).

It asks for the region door's `NonPlanarTrim` on the recorded pair, and the
findings hold none: they are `CensusUndecidable` on other pairs of faces. The
overhang it builds leaves a lens 5e-9 wide, which is far past the band at that
ε, so by reading the pair now reads and the row's premise is gone there. That
was not checked. If so, the row needs a lens stated in the ε it runs at.
