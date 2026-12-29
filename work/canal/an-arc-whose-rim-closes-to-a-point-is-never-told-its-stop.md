---
id: an-arc-whose-rim-closes-to-a-point-is-never-told-its-stop
kind: issue
title: An open edge whose whole rim's blend closes to a point is told undecided and never its stop
status: open
opened: 2026-12-24
---


Where a closed rim's ball is caught at one point that every ball's centre
comes to at once, such as a ball at a cone's axis or one in the cap that a
plane cuts off a torus, the whole rim is told its stop as the first. An open
arc of the same rim is told `GrowthRefusal::Undecided`, proved to within
about a ten-thousandth of the stop, however far past it the size asked for
is. A review of PR 10456 saw it on a plane and a cone, a cylinder and a cone,
and a plane and a torus.

The cause is by argument and not measured. A stop is joined to the growth by
a path that is clear of both ends' lines
(`crates/geom-brep/src/growth/stop.rs`, `joined`), and here both ends' lines
run into the stop itself, so no path to it is clear of them.

**An idea for the cure**, the reviewer's: an end's own line that reaches the
critical point proves the stop by itself, since the line is part of the
edge's growth. So the path may end on such a line where the line is carried
to the point.

## Done when

An arc of a cone's rim is told the stop that its whole rim is told.
