---
id: a-line-row-on-an-inner-knot-certifies-over-a-box-past-five-gigabytes
kind: issue
title: Certifying a spline wall's row along a line edge whose length moves takes past 5 GB at the symbolic scalar where the row has an inner knot
status: open
opened: 2026-12-23
priority: P2
cost: M
---

`PcurveCache::certify` (`crates/geom-brep/src/pcurve_cache.rs`) on a wall of degree 1 each way, its row `[0, 0.5·L, L]` on knots `0, 0.5, 1`, against the line edge it is, over `(0, L)`, `L = 1 ± 1e-3` a parameter at `Sym<Interval>` (budget 64 terms, degree 8).

**Measured** (2026-12-23): under a 5 GB cap the call ends in a failed allocation of 1.36 GB, and with no cap the kernel killed the process on a 15 GB machine. At a budget of 512 terms it ran past a minute first. Which step of the certificate it is in was not traced. A wall with no inner knot along the edge was not tried here; `m10_4_stackup_interval`'s boxed loft has such walls and certifies.

**Who meets it.** A document over a parameter box whose spline wall has an inner knot along a straight edge that changes length. No document is known to.

**First step.** The fixture is in `a_moving_edges_walls_need_no_common_knots` (`crates/geom-brep/src/contact.rs`), which reads its images uncertified because of this: certify them there, with a memory cap.

**An arc rim meets it too** (2026-12-24). A wall on a circle of radius 1 ± 1e-9, its row of two sub-arcs, passes 8 GB between `pick_arc_rim` and `PcurveCache::certify`, at a budget of 64 terms and degree 8 and at 4,096 and 128. On one sub-arc the same wall certifies in a tenth of a second. So the inner joint is what costs. The fixture is `read_stated` (`crates/geom-brep/src/contact/tests/arc_rim_rows.rs`), which states its images for this reason.
