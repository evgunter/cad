---
id: a-faces-interior-witness-is-searched-for-on-the-record-so-a-hole-sliding-under-a-tried-point-refuses-the-leaf
kind: issue
title: A face's interior witness is searched for on the record, so a hole that slides under a tried point refuses the leaf
status: closed
opened: 2026-12-25
priority: P1
cost: M
branch: boxfinish/a-square-hole-that-slides-certifies-once-cut
pr: 11155
closed: 2026-12-25
---


**The document.** A 3 x 3 plate with the square hole `(1+s,1) (2+s,1)
(2+s,2) (1+s,2)`, `s = 0 ± 1e-3`, extruded 1 m, its lower half cut off by a
slab (`probe/cut-sketches` on `boxfinish/probe-cut-sketches`, 9907774509,
`then=cut "only=square hole slides"`). On main 8ab2b68630 at the default ε it
certifies in 0 of 12 leaves: 10 `FlipCrossing` on `topo::LoopRead::OnPolygon`
and 2 out of budget. Every member built at `f64` builds, as a plate with a
hole.

## Who asks, and why

`boolean::join::resolve_roles_geometric` asks which side of the plate the
slab's cut face lies on, through `shell_witness::complex_side` and
`stands::ladder`. That face is the plate's own section, so its vertices and
edge middles all lie on the plate, and the ladder reaches its third rung, a
point inside the face. `stands::face_interior_point` looks for one: the
centroids of three consecutive corners, then the middles of two corners, the
first that `point_in_face` certifies. A plate of side 3 has its corner
centroids at `(1,2) (1,1) (2,1) (2,2)`, which are the hole's corners at the
nominal.

Every tried point is read on the record, so the record says which were tried.
Traced at `f64`, the point `q` against the hole's loop:

| member | read on the hole | the witness |
|---|---|---|
| `s < 0` | `(1,2)` on, `(1,1)` on, `(2,1)` off | `(2,1)` |
| `s = 0` | all four on, and ten more points tried | `(2.5,2.5)` |
| `s > 0` | `(1,2)` off, at once | `(1,2)` |

Which point it is decides nothing: each lies in the face, and the ladder's
premise is that every point of the face off the plate's boundary is on one
side of it. No body differs.

`round hole slides` and `square hole, level with a notch` certify because the
first point tried clears the hole at every member.

**The cure.** The side is one question, and the points tried are steps of its
route: the same reader and the same cure as
`a-section-loops-side-leaves-the-witnesses-it-passed-on-the-record-so-a-round-hole-that-grows-parts`.

**Done** when the document certifies whole.

## Closed

PR 11155. `shell_witness::complex_side` is one question, and the document certifies in one leaf at `h` = 1e-3 (`crates/editor-core/tests/a_hole_that_moves_or_grows_certifies_once_the_plate_is_cut.rs`).
