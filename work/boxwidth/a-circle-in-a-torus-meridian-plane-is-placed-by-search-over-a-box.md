---
id: a-circle-in-a-torus-meridian-plane-is-placed-by-search-over-a-box
kind: issue
title: A circle in a torus's meridian plane is placed by search, so a rod at a pipe's bend certifies over no useful box, though the plane cuts the torus in two circles
status: open
opened: 2026-12-28
priority: P2
cost: M
---

Of 150 drawn documents with a boxed length, 91 refused on a circle's crossing whose root is searched for. **44 of them
are a circle against a torus, in a plane that holds the torus's axis**: a rod or a block's edge at a pipe's bend. At
±1e-6 they refuse as the discs did before their root was in closed form
(`work/boxfinish/two-discs-that-overlap-union-over-no-box.md`): a searched root is one number for the box, and the
residual there is as wide as the members' movement.

**What is there to use.** In its meridian plane a torus is two circles, so the crossing is a circle's with a circle, a
first harmonic, and `geom::crest_roots` solves it. `parallel_roots` in `curve_face/circle_torus.rs` already takes the
sister pose (the circle's plane square to the axis) by its two contour circles, but places each root by search.

**Not tried**, and to be shown first: that the plane holds the axis is decided by a margin within ε, and a plane off by
that much cuts no circles. How far the closed root then stands from the true one has to be bounded and shown within ε,
as `circle_roots::root_shift` does for a circle nearly square to a wall.

**Read the count with care.** The documents share one ground plane and every bend starts on it, so the meridian plane
comes up more than it would in drawn work. Six of the poses have no crossing at the middle member at all.
