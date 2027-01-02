---
id: the-wall-of-a-rod-with-a-boxed-radius-is-not-seen-to-hold-its-own-crossings
kind: issue
title: Two overlapping rods with a radius boxed by a micron certify in no single leaf: a crossing's distance from the axis is not seen to be the radius
status: open
opened: 2027-01-02
priority: P1
cost: M
---


**Measured** on the tree that takes a crossing's root in closed form (`circle_roots::closed_roots`), ε 1e-9,
`Sym<Interval>`, one leaf. Two rods, or a pipe and a rod, stand on one plane and overlap, with rims drawn whole or split
from angle 0; union, subtraction and intersection.

| what is boxed, ±1e-6 | certified |
|---|---|
| where one stands | 20 of 20 |
| the radius of both, by one variable | 0 of 12 |

Each of the 12 builds the body that its members have. In an older survey of 150 documents 19 of the 20 that build and stay
open have these two readings open.

**What stays open** is `EdgeFacePose::AxisOffset` with `EdgeFacePose::Clearance`, which is its magnitude, and nothing
else. On two of the documents, 18 and 32 of each. The shape report gives the margin as

    √(a + b) − (1 + r)

with `a`, `b` and `r` held whole: the distance of the edge from the wall's axis, less the wall's radius, 1 + r. The edge
ends on a crossing of the two rims, which lies on the wall at every member, so the margin is zero. It is not seen to be,
since the crossing's two coordinates, squared, are no longer written in the radius.

**It is a matter of width.** A rod of radius 1 + r, and one of radius 0.760 + r that stands at (0.786, 0.252) from it:

| box | the margin |
|---|---|
| ±1e-7 | nothing open |
| ±1e-6 | ±1.2e-9 to ±4.4e-9, against a zero of 1e-9 |
| ±4e-6 | refused sooner, on `editor_core::NameRead::OnMemberEdge`, ±1.8e-9 |

So a drive that splits the box should pass it; not run. Which step loses the coordinates' form is not traced.

**Near it**: `a-crossing-of-two-rods-with-one-radius-boxed-reads-a-root-of-r-squared-less-its-magnitude-times-r.md`, two
rods that cross at right angles, whose margin is a root in r² and |r|·r.
