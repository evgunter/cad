---
id: a-turned-seamless-drum-refuses-its-tangent-split-at-interval
kind: issue
title: A seamless drum split by a plane touching its top rim at one point refuses at Interval once the drum is turned or mirrored, the ring path's turn length undecided, though it splits as built and at f64 in every pose
status: closed
opened: 2026-12-17
closed: 2026-12-29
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

## Two pocketed drums that refuse in the same reader (PR 10929)

The seamless drum of radius 1 and height 2, split level at `Interval`.
`topo::split` refuses `Join(Escalated(..))` in the ring path, where `f64`
splits:

- a pocket `x ∈ [−3, −0.5]`, `y ∈ [−0.2, 0.2]`, `z ∈ [0.7, 1.3]`, cut at its
  roof `z = 1.3`, facing either way: `RingPathRead::LineAcross`, read
  `[−1, 1]`. Cut at its floor it splits.
- two pockets, `x ∈ [−0.2, 0.2]`, `y ∈ [−3, −0.5]`, `z ∈ [0.7, 1.3]` and
  `x ∈ [−0.2, 0.2]`, `y ∈ [0.5, 3]`, `z ∈ [0.7, 1.1]`, cut at `z = 0.7`
  facing down: `RingPathRead::Turn`, read `[0, π]`. Facing up it splits.

A third such pose is pinned:
`an_undecided_side_of_a_divided_ring_escalates_at_interval`
(`crates/topo/tests/a_band_cut_at_its_hole_alone.rs`).

**Since PR 11053** (GREEN, lane A, 2026-12-26): the drum as built and a
hundred units out refuse the same split at `Interval` too, at every ε, at
the ring path's turn (margin `[0, 1.665]`, no terminal sliver), which an
agreeing ladder no longer passes over a box. So no pose splits at
`Interval` on main now; the row's second answer ("the as-built split is
deciding a length it cannot see") is where main stands.

## Closed (2026-12-29): each of these splits builds

Since PR 12090 this tangent split builds at `Interval`, as
built and a hundred units out at every ε, and turned and mirrored where the
section's enclosure is inside ε
(`work/curve/an-arc-held-sections-anchor-carries-its-frames-enclosure-at-interval.md`
has the widths). The ring path still leaves the chord's middle open, and the
arrivals after it read the side. The three pocketed drums above split too, facing
either way, at rest and at their closed forms, at ε 1e-9 and 1.37e-12. So the
section "Since PR 11053" no longer holds.

Held by `a_band_cut_at_its_hole_alone` (`a_divided_rings_side_is_read_at_interval`,
`a_cut_level_with_a_pocket_splits_at_interval`), by
`a_sliver_whose_wall_closes_a_lens_at_one_vertex` and by
`splitting::lens_rest_rows`; `lens_fixture::sliver` has lost its `None` arm. The
turned and mirrored slivers' section width at the least ε is the CURVE row's.

With the drum's touch moved by ±1e-7, 20 of 100 splits refuse
`UnpairedCrossings` at both scalars alike (traced for SECTARMS): a refusal in
the band, which no test pins for this drum.
