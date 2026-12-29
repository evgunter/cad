---
id: a-spline-edge-straight-but-for-a-rounding-gets-a-plane-chosen-from-it
kind: issue
title: A spline edge straight but for a rounding gets a plane chosen from the rounding, which may part nothing
status: open
opened: 2026-12-29
priority: P3
---

## Finding

`straight_net` (`crates/topo/src/injective.rs`) gives a straight edge stored as a
spline the plane that a line edge gets, across the two faces. It calls a net
straight where `spline_plane` finds no plane for it, and that finds one wherever
two runs' cross product is not zero as computed. So a middle control point off
the line by a rounding, 4e-16 m, gets a plane whose normal is that rounding's
direction, and not the faces'. Such a plane may part nothing, and the pair is
then refused.

It refuses and never accepts wrongly: the plane is held to the band (`Banded`),
and each side is read off it by its value. No body was found that is refused
for this; merge 6's review read it off the code and a net.

## What to do

Call a net straight where every control point is within the band's zero of the
line, and count how far off they are in the plane's one sum. A net that bows by
less than that now gets its own plane, which the rows of
`second_axis_rows.rs` pin, so they move with it.
