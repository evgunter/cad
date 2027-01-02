---
id: a-window-in-a-screws-wall-is-placed-by-the-walls-cells
kind: issue
title: A window in a screw's wall is placed and shown apart by the wall's cells, which costs time that grows with the turns
status: open
opened: 2027-01-02
priority: P2
cost: M
---

A screw's wall with a window in it is measured from its flat section, by
comparing the rows and columns that bound it
(`topo::props::quad_lane`'s `region_parts`). Two other readers ask the same
of the loops first, and read them off the Bézier cells of the whole wall:
`topo::spline_trim`'s `ring_decks`, which places each ring in its outer loop,
and `topo::spline_trim::loops`' `loops_bound_a_region`, which shows the loops
apart. Each reports a general route ("the place of a ring in its face", "the
region of a face with a ring"). The mesh asks the first as well.

A wall has more cells with each turn, and the window has as many edges as
before. A bar twisted once in 10 mm, less a round bar of 1.9 mm radius that
begins and ends inside it, and less the same bar run out of an end, which
leaves no window (one run of each, ε 1e-9, `topo` at opt 1):

| turns | window | run out |
|---|---|---|
| 1 | 1.4 s | 0.9 s |
| 5 | 4.0 s | 1.3 s |
| 10 | 7.2 s | 2.0 s |

**What is known.** Every loop of such a wall is rows and columns, each held at
one exact number, so which loop holds which, and that none meet, is a few
comparisons: `region_parts` makes them already. What those two readers ask
besides is a gap between two loops in metres against the band, and a deck,
which on a wall that is not closed is none.

**Two proofs of one statement.** `region_parts`, which the volume rests on,
compares exact numbers. `chains_bound_a_region`, which tier 3 rests on
(`crates/topo/src/one_region.rs`), asks each of its statements against the band,
and takes the outline to be `Face::outer`. They were written apart and can drift.
Two cases tell them apart on purpose today: a wall whose outline is recorded as
a ring, and one whose loops stand within the band of each other. Each has its
right volume and is refused at tier 3. So this is no row about time alone: the
rows and columns want one reading, which both ask.

## Done when

A window's place and its clearance are read from its rows and columns where
every image is one, no general route is reported, and the time of the cut
grows with the turns no faster than the run-out cut's does.
`none_but_a_ray_or_a_ring` in `screw_walls_cut_square.rs` then goes.
