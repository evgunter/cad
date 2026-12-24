---
id: two-circles-in-leaning-planes-that-cross-twice-read-no-meeting-with-the-small-one-first
kind: issue
title: Two closed circles that cross twice read Ok(0) with the small one first: the centres' distance is laid in the first circle's plane, which leans
status: open
opened: 2026-12-24
priority: P0
cost: E
---

Found in the review of the fix of
`two-meetings-the-ends-find-at-one-root-are-taken-for-both-roots`. A wrong
answer, on main as on that fix, with the default band at `f64`.

## The pose

A large circle of radius `1 m` about the origin in `z = 0`. A small one of radius
`5 µm` about `(1, 0, 0)`, its axis leaning `0.18 mrad` toward the large one's
centre, so it lies within `0.9 ε` of the large one's plane. Both are closed. They
cross twice.

- The large one first: two meetings, or a refusal.
- **The small one first: `Ok` with no meeting.**

The row is `a_small_leaning_circles_two_crossings_are_said_in_either_order`, on
the branch `review/one-root-1` in
`crates/geom-brep/src/curve_pair/one_root_review_rows.rs`. Red on main.

## Why

`crates/geom-brep/src/curve_pair/pose.rs` `coplanar_circles` drops the part of
the centres' offset that lies along the FIRST circle's axis, and takes the length
of the rest for the distance between the centres. Two planes that are one to
within the band over the small circle are not one over the metre between the
centres: `1 − cos(1.8e-4)` of a metre is `16.2 ε`. The roots are then solved for
a pair that much nearer, placed `16.2 ε` off along the small circle, and read off
the large one. With the large one first the offset is square to its axis, and
nothing is lost.

## Owed

The distance laid where the two planes are one to within the band, in either
order, or a refusal where no plane is. The extremes that the touch is read from
are the same distance, so they are asked too, and so is the one-circle reading
beside them. Look at the other arms that read two planes as one
(`coplanar_ellipses`, the pair's own `slant`).

**Closes when** the row is green in both orders, and a search over leaning pairs
of unequal circles finds no order that answers with fewer meetings than there are.
