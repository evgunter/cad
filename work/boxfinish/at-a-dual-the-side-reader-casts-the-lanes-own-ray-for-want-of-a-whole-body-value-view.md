---
id: at-a-dual-the-side-reader-casts-the-lanes-own-ray-for-want-of-a-whole-body-value-view
kind: issue
title: At a dual the side reader casts the lane's own ray, for want of a whole-body value view
status: open
opened: 2026-11-29
priority: P3
cost: M
refs: [the-side-readers-ray-rides-the-body-it-reads-over-a-box]
---


Filed by the fixed-ray unit
(`the-side-readers-ray-rides-the-body-it-reads-over-a-box`, branch
`boxfinish/fixed-ray`), by ruling: file it, do not build it.

**What is there.** The side reader's aimed ray is a place wherever the
scalar holds an aim door (`topo::AimDoor`, through
`AtRestPolicy::aim_door`): `f64`, the probe, `Interval`, `Sym`. A dual
holds none, since the place is a bracket read and no ray of duals can
be built from a place (`geom::LinePlace::line` is
`T: Real<Value = T>`). So at a dual `side_reader::aimed_line` casts the
lane's own ray, the aim and direction with their tangents, as main
does: the ray rides the body's tangent, and each reading carries the
tangent of a line no one chose.

**Why it is harmless today.** A dual decides on its value alone (DL1,
DL3), and at a dual's value the lane's ray and the place are the same
line, so every decision the walk takes is the one the place would
give. What differs is only tangents on scratch that no output keeps.

**What would make it one reader.** A whole-body value view: the body
read without its tangents (`Real::without_tangent` of every scalar it
holds, as `geom`'s `value_view()` does for one curve or surface), the
reader run on that at the dual's value scalar with its door. `topo` has
no such view of a `Body`.

**What closes it.** The view built and the dual arm of
`side_reader::aimed_line` gone, or a ruling that the dual arm stays.
