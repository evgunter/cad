---
id: a-run-past-a-closed-charts-seam-is-proved-on-the-nets-extension
kind: issue
title: The run's proof reads a closed spline wall past its seam on its net's extension
status: closed
opened: 2026-12-29
closed: 2026-12-30
pr: 12377
branch: censusread/run-sheets-past-a-seam
priority: P1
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

**It proves apart walls that cross** (the recheck of PR 11499, 2026-12-30): a C
whose jaws' upper walls are charts closed in `u`, their keel's image from 0.6 to
1.24. At `u = 1.112` the net's extension has the walls 0.197 rad apart where they are
at −0.113, and `keep_apart` answers `Ok` within 65,536 pairs at ε = 1e-6, 1e-9 and
1.37e-12. No operation is known that makes such a body.

## Done when

- A piece past the seam is read on the net's domain, and one that lies across the
  seam on both sides of it, with a row that is red on the extension.

## What was done

`geom_brep::window_in_domain` names a piece's box in the chart's domain, on both sides
of a seam that it meets, and answers none for one past an open end.
`census::ground` refuses an image past an open end too, and reads how far a point
stands off its sheet on the net and not on the extension. The rows are
`census::past_seam_rows`.
