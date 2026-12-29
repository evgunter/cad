---
id: a-flat-seat-on-a-rim-leaves-the-rims-wall-undecided
kind: issue
title: A flat seat on a round rim is found, and the wall that stands on the rim is left undecided
status: open
opened: 2026-12-25
priority: P1
cost: H
---

A block over a round hole, a round post standing on a plate, and a block
that hangs over a plate's rounded corner are ordinary seats. The region door
reads the two flat faces, and the census finds their rest. The document still
reads "could not look": the hole's, the post's or the corner's wall meets the
other flat face along the rim, and
`crates/topo/src/census.rs` `backstop_face_proximity` refuses every pair with
a curved side that no direction parts (`Undecided::CurvedWithinReach`). So no
row of the seat is recorded.

Held today by `crates/editor-core/tests/flat_seats_with_arcs.rs`
`a_seat_over_a_rim_is_found_and_its_wall_is_left`, which turns into a quiet
seat when this lands.

**What would settle it.** The wall stands on the flat face's plane: it lies
on one side of it, and meets it steeply, along the rim alone. The rim also
bounds the flat face across it, which lies on that plane, and that face and
the other flat face are a pair the census decides. So what the wall can share
with the other face is on the boundary of a pair that is already read. The
same argument is made for two flat faces in
`crates/topo/src/census/in_plane.rs` (`arcs_in_sight`, `feet_on`). A curved
face needs its own bound on how far from the rim it can still be within the
band of the plane, which a cylinder square to the plane gives exactly.

This is not the seat of one curved face on another
(`work/atrest/the-census-cannot-record-a-curved-seat-between-two-solids.md`).
