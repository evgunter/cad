---
id: a-corner-in-a-touchs-arc-is-read-by-tangents-outside-the-census
kind: issue
title: The Boolean's, the split's and the link's corner readers read an edge that stops in a touch's arc by its tangents
status: open
opened: 2026-12-24
priority: P1
cost: H
refs: [a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray, a-slits-division-stands-a-vertex-at-a-touchs-reported-point]
---

Found by ATREST's `atrest/corner-in-a-touchs-arc` lane (2026-12-24), in its
sweep for siblings. Read in the code, with no pose that shows it. The census
had the same reading, with six poses, where two gave a false witness.

Two curves that touch stay in the band of each other over an arc, and one of
the two edges can stop anywhere in it. The angle between their tangents there
runs up to about `√(2zκ)` either way, which is definite at an edge's reach. A
corner reader that takes that sign can put an edge inside a corner that the
touch says it runs beside. These readers do, for two edges of two faces at one
vertex, or a vertex on an edge:

- **`star::corner::corner_holds`**, asked by the cut's fate (`fate.rs`), the
  slit (`slit.rs`) and the overlap (`overlap.rs`, `corners_meet`, where a
  piece's middle is at a vertex of the other face; inside an edge it asks
  `touch_arc::reads`). It reads a
  bound one order down only where the two directions tie.
- **`splitting::section_cones`**, through `validate::wedge_holds_named`.
- **`link.rs`**, whose directions at a point inside an edge are the edge's
  tangent there (`census::half_edge_tangent`), parted one order down
  (`second_order`) only where they tie.

`validate`'s pinch reading (`TieReads::sector_holds`) is of one face's own
corners at one vertex.

**What a fix can use.** The census asks the carriers for the touch
(`touch_arc::about`), and how each two edges leave the point
(`census::RayReader::of`, `touch_arc::beside`). `ray_order::Pairs` puts the
order of the four together, and reads no middle. PR 10741 gives most of the
readers above another reading, `edge_side`, which walks out from the point to
where the edge first stands clear. By its module text that answers such an
arc wherever both edges run to clear. Where one ends inside the arc it
refuses. Whether it does so with the first point up to the zero off the other
edge was not checked. `link.rs` is in neither.

**Done when** each of the readers is given a kiss and a nested touch whose
edge stops `0.9ε` short of the extremum, at it and past it, and its answer
does not move.
