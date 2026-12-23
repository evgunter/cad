---
id: a-walked-faces-shape-is-parsed-twice
kind: issue
title: mesh: a walked face's shape is parsed twice, by walkable on the lift's rows and by Rows::of on the trim polygon
status: open
priority: P4
cost: M
opened: 2026-12-07
---


## What

Whether a cylinder or cone face is walked is decided from its lift:
`trimmed::walkable` (`crates/mesh/src/trimmed.rs`) reads each of the
outer lift's rows through `straight_row` (a ruling, a rim, or `None`
for an image on no coordinate line, which makes the face not walkable)
and counts runs of rims with `ruled_walk::rim_runs`. The walk then
parses the same shape a second time from a different input:
`trimmed::walk_face` turns the trim polygon's edges into a `line`
vector with `is_straight` (a bool per edge, from the `straight_sides`
table) and hands it to `ruled_walk::Rows::of`, behind an
`unreachable!` that states the two parses agree.

Filed from unit 6's review (PR 8613); the ruling there was not to
change what decides the walk after both delta reads.

## What a single parse would have to answer

`Rows::of` alone cannot be the one parse. It takes a bool per side,
so it cannot tell a rim from an image on no coordinate line: both are
`false`, and a face whose loop has such an image would be read as
rims and walked. `walkable`'s `Option<bool>` refuses that face to the
lattice. One parse would have to:

- answer per traversal ruling / rim / neither, and refuse "neither";
- count the runs of rims and check them against the apex (`singular`),
  as `walkable` does;
- give the rows and sides by polygon index, as `Rows::of` does, after
  the chord points are added.

Either the lift-side parse hands `walk_face` its rows (mapped to
polygon indices through the chord pass's insertion), or `Rows::of`
takes the three-valued reading and `walkable` becomes `Rows::of(..)
.is_some()` on the lift's corners.

## Done when

The walk's shape is read once, and the `unreachable!` in `walk_face`
goes with the second read.
