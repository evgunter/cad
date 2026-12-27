---
id: a-dual-leaves-out-a-spheroids-meridian-turning-off-its-axis
kind: issue
title: A dual leaves out what a spheroid's meridian turning off its axis moves the area by
status: open
opened: 2026-12-27
priority: P2
cost: M
---

`IsoFace::over_the_poles` (`crates/geom-brep/src/props/curved/spheroid.rs`)
reads a spheroid face's area as `M` times its sphere face's less `∫ω` over
its parallels, a meridian's being nothing: along it the azimuth is one.
Where a parameter turns the meridian's plane off the axis, or moves it off
the centre, the azimuth is one at the parameter's value and not beside it.
Its rate, `tilt′·∫G(s) dt` along the arc, is not in the dual's derivative,
and nothing says so. An iso rectangle's own form, the mean over two
latitudes, leaves out the same. The volume's derivative is whole, being
the sphere's.

A parameter that turns a meridian about the axis, moves a parallel along
it, or changes either radius is read right: rows in
`crates/geom-brep/tests/a_spheroid_face_measures_its_closed_form.rs`.

`∫G dt` is elliptic, so a dual needs the quadrature that
`a-spheroid-face-with-an-edge-aslant-is-not-measured-at-a-dual` asks for,
and the two are one piece of work.

**True when done.** The rate is read, or the face refuses at a dual whose
meridian's tilt or offset has one.
