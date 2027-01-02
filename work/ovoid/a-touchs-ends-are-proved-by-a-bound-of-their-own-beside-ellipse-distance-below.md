---
id: a-touchs-ends-are-proved-by-a-bound-of-their-own-beside-ellipse-distance-below
kind: issue
title: A touch's ends are proved by a bound of their own, where Ellipse::distance_below bounds the same distance
status: open
opened: 2026-12-26
priority: P3
---


Two pieces of code bound a point's distance from an ellipse from below, over a
box, inside it and out:

- `geom::Ellipse::distance_below` (`crates/geom/src/curves/conic.rs`), by
  Newton's steps to the foot's multiplier at the lane's scalar. The review of PR
  10788 measured it at 0.98 of the distance or more, at random points.
- `RunsBeside::parted` (`crates/geom-brep/src/curve_pair/parted.rs`), which
  proves a touch's ends. Outside it takes the greater of two forms of the
  support line's distance, at a foot that `Level::foot` finds in `f64`. Inside
  it takes `geom::level_clearance`, which is at least `1/φ` of the distance.

One may do for both. That was not tried. What to check first:

- whether `distance_below` proves every end that `parted` does, over the boxes
  of `a_needles_box_keeps_its_touch` above all. A touch is lost, as
  `Undecided`, where the proof fails;
- that it says nothing of the side. `parted` proves that the curve is off on the
  side it runs, so the level's sign would have to be read beside it;
- that it covers the ellipse alone, and `parted` takes a circle too;
- what it costs at `Interval`, two readings for each curve of a touch.

The search needs its own foot either way, since it reads the distance itself and
not a bound on it.

**Done when** `parted` reads `distance_below`, or a line beside it says why it
does not.
