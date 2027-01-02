---
id: a-seam-vertex-is-footed-by-the-files-order
kind: issue
title: Which end of a drill's seam is built first goes by the file's order, and at few digits one order imports and another refuses
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Found by the second review of PR 11743 (note n8), and run again here; on main too.

Seed 18 of the review's survey, a drilled loft, cut to 8 digits and read at the
1e-7 m that those digits are good for, in 8 orders of its records: 5 import, and 3
refuse one vertex of the drill's seam (`VertexBuilt`, 1.035 of the file's
uncertainty). The review had 6 and 6 of 12. On main the same kind of vertex moves by
0.067 of it with the order, in seed 7 cut to 7 digits.

A seam's carrier waits on its built ends (`Deferral`), and neither end is fixed by
a construction, so `build_vertices` (`crates/step-import/src/build.rs`) puts the
first free vertex that it meets on a carrier (`footed`), and the other follows from
it. Which is met first is the file's numbering. An order that puts first the end
that the file prints less well moves the other one past the band.

## Done when

The file imports or refuses alike in every order, and so does seed 7's, with its
vertices the same.
