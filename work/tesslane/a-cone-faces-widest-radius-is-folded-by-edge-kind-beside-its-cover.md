---
id: a-cone-faces-widest-radius-is-folded-by-edge-kind-beside-its-cover
kind: issue
title: mesh's cone_face_rho_max folds a cone face's widest radius over its edges by their kind, beside the farthest reading of the face's cover
status: open
opened: 2026-12-27
priority: P4
cost: M
---


Found on 2026-12-27 by reading every site that the gate `cover-kind-match.sh`
counted, when the gate was deleted. Read, and nothing run.

`cone_face_rho_max` (`crates/mesh/src/sizing.rs:987`) answers how far a cone face
stands from its axis, from above. It matches on each outer edge's kind: a
circle's radius, nothing for a line, and the stored image's box for the rest.
That is a bound on the region that a face occupies, whose one place is the
face's cover (DESIGN `[one-way.places]`): `topo`'s `Body::face_cover` and
`geom`'s `Cover::farthest_about` the axis.

What it costs today is a second reading, and no wrong mesh is known. The
radius sizes the cone's lattice (`chart_table::ChartRow::of`), so a looser
bound only makes the mesh finer. Before the swap, measure how much looser the
cover is on a face with an ellipse or a spline edge; if it is, the image's box
is a constraint that belongs in the cover's cone arm, and not at this reader.
