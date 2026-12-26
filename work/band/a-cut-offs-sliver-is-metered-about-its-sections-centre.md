---
id: a-cut-offs-sliver-is-metered-about-its-sections-centre
kind: issue
title: A cut-off's sliver is metered about its section's centre, which stands past the rounding reach where the end face almost holds the crease
status: open
opened: 2026-12-26
priority: P3
cost: M
---


Found by `curve/four-mints`, which holds an oblique end face's ellipse at a
foot of the band, a point of its arc.

`CapSliver::of` (`crates/sweep/src/blend/open/end_face.rs`) reads the section's
centre off the carrier (`the_ellipse.frame().origin()`, under a
`disallowed_methods` expect whose row is closed) and keeps it as `center`. The
region `Ω`, its floors, the section's scaled radius and the point readings
(`clearance`, `beyond`, `line_clearance`, `inside_point`, `outside_point`) are
all formed from offsets to it, so each carries about `u·a` of rounding, `a` the
semi-axis `r/c` at an end face whose normal makes a cosine `c` with the crease.

**Why it matters now and not before.** With the ellipse stored at its centre, a
band whose section's centre passed the rounding reach (731 km at ε 1e-9) was
refused at certification. It is built now:
`fillet_h7_transverse_cap::an_end_face_almost_along_the_crease_cuts_the_band_off_on_its_arc`
carves at semi-axes of 1.0e6 and 1.4e6 m, where `u·a` is 1.6e-10 m. By
arithmetic, not run, the box and the corner's independence margin admit up to
about 6e7 m, 7e-9 m of rounding against an escalation edge of 1e-8.

**What could go wrong**: a hole or a boundary of the end face within that
rounding of the sliver read clear, or refused. The carved body is still gated
at rest, which reads the arc itself. No such body was built.

**Done when** the meter reads from a point of the section's arc: the floors and
the scaled radius need no centre (`Conic::unit_in_plane` reads an arc-held
ellipse from its anchor), and `reach` holds from any point of the section's
closed inside.
`work/curve/the-end-faces-two-conic-reading-takes-each-ones-centre.md` is the
same file's other centre read.
