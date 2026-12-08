
## Closed (2026-12-08, PR 8771)

`region::require_fill_bounds_face` refuses `ChordedLoopsDoNotBoundFace` where two sides traversed once have the fill on different hands, read last in each lane; the disc plate's hole, a hole in a crescent's concave arc, the cone pocket and an obliquely cut cylinder's pocket (the reviewer's witness: the chart lane had the same silent wrong mesh on a cylinder face) refuse at the coarse δ and mesh at the fine ones (`crates/mesh/tests/a_ring_outside_its_face_refuses.rs`). It mends nothing; the cure is the chord-pass rule of `[ev]` PR 8761 (`a-shallow-frustum-walks-into-a-fold`). What the reviews found beside it is `the-planar-lane-reads-no-ring-orientation`.
