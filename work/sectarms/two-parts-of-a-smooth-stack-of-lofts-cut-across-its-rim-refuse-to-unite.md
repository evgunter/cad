---
id: two-parts-of-a-smooth-stack-of-lofts-cut-across-its-rim-refuse-to-unite
kind: issue
title: A smooth stack of two lofts, cut across its rim, refuses the union of its two parts
status: open
opened: 2026-12-29
priority: P0
cost: M
---

Found by the lane on the smooth seam between stacked lofts (SECTARMS).

## What

Two square lofts stand on one another with their walls running on smoothly
(half-widths 1, 1.2, 1 at z = 0, 0.5, 1 under 1, 0.8, 1 at z = 1, 1.5, 2).
Their union builds, with 12 vertices, 20 edges and 10 faces. A brick over
y < 0.1 cuts it across two sides of the rim, and both parts build, to the
volume of the whole. **The union of the two parts refuses**, in both orders:

    Escalated { decision: Coincidence(SectorSide, Moot), predicate: EntersRead::Enters }

| ε | margin, in the two orders |
|---|---|
| 1e-6 | −2.5e-6, −2.5e-6 |
| 1e-9 | 4.8e-9, 4.8e-9 |
| 1.37e-12 | 3.2e-12, 3.5e-12 |

A loft cut in two unites again
(`crates/sweep/tests/a_cut_loft_unites_again.rs`). What is new here is the
corner at which the cut crosses the rim: four walls of two lofts, and the two
cut edges, one in each loft's walls, that run on into one another smoothly.
The cut's own shape does not matter: a corner brick, a half-space at x = 0
and a leaning plane give parts that refuse in the same place.

**A creased stack refuses its reunion too, in another place.** With 1, 1.2, 1
in both lofts, cut across the rim upright or leaning, both orders at 1e-9:

    CurvedPairUnsupported { site: InteriorLoopGuard, kind: Nurbs, other_kind: Nurbs }

So do the smooth stack and the creased one cut level, 0.001 above the
rim. So the smooth stack cut across may meet that guard as well, once its corner
is read.

## Where

Not traced to its corner. The reading is the one of
`work/splice/two-copies-of-one-cut-edge-are-measured-as-sector-bounds.md`,
which is met at the least ε alone, and here at every ε.

## Done when

The two parts unite to the whole's volume, in both orders at the three ε,
with a row, for the smooth stack and for the creased one.
