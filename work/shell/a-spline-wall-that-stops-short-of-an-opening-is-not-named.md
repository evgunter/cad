---
id: a-spline-wall-that-stops-short-of-an-opening-is-not-named
kind: issue
title: A flat wall on a spline face that does not reach the opened face refuses in the offset door's words, and does not name the square end
status: open
opened: 2026-12-28
priority: P3
cost: E
---

## Finding

Where the cavity of an opened shell refuses because its faces have no one
place to meet, `no_flat_end` (`crates/topo/src/shell.rs`) asks at the edges
of the opening beside it whether a flat wall has a place to end there, and
`ShellError::NoFlatEnd` then says which wall and which opened face, and
whether a square end would have a place. For the wall that stops short it moves the kept face's
surface in by `geom_brep::offset_surface` and asks
`offset_derive::section_near` with no spline lane. A spline surface is
offset by a fit and sectioned by a march, and neither is run there, so such
a wall refuses with `ShellError::Face` in the door's own words. The refusal
is true. It does not say that a square end would have a place.

Read off the code, and no such body was built. The rounded box and the
shallow round of `crates/sweep/tests/a_flat_wall_has_no_end_there.rs` are
the analytic cases.

It stops mattering where the square end is what a shell starts at
(`work/shell/a-wall-does-not-end-square-at-an-opening.md`).
