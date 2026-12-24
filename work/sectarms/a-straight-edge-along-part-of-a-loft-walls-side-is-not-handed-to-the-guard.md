---
id: a-straight-edge-along-part-of-a-loft-walls-side-is-not-handed-to-the-guard
kind: issue
title: A straight edge along part of a loft wall's side is not handed to the guard, so a boss there refuses
status: closed
opened: 2026-12-24
priority: P0
closed: 2026-12-24
---

A union whose spline walls share a straight stretch that is only part of one
wall's side refuses at the interior-loop guard, in both orders:
`CurvedPairUnsupported { site: InteriorLoopGuard }`, Nurbs against Nurbs.

## Seen

A loft of square sections of half-width 1, 1.3, 1, and on it a boss lofted
from [0, 1] × [-0.5, 0.5], [0, 1.2] × [-0.6, 0.6] and back. The boss's wall at
`x = 1` and the loft's meet along `y` from -0.5 to 0.5: the whole side of the
boss's wall, and half of the loft's. All 8 poses of this kind that the
straight-rim lane (PR 10589) tried refuse there at ε 1e-9.

A square loft slid along its side on another is the same case, with the shared
stretch part of an edge of each.

## Cause

Read off the code, not traced. `shared` (`crates/topo/src/boolean/spline_known.rs`)
asks `crate::pcurves::side_image_of` for the edge's image on the other wall.
For a circle that is `geom_brep::pick_arc_rim`, which measures an arc over part
of a side. For any other carrier it offers the row or column over the chart's
whole domain alone, so a line that runs along part of a side has no image, no
row is handed in, and the boundary pass meets the section along the side.

## Fix

Offer a line's image along a side from its two ends, as `arc_rim_measured`
does an arc's. It stays a proposal: `probe_pick` selects it and
`certify_side_row` decides it. The guard already reads a side that stops inside
the other's (`PairLane::end_caps`), and `stretches` cuts an edge that runs past
the other's end.
