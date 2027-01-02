---
id: a-cut-that-leaves-a-hole-in-a-wall-is-not-measured
kind: issue
title: A cut that takes a window out of a screw's wall is refused, since a wall with a hole in it is not measured
status: closed
opened: 2026-12-26
closed: 2027-01-02
priority: P1
cost: M
branch: finethread/holed-wall
---

A wall that a cut leaves with a hole in it bounds its face with two loops.
`topo::props::quad_lane`'s `stepped_wall` measures a screw's wall from its
flat section where one loop bounds it in rows and columns, and is asked of a
face of one loop alone. The holed wall is refused by name
(`PropsError::ScrewWallHoled`, whose words say the way through below), and the
Boolean refuses its result with it (`BooleanError::ResultInvalid`, the volume
not computed).

**What it takes from a user.** A twisted bar, 4.2 mm by 3.5 mm with a climb
of 10 mm, less a bar of radius 2.1 mm that begins and ends inside it, and
their union. A flat side of such a bar comes near the axis at its middle, so
a cylinder crosses one wall twice and its two ends close a window. A thread's
flank crosses a cylinder once, so a groove cut round a drawn thread leaves no
such hole.

**The way through today** is a tool that runs out of one end of the bar, whose
cut opens the window to that end, or a bar in two lengths joined after the
cut.

## Done when

A wall bounded by several loops of rows and columns is measured. Green's sum
over all the loops' rows is the same sum. What it needs besides is that no two
loops meet, and that each hole lies in the outer one, which one loop's own
order does not say. A test holds a window's volume to a closed form.

## Closed

`topo::props::quad_lane`'s `screw_wall` (`stepped_wall` above) measures a wall of any number of
loops of rows and columns. `region_parts` shows first that they bound one
region, by comparing the lines, each one exact number: no loop meets itself
or another, one holds all the rest and runs the other way round from them,
and none of those holds another. Where that is not shown the wall is refused
as before (`PropsError::ScrewWallHoled`).

What is left is the time that two other readers of the same loops take on a
long wall: `a-window-in-a-screws-wall-is-placed-by-the-walls-cells`.
