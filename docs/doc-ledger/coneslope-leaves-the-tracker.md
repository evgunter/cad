# CONESLOPE leaves the tracker — 2026-12-25

The program is done: a cone stores its slope (PR 10890), and the ladder
that every cone reader decides it by has one home,
`geom_brep::aperture::decided_open` (PR 10791).
It set no exit criteria, so no walk is owed. Its one live row, a turned
cone's long rim near the least ε, went to SHELL, and
`pair_section/cones.rs` is on SECTCONE's ground.

    git show db78f89c8ad0521638bf97c7040c4c7ae6b47d78:work/coneslope/log.md

**For a branch that was open when the slope landed.** Merge main and
compile:

- `half_angle: geom::HalfAngle::fixture(a)` is
  `slope: geom::ConeSlope::fixture_half_angle(a)`, or
  `slope: geom::ConeSlope::fixture(k)` where you hold the ratio `k`.
- A pattern's `half_angle` is `slope`. `.sin_cos()`, `.sin()` and
  `.cos()` are as they were, and `.tan()` is `.get()`.
- **`.get()` is the slope and not the angle**: never take a sine or a
  cosine of it. That compiles, and for a narrow cone a row can miss it.
- `implicit::cone_offset`, `Cover::frustum` and `Cover::cone` take the
  `ConeSlope`.
