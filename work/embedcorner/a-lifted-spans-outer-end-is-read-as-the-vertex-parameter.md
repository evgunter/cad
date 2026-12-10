---
id: a-lifted-spans-outer-end-is-read-as-the-vertex-parameter
kind: issue
title: A lifted span's outer end is read as the vertex's parameter: a point beside t0, not an enclosure of it, on a wide lift
status: open
opened: 2026-12-09
priority: P2
cost: M
---


## Finding

Found by the review of PR 8827 (`review/census-injective-341.md`, N1,
on `embedcorner/review-census-injective-341`, `531696ab21`). This is a
CLASS, not one site. Cited at main `02a71cadfb`.

- `End::pick` on a lifted span's outer ends reads the end of an
  enclosure as the vertex's parameter. Sites:
  - `lens_leaves`: `crates/topo/src/injective.rs:12528`, `:12538`,
    `:12568`;
  - `lens_graph`: `:12645`;
  - the same convention ("an arc's outer ends") in `graph_pieces` and
    `present_curved_as`.
- On an `f64` body the lift is a point, so this is exact.
- On a body held as enclosures, `lift.of(t0)` can be wide.
  `h.at(at(lo))` and `carrier.deriv(at(lo))` are then values at a point
  beside `t0`, not enclosures of the value at `t0`. Both feed a decision:
  `on_vertex`, and the slope `decide`.
- The zero band most likely covers the difference, but no argument says
  so.

**Not measured:** whether a lens or graph reading is reachable on an
`Interval`-witness body at all.

## Fix

Either read the vertex's parameter as the whole enclosure and carry it
through `at`, `h.at` and `deriv`, or argue at each site that the band
covers the width a lift can have there, with a row that pins it.
