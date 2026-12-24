---
id: a-support-across-a-circles-zero-swing-has-no-tangent-at-a-dual
kind: issue
title: A torus's support along its axis, and a circle's extent along its axis, root the swing at zero, so a dual's cover has no tangent there
status: open
opened: 2026-12-24
---


Found by the unit that retired the easy owed re-entries, whose first site
(`a-straight-chart-images-span-box-has-no-tangent-at-a-dual`) is the same
defect in a chart image's span box.

`Torus::support` (`crates/geom/src/cover.rs:1759`) reads
`m = (p.powi(2) + q.powi(2)).sqrt()`, `p` and `q` the direction's
components across the ring's axis. Along the axis both are exactly zero,
and a dual's root at zero divides its tangent by zero. Observed on an elbow
built at `Dual64` whose radii move
(`crates/sweep/tests/a_torus_walls_boxes_move_with_the_model.rs`, its loop
over all three axes): the wall's cover along the ring's axis has the base
build's value and a tangent that is not a number, where a central
difference of `f64` builds is `0.2`. The row reads the two axes across
until this is closed.

The same root, read off the code and not observed:

- `ArcWindow::at_crest` and `ArcWindow::extent`
  (`crates/geom/src/curves/boxes.rs:166`, `:172`): a circle's extent
  along its own axis, where both coefficients of the height are zero;
- `ConicPoly::swing` and `offset_crests`
  (`crates/geom/src/curves/conic/polynomial.rs:1029`,
  `crates/geom/src/curves/conic.rs:1138`): the same of a conic lying in a
  plane square to the direction.

No verdict moves with it: a dual decides on the value.

## What would close it

At a zero read on the value, the swing is `|p| + |q|`: the same zero, with
a tangent (`pcurve_cache.rs` `coefficient_span` says why). The covers are
bounded on `Real`, which has no value read, so either the bound rises to
`SpanLocate` or the reading is one step of `geom-core` that every such
root calls. The row above then reads all three axes.
