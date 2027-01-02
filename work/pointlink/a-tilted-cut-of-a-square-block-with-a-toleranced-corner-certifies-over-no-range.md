---
id: a-tilted-cut-of-a-square-block-with-a-toleranced-corner-certifies-over-no-range
kind: issue
title: A square block with one corner toleranced, cut by a plane tilted against two axes, does not certify over ±1e-6 m
status: parked
blocked_on: [a-corner-is-divided-by-a-direction-that-the-kernel-draws]
opened: 2026-12-27
priority: P1
cost: M
refs: [main-red-a-slab-cut-twice-certifies-nothing-for-a-turned-enters-read]
---

A 10 m block standing at the origin, its outline's third corner (10, 10) with one coordinate known to ±1e-6 m, cut through (4.5, 5.5, 5) by the plane of normal (0.6, 0, 0.8). With the corner's x toleranced no leaf certifies, at ε 1e-9 with four leaves allowed; ±1e-3 is refused alike. Its nominal is cut without complaint.

    FlipCrossing { … predicate: "geom_brep::EntersRead::Enters", from: Zero, to: Negative }

## Who meets it

Sixty cuts at `e88b622677d` (59 of them run again on main `7e7e5ac7ebf`, and alike): three outlines, ten planes through that point, and the third corner's x or y toleranced by ±1e-6. The refusals, all of the reading above:

| Outline | 14 cuts tilted against two axes, one of them z | 6 cuts upright or level |
|---|---|---|
| a square | 7 refused | none |
| the third corner at (11, 10), so that one wall leans | 3 refused | none |
| no two walls parallel | none | none |

On the square each of the seven tilted planes is refused under one of the corner's two coordinates and certifies under the other. The planes: normals 25°, 53° (3-4-5) and 65° off, in xz and in yz, and one of 25° the other way.

The upright and level cuts certify, and so do cuts by a plane tilted against all three axes with ±1e-3.

## The cause

By the geometry, and not traced in a run: it is `a-corner-is-divided-by-a-direction-that-the-kernel-draws`. The cut crosses an edge at a point where each face beside the edge has a corner of half a turn, and the kernel divides such a corner square to the edge. On a square block that direction lies in the cutting plane at the nominal. Moving the corner turns the wall, or the edge, and the direction leaves the plane, by 6.0e-8 of its length on the body above. No edge of the body does that.

Computed for each of the sixty cuts, the rule "some such direction lies in the plane at the nominal and leaves it when the corner moves" names the ten that refuse, and no other.

**It is not new.** The same ten are refused on both sides of PR 9980 (`33a3f5633c1` and `e88b622677d`), which turned the twice-cut slab red.

**Done when** the block above certifies in one leaf under either coordinate, with a row on it.
