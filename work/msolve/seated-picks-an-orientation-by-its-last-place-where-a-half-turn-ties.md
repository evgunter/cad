---
id: seated-picks-an-orientation-by-its-last-place-where-a-half-turn-ties
kind: issue
title: a seat whose turn is a half turn writes an orientation or its inverse, whichever the last place favours
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Found by the review of `oneround/twelve-numbers`.

`editor_core::mate::seat::seated` (`crates/editor-core/src/mate/seat.rs`)
writes `Orientation::nearest` of the copy's pose carried by the least turn.
Where that pose is a half turn, its matrix is symmetric, so an orientation
and its inverse (`x: +y, z: +x` against `x: +z, z: +y`) score the same over
the reals, and the last place of the pose picks between them.
`Orientation::nearest` promises the first of equals, which it keeps only
where the two scores are equal as floats.

In 43 of 60,000 drawn seats, 42 of them turning a direction onto its
opposite, the orientation written was the inverse of the one written before
the poses were `RigidMotion`s. No seat was found to be wrong: both stand the
copy's direction where the mate asks. What it costs is that one gesture can
write either of two charts.

**Done when** the pick between tied orientations is read from something that
rounding does not move, or `Orientation::nearest` no longer promises an
order that it cannot keep.
