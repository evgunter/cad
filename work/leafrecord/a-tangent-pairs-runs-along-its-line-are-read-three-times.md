---
id: a-tangent-pairs-runs-along-its-line-are-read-three-times
kind: issue
title: A tangent pair's runs along its line are read three times by the glue door, each from the faces' boundaries anew
status: open
opened: 2026-12-28
priority: P2
cost: M
---

For two faces on carriers that touch along a line, the glue door cuts the line at the faces' boundaries and places the
runs between three times:

- `boolean::verify_distinct`, through `touch_at_rest::touch_reach_of`, for how far the two run off the line;
- `census::one_carrier::stand_along`, by each face alone (`line_runs::pieces_in_face`), for whether they meet;
- `boolean::tangent_extent`, through `touch_reach_of` again, for the arm that the glue keeps.

The first and the last ask the same thing. The second asks each face by itself, and the runs that both hold are where
its two answers meet. So one reading per face, kept on `boolean::Tangency`, could serve all three. Not done with
`stand_along`'s change: the first and the last are on the record of every glued tangency, and moving them moves it.

**Not measured:** what the two readings cost.

**Closes when** the line is cut and placed once for each face of a pair.
