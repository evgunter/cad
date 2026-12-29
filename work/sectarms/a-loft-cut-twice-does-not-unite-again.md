---
id: a-loft-cut-twice-does-not-unite-again
kind: issue
title: A loft cut at two heights refuses the union of its pieces at the interior-loop guard
status: open
opened: 2026-12-24
priority: P0
cost: M
---

## What

A loft is cut at z = 0.6 and z = 1.3 into three pieces, each its
intersection with a slab, and every piece builds. Their union refuses at the
first pair, at ε 1e-6, 1e-9 and 1.37e-12, on both lofts tried: a square barrel (half widths 1,
1.2 and 1 at z 0, 1 and 2, degree 2) and a square turned 0.2 rad a station.

| union | refuses |
|---|---|
| in steps, bottom and middle first | `CurvedPairUnsupported`, site `InteriorLoopGuard`, two splines |
| in steps, middle and top first | the same |
| one n-ary union | the same, judging the bottom against the middle |

This was seen on a local tree with PRs 10392, 10706, 10489, 10732, 10458 and
10531 together, where the same lofts cut once in z unite. Main stops the
pieces earlier, as `work/sectarms/a-loft-cut-in-two-does-not-unite-again.md`
says.

## Cause

**In steps**, answered: the walls refused are neighbours. Past the second
cut a corner seam is an edge of neither of two pieces, so the guard's
reading, over the two whole charts, met the section there with nothing
handed in for it. A side that both walls hold over its whole length is
handed in whole now (`crates/topo/src/boolean/spline_known.rs`,
`whole_side`). With that in on the same local tree both lofts unite in
steps, from either end and with the last union's operands either way round,
at ε 1e-6, 1e-9 and 1.37e-12: 6 faces, 12 edges, 8 vertices, the loft's
volume and area to 9e-16, and a closed mesh.

**As one n-ary union**, open: it refuses the bottom against the top, which
do not touch, with `FallbackExtentUnsupported`.

## Done when

Both lofts, cut twice, unite in steps from either end and as one n-ary union,
to the loft's volume and area, with a closed mesh. The class of three that
the n-ary union may read is
`work/sectarms/an-edge-whose-certificate-names-neither-record-of-its-class-refuses-it.md`.

- 2026-12-28 — on main at 0a429e6f53 both lofts unite in steps from either
  end at 1e-6, 1e-9 and 1.37e-12. The n-ary union refuses as above at each.
