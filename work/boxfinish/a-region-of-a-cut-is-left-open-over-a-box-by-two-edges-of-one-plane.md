---
id: a-region-of-a-cut-is-left-open-over-a-box-by-two-edges-of-one-plane
kind: issue
title: Which solids of a tool a cut's face meets is left open over a box, by whether two edges of one plane stand apart, though the face stays 0.4 clear of the solid
status: open
opened: 2026-12-27
priority: P2
cost: M
---

**Found** re-reading a pose after PR 11914, main f17056fb340. The bar, the prism and the block of
`a-cut-by-a-tool-of-two-solids-that-touch-short-of-the-target-parts-over-a-box`, the block's end at `x = 2.0001 + s`. The bar
and the prism are flush on top and on one side, so the cut's faces there are read against each of the two
(`Through::read_regions`, `crates/topo/src/boolean/material.rs`).

Over `s = 0 ± 1e-3` the drive certifies nothing in one leaf, and over `± 1e-6` with the end at `2 + 1e-7` nothing either. Three
questions are left open, all `geom_brep::EdgePairPose::StandsApart`:

- [-2.7e-4, 2.7e-4] twice and [-5.6e-7, 5.2e-7], at ± 1e-3;
- [-2.9e-7, 2.5e-7] three times, at ± 1e-6.

The face stays 0.4 clear of the prism at every member. With the prism flush on the top alone the same boxes certify. Before
PR 11914 (main c5a3ad92638) this pose certified, with wrong names (the row above).

**By reading, not traced:** the two edges lie in one plane, so what is asked is a gap that is zero at every member, and the
box does not see it as zero.

**Done when** the pose certifies in one leaf over `± 1e-3`.
