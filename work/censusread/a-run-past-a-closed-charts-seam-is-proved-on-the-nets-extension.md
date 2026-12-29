---
id: a-run-past-a-closed-charts-seam-is-proved-on-the-nets-extension
kind: issue
title: The run's proof reads a closed spline wall past its seam on its net's extension
status: open
opened: 2026-12-29
priority: P2
cost: E
---


Found 2026-12-29 (CENSUSREAD, `spline-face-direction`), by reading, on main as
well.

`Side::normal` (`crates/topo/src/census/run_sheets.rs`) reads a spline face's
normal over a piece of its edge as `chart.ders` at the edge's image. Where the
chart closes and the image runs past its seam, that is the net's extension, which
is no part of the face. So `keep_apart` parts two sheets, or not, by a normal
that neither has. `census::ground` read such an edge's direction so too, and
names the image in the net's domain now (`geom_brep::named_in_domain`).

**No body is known that it passes wrongly, or that reaches it.** It takes two
edges that run together beside such a wall, one of them through its seam. No
operation was got to make a touch there: a prism's corner at the rim of
`topo::test_support::straight_barrel` was refused by the booleans in 12 of 12
poses.

## Done when

- A piece past the seam is read on the net's domain, and one that lies across the
  seam on both sides of it, with a row that is red on the extension.
