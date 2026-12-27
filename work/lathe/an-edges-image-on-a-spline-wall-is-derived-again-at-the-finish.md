---
id: an-edges-image-on-a-spline-wall-is-derived-again-at-the-finish
kind: issue
title: A Boolean derives an edge's image on a spline wall for its description, and again at the finish
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P2
cost: E
---

A cut edge on a spline wall has a fitted image, and its derivation with its
proof (`nurbs_iso_derive` to `admit_general_image`,
`crates/topo/src/pcurves/mint.rs`) is one of the dearer parts of a cut. A
Boolean did it twice for each such edge: `describe_edges`
(`crates/topo/src/boolean/ops.rs`) reads the wall beside the edge through the
image and drops it, and the finish derives it again for the row. The
describer reads a stored row where there is one.

So `describe_minted_edges` completes the spline faces that its edges bound
before it describes them, by the finish's own door
(`pcurves::complete_faces`), as an edge join does for the faces that it keeps
(`complete_faces_beside`, one function for both). The finish keeps the rows.
Rows: `crates/sweep/tests/an_edges_image_on_a_spline_wall_is_made_once.rs`.
