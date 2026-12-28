---
id: a-turned-seamless-drum-refuses-its-tangent-split-at-interval
kind: issue
title: A seamless drum split by a plane touching its top rim at one point refuses at Interval once the drum is turned or mirrored, the ring path's turn length undecided, though it splits as built and at f64 in every pose
status: open
opened: 2026-12-17
priority: P2
cost: M
---

## Finding

Found by EMBEDCORNER's lane `embedcorner/lens-one-vertex` (2026-12-17)
building the body row
`a_sliver_whose_wall_closes_a_lens_at_one_vertex::at_interval::a_sliver_whose_wall_closes_a_lens_at_one_vertex_reads_it_in_every_pose`
(`crates/topo/tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs`).

**The body.** `test_support_fixtures::seamless_drum::<T>(0.53, 1.1)` (radius
0.53, height 1.1, axis `z`), split by `splitting::split` with the plane
through `(0.53, 0, 1.1)`, the top rim's point at azimuth 0, normal
`(−sin 0.2, 0, cos 0.2)`. The plane touches the top rim there and nowhere
else; the piece above is a sliver of one vertex, two edges and three
faces.

**What holds.** At `f64` the split builds the sliver as built, turned 0.7
rad about `(1, 2, 3)`, a hundred units out along `(1, 2, 3)`, and mirrored
across the plane through `(0.1, −0.2, 0.3)` with normal `(1, 2, 3)`. At
`Interval` it builds as built and a hundred units out.

**What refuses.** At `Interval`, turned and mirrored (the two poses that take
the axis off `z`), the split refuses `Join(Escalated(..))` naming
`split_ring_path_turn`: `Quadric::ruled_paths` (`crates/topo/src/ring_path.rs`)
cannot decide the length of the parallel's arc from the turn to `to`, which
is about zero at the touch point, once the frame's rounding is in the
enclosure.

**What is owed.** Either the ring path asks no turn where the two ends share
a parallel at the touch (the arc of length zero is the path's first piece,
which may have none), or the refusal is the right answer and the as-built
`Interval` split is deciding a length it cannot see; one of the two poses'
answers is wrong. The body row pins the refusal at this exit and cites
this file; when it moves, the suite's `sliver` loses its `None` arm.
