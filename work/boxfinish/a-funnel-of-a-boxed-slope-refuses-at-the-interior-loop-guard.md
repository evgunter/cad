---
id: a-funnel-of-a-boxed-slope-refuses-at-the-interior-loop-guard
kind: issue
title: A funnel of one wall thickness refuses over a box of a slope or a height, where a leaning one certifies: whether its cones are of one aperture is not decided there
status: open
opened: 2026-12-28
priority: P2
cost: M
---

**Found** reading boxes of the funnel that `a_funnel_of_a_boxed_radius_records_as_its_members` certifies
(`crates/sweep/tests/a_line_parallel_to_a_cones_generator_crosses_it_once.rs`), in one leaf, `Sym<Interval>`.

**The document.** The solid of revolution (radius, height) (0, 0), (2, 0), (1, 2), (0, 2) less the one of (0, -1),
(2.3, -1), (0.3, 3), (0, 3): two cones of one slope, 0.2 apart.

| what moves, by ±1e-6 | answer over the box | the same with the inside leaning (2.25 for 2.3), on main |
|---|---|---|
| the outside's radius | certifies, as its members | certifies |
| its top radius, so its slope | `CurvedPairUnsupported`, `InteriorLoopGuard`, 2 readings open | certifies |
| its height, so its slope | the same, 6 open | builds, 4 open |

Every member builds. The line across the cone is read alike over the box and at its members
(`a_box_about_a_parallel_line_reads_as_its_members`), so what stops is the pair of cones: their apertures are one at
the middle member and apart at the others.

**Done when** the box certifies, or splits into leaves that do.
