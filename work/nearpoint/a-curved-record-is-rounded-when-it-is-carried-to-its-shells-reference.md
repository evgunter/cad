---
id: a-curved-record-is-rounded-when-it-is-carried-to-its-shells-reference
kind: issue
title: A cylinder's, cone's and sphere's record is carried to its shell's reference before it is read, which rounds its datum at the datum's distance
status: open
opened: 2026-12-23
priority: P2
cost: E
---

Filed by the torus-shape lane.

## What

A shell's faces are read about a point of the shell. For a cylinder, a
cone and a sphere, `topo::props`' `closed_form_about` and
`quad_lane::closed_form` get there by moving the face's record and loops
by minus that point (`quad_lane::moved_by`) and reading the moved face
about the world origin. The move rounds the datum's coordinates at the
datum's distance from the body: about `1e-13 m` for a centre 700 m off,
`3e-11 m` for one 200 km off. An arm that then reads its anchor's offset
from the datum without rounding (`[geom-brep.face-anchored.shape]`) reads
the offset from the rounded datum, so the flux keeps the datum's rounding
times the face's area. At `Interval` the moved coordinates are no longer
stated points, so `Real::axis_foot` and its like read their plain
enclosures, as wide as the datum is far.

A plane is not exposed, since its offset is read before the move
(`props::plane_offset`), and neither is a torus or a spindle sheet, which
are read with their record as stored (`props::curved_face_about`).

## Cure

The flux of a face read at its anchor is `(a − c)·A⃗ + S(a)` about any
`c`, so nothing needs to move. Give each arm its `about`, as the torus
arm has it, and add it to `curved_face_about`. The last kind to do so
retires `moved_by` for closed forms. It goes with, or after, each kind's
own shape row: `a-cone-wall-far-from-its-apex-measures-its-rounding-at-the-apex-lever`
and `a-sphere-faces-flux-cancels-r-times-its-area-against-its-vector-area`;
the cylinder's arm is ready for it, except that `closed_form_of` also
slides its axis point (`a-cylinder-face-is-re-anchored-before-its-parse-because-the-parse-reads-its-axis-point`).
