---
id: a-groove-along-a-slots-wall-leaves-two-more-vertices-when-the-slot-is-cut-first
kind: issue
title: A groove whose tip runs along a slot's wall leaves an edge in three pieces when the slot is cut first and in one when it is cut last
status: dispatched
opened: 2026-12-25
priority: P1
cost: M
branch: borders/split-crossing-names
---


Found by the review of the slits' rows. The finished body differs by tool order, which
`[operations.operators]` rules out. Main has it alike.

One `Subtract` from `p = [0,8] × [0,6] × [0,2]` with two tools:

- `a`, a groove from below on the triangle `(3,2) (2,-1) (4,-1)` in x and z, `y` in
  `[1,5]`, whose tip parts the top along `x = 3`;
- `s = [3,4] × [2,4] × [1,3]`, a slot whose wall at `x = 3` stands on that line.

| order | vertices | edges |
|---|---|---|
| `a, s` | 22 | 34 |
| `s, a` | 24 | 36 |

The bodies differ along the line `x = 3, z = 2` alone, on its left side, where the top
meets `a`'s left slant from `y = 1` to `y = 5`:

- `a, s`: one edge;
- `s, a`: three, parted at `y = 2` and `y = 4`, by two vertices that end two edges each.

**The first is right** (maximal edges, `crates/topo/README.md`): on both sides of each of
the two vertices the edge has the same two faces, and nothing else ends there. The
slot's own corners at the same two points are other vertices, on the right side of the
line.

So in `s, a` the output stage's join leaves two vertices that it should take out. Not
traced: likely that the vertices were one with the slot's corners when the join read
them, or that the parting copied them after it.

`borders/merged-walls-in-any-order`, whose last pass glues what the cuts on a curved
wall left, does not change it: measured there, the counts are the same. So the fault is
the edge join's, or of what keeps it from the two vertices, and not the face merge's.

## Read 2026-12-26 (nothing run)

The first guess has a rule behind it. `joinable` (`crates/topo/src/boolean/edge_join.rs`)
takes no vertex whose `PointKey` another vertex of the body also sits on
(`Pass::shared`), so as not to run an edge through a pinch. `free_vertices` lifts
that only for a recorded vertex alone on its point in its own shell. In `s, a` the
two vertices stand on the slot's corners, so if they share those point keys the
join passes them over. The finish's check 11 (`joinable_at_rest`) asks the same
predicate with nothing freed, so it would not report them either.

The second guess has a path too. After a parting (`slit::part_riders`),
`merge_after_parting` (`ops.rs`) returns before its `join_stage` where the second
merge glued no group, though its doc says the edges are joined once more where
anything was parted.
Next step: read off the `s, a` body whether the vertices share a `PointKey` with
the corners, and whether anything was parted.

## Read again and run (2026-12-26)

**One vertex has to stay.** `joinable` in `crates/topo/src/edge_join.rs`
takes no vertex that shares its point with another of its shell: the joined edge
would run through the one that stays, a touch that no record names. Here the slot's
corner stays. Where both can go, their edges are lines and the records tie them
(`tied`), they do, and that was the cause of
`two-pockets-that-touch-a-blocks-walls-refuse-as-the-tools-of-one-subtract`. It does
not change this row.

**Curves are left out too.** Two that touch at a point and are joined there touch
inside both, and nothing names it: a union of a plate cut tangent to a hole's rim
then refuses as `UnrecordedContact`. The same missing record is what this row needs.

**So the cure here is a record.** The body of `a, s` holds the whole edge with the
slot's corners on it, so a boolean can record such a touch. In `s, a` the join would
have to make the record as it joins.

**The guess about the parting** ("the parting copied them after it") is not checked
for this scene. For the pockets it held: a wall is parted after the first join, and
the join after the parting ran only where faces had merged. It runs always now.

`a_vertex_beside_a_corner_that_stays_is_not_joined` (`crates/sweep/tests`) holds the
two bodies as they are.
