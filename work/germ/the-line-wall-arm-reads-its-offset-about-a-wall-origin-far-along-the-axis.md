---
id: the-line-wall-arm-reads-its-offset-about-a-wall-origin-far-along-the-axis
kind: issue
title: The line × wall arm reads the line's offset from the axis about the wall's stored origin, which rounds at that origin's ulp when it lies far along the axis, and the line × quadric quadratics charge their shift's rounding
status: open
opened: 2026-11-22
---


Filed by GERM's `germ/plane-pose-far-frame` lane (the plane pose's
far-frame re-pose), from its sweep for offsets formed about a stored
origin far from the geometry in the curve × face pose and doors.

## Finding

A cylinder's (and the line × quadric door's) axis origin is free along
the axis: nothing ties it to the face's stretch of the wall. The line ×
wall arm reads the line's offset from the axis about that origin:

- `curve_face::pose::line_wall_read` (`crates/geom-brep/src/curve_face/pose.rs`)
  forms `at_mid = wall.distance(line.origin + d·mid) − radius`, and
  `geom::Line::distance` / `geom::Line::param_and_offset`
  (`crates/geom/src/curves.rs`) take `p − origin` first. With the wall's
  origin a megametre along the axis from the line, each component of
  `p − origin` rounds at `ulp(1e6) ≈ 1e-10`, past the zero band at ε
  1e-12: the same far-frame cancellation the plane pose had, across the
  axis instead of across a plane.
- `curve_face::line_quadric::wall_quadratic` forms `w0p = wall.offset(q)`
  the same way, and `Centred::charged` / `Centred::disc_bound`
  (`line_quadric.rs`) charge the re-centring shift's rounding
  (`rounding_charge(far·near)`), which `[simple.conditioned]` says to
  re-pose rather than charge.

The plane's case was re-posed by `Real::difference_dot` (compensated
`(q − o)·n`, `geom::plane_offset`). The perpendicular offset
`(p − o) − a((p − o)·a)` wants the same: the error-free differences
`p − o` carried as pairs into the projection.

## Settles when

The line × wall arm's offset and the wall quadratic's `w0p` are formed
well conditioned where the arm decides, measured by a far-origin row
(a wall stored `far` along its axis from the line, ε 1e-12, read
against an exact oracle), and `Centred`'s charge is gone.

## The shift's charge is gone (`oneround/line-foot`, PR 9015)

The line × wall and line × sphere quadratics charge nothing now: both
are read about the line's closest approach to the axis or the centre,
clamped to the run, off the moved offset `w₀ + d·shift` with
`w₀ = q − origin` (`line_quadric::Moved`, its two readings met at the
box scalars), and their roots are read on the discriminant's definitely
positive arm as exact. `Centred::charged`, `disc_bound` and the root
slack are deleted for the wall and the sphere; the cone keeps its charge
(`line_quadric::ConeCharge`; its re-posing is
`work/oneround/a-line-against-a-cone-forms-its-quadratic-from-the-apex.md`).
The edge door reads the wall and the sphere about the closest approach
too, where it read the line's start.

What is left of this row is its first half: `wall.offset` and
`geom::Line::distance` still form `p − origin` about the wall's stored
origin, so a wall whose origin stands far along its axis rounds the
offset at that origin's ulp. For an origin inside the session box (1 km)
that rounding is the coordinates' floor, which the run's admission rule
covers; for one past the box it is a stored form owed a re-mint (the
origin moved along its axis to the face's stretch), not a charge.
`oneround/apex-gap` is moving `geom_brep::intersect`'s hand-spelled
plane offsets onto `geom::plane_offset`, the reading two designers agreed
on for this shape.
