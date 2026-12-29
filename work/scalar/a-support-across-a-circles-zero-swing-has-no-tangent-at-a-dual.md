---
id: a-support-across-a-circles-zero-swing-has-no-tangent-at-a-dual
kind: issue
title: A torus's support along its axis, and a circle's extent along its axis, root the swing at zero, so a dual's cover has no tangent there
status: open
opened: 2026-12-24
priority: P3
cost: M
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

Followed and clear (2026-12-24): `geom-brep`'s `harmonic_sup_scalar`, the
same root over two zeros, and `harmonic_sup`, whose inner root is zero for
every circle (`crates/geom-brep/src/harmonic.rs`). Every reader makes them a
term of a certificate's bound or the margin of a class gate, which a dual
decides on the value; the readers of a stored bound ask
`CertifiedEnclosure` or `Certifies`, which no dual implements. So no dual
that needs the tangent is known to reach either.

## What would close it

At a zero read on the value, form the end from the parts and take no root,
as `pcurve_cache.rs` `coefficient_span` does. `|p| + |q|` is the same zero
too, but where it then passes several ties of `min` and `max` it can read a
slope that neither side has. The covers are
bounded on `Real`, which has no value read, so either the bound rises to
`SpanLocate` or the reading is one step of `geom-core` that every such
root calls. The row above then reads all three axes.
