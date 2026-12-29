---
id: over-a-box-the-spread-is-held-only-beside-a-plane-on-a-line
kind: issue
title: Over a box, two images of a shared cell are held to one ε only on a line edge of a plane face
status: open
opened: 2026-12-29
priority: P2
---

## Finding

Over a box, `one_spread` (`crates/topo/src/injective.rs`) holds two faces' images of what they share by what tier 3 decided of each at every member (`recorded_off`). That is read for a side on a line edge alone, and two faces have a sum within ε only where one is a plane whose own residual the symbolic tier proved zero. Not held, and so refused where the values are wider than ε:

| Pair | What is missing |
|---|---|
| Two curved faces on a straight edge | Neither keeps its image's distance from the edge, so each counts ε |
| A curved shared edge, where the images have values | A plane's residual is kept for line edges only |
| A corner at a shared vertex | The corner's residual is read by `corner_on_its_anchor` and not handed on |

No body is known that is refused for one of these.

## Next

Keep, for each edge and each of its two faces, how far that face's image lies off the edge's curve at every member, counted as `geom_brep::Recorded` counts it. Then the sum serves every pair on one edge.
