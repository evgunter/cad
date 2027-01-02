---
id: a-plane-square-through-a-thread-has-no-arm-in-a-split
kind: issue
title: A split plane square to a thread's axis refuses, where the Boolean cuts the same thread at the same plane
status: open
opened: 2027-01-02
priority: P2
cost: M
---

`topo::split` has no arm for a fitted wall (`splitting::classify::armed`), so a
plane through a thread refuses at the gate
(`SplitReduceError::CurvedBooleanUnsupported`), square to the axis or not. A
block subtracted from the thread cuts it at the same plane, by the wall's row
there (`geom_brep::screw_stand::ScrewStand::Row`).

The same gate refuses a plane flush with a thread's end where the body goes on
past it, as a threaded shank split from its head: the wall is then on one side
and its rim in the plane, which no reading past the gate has been shown to
take. Where the whole body is on one side it passes
(`splitting::classify::Near`).

What a cut needs was not read past the gate. It is at least a crossing of each
of the wall's column edges with the plane, the section as the wall's row, and
the finish's half-space reading of a cut wall, which a plane square to the axis
answers by the heights of the wall's edges.

## Done when

A plane square through a thread splits it in two, each part with its volume in
closed form and its walls still screws', and a threaded shank splits from its
head at the joint. A plane that leans through the thread still refuses.
