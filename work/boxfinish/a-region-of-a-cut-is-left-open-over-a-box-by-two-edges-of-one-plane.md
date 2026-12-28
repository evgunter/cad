---
id: a-region-of-a-cut-is-left-open-over-a-box-by-two-edges-of-one-plane
kind: issue
title: A cut whose tool's solids are flush on a side is left open over a box, where an edge of one ends on an edge of the region read against it
status: open
opened: 2026-12-27
priority: P1
cost: M
---

**Found** re-reading a pose after PR 11914, main f17056fb340, and traced on main 658a3f1cded. The pose is that of
`a-cut-by-a-tool-of-two-solids-that-touch-short-of-the-target-parts-over-a-box`: a block that ends at `x = 2.0001 + s`, cut by
the bar [0, 3] x [0, 1] x [0, 1] and by the prism (2, 3) (2.6, 0) (4, 0) (4, 3) over z in [0.25, 1], assembled. The two are
flush on top and on the side `y = 0`.

Over `s = 0 ± 1e-3` the drive certifies nothing in one leaf. At `s` = -1e-3, 0 and 1e-3 every question is decided. Before PR
11914 (main c5a3ad92638) the box certified, with names that were wrong at some members. With the prism flush on the top alone
it certifies.

**The reading.** The bar's part past the target, `x` from `2.0001 + s`, has an edge along `y = 0`. The prism's slanted edge
ends on it, at (2.6, 0), at every member. Whether the two stand apart is `geom_brep::EdgePairPose::Parallel`, under
`StandsApart` (`screened`, `crates/geom-brep/src/curve_pair/pose.rs`): the offset at the middle of their overlap less the sine
times half the overlap. That is zero at every member, since the crossing is the overlap's end. Over the box the offset is
[0.2922, 0.2956] and the overlap's length [0.5980, 0.6009], and the margin reads [-2.7e-4, 2.7e-4]. The other line's reading,
second in order, gives [-5.6e-7, 5.2e-7]. The two terms move with `s` alike, and no rule shows that they cancel.

**Who asks**: `Through::read_regions` by `descent::met_by` and `overlap::region_meeting` once, and
`LostRegions::read_parts` by `HeldPart::of` twice, both from `Through::restate` (`crates/topo/src/boolean/material.rs`).

**Done when** the pose certifies in one leaf over `± 1e-3`.
