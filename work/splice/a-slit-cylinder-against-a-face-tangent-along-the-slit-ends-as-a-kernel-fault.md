---
id: a-slit-cylinder-against-a-face-tangent-along-the-slit-ends-as-a-kernel-fault
kind: issue
title: a cylinder slit along a ruling, and a block whose face is tangent to it there, refuse as a kernel fault, since a line cone reads a representative on a sheet whose glued touch does not decide it
status: open
opened: 2026-12-29
priority: P1
cost: M
---

## What

Legal operands, at ε 1e-9:

- `Y`: the cylinder of radius 1 about `z`, `z` from −1 to 1, less the prism over
  `(0, 1) (−0.3, 0.6) (0.3, 0.6)` from `z = 0` to 2. The prism's edge at `(0, 1)` is a
  ruling of the wall, so the wall is slit along it from the tip at `z = 0` out through
  the top rim.
- `X`: the box `x` 0 to 0.5, `y` 1 to 1.5, `z` 0.5 to 1. Its face `y = 1` is tangent to
  the wall along the slit.

`∪` in both orders, `∩` and both differences refuse
`ClassificationInvariant { what: "a line cone read a representative on a sheet whose
glued touch does not decide it, and no cell beside it decided it" }`
(`crates/topo/src/boolean/recl.rs`, `abstained_on`). So they do for the box under the
plane `y = 1` (`y` 0.5 to 1), past the rim (`z` 0.5 to 1.5), and on the other side of the
slit (`x` −0.5 to 0, `z` 0 to 1).

## Why

Not traced past the refusal. By reading: the box's face abstains on a bound that lies
along the glued tangency, and the cells beside that bound are the slit's own two, so none
decides it.

No operation is lost by it: before a cylinder's wall took a slit, `Y` itself refused.

## What closes it

The touch's second order decides the two edges' sides here, as `touch_side` decides a
bound's, or the reading refuses as what it is, a tangency that is not read.
