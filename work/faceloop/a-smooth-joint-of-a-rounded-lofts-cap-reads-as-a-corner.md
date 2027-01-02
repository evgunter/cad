---
id: a-smooth-joint-of-a-rounded-lofts-cap-reads-as-a-corner
kind: issue
title: face_loop_joints calls a smooth joint between two walls of a loft a corner
status: open
opened: 2026-12-29
priority: P2
cost: E
---


Found 2026-12-29 (CENSUSREAD, `spline-face-direction`, PR 11499), by reading
and then measured.

`wedge_of` (`crates/topo/src/loop_joints.rs`) answers `Corner, Stored` for every
edge described as an `Intersection`, "a crease, no margin read". That is not what
every such description says since `geom_brep::SharedRow`: an `Intersection` whose
witness is a shared row may cross or touch along it, and the row's own contact
class says which. Two walls of a loft that run smoothly into each other, as a
straight side into a round corner, are stated so.

**Measured:** a loft at degree 1 from a 1 by 0.8 m rectangle with its corners
rounded at 0.2 m to one of 0.8 by 0.6 m rounded at 0.1 m, 1 m above. Its lower
cap's outline has eight joints, all of them smooth, and `face_loop_joints` reads
all eight as `(Corner, Stored)`.

## Done when

- An `Intersection` with a shared row is read by its row's contact class, and the
  cap above has eight tangent joints; a loft of a square keeps its four corners.

## Read alike

Other places that take the description's name for the contact, from the same
search, by reading alone. None was seen to answer anything false: `boolean/edge_join.rs` (`Locus::Transverse`, whose class is then asked,
so such a vertex is not joined), `replace_face.rs` (`SectionVerdict::Tangent`),
`offset_axial.rs` (`tangent_pairs`), and `splitting/finish.rs`, which states such
an edge again as `OnPair` where one of its faces moved.
