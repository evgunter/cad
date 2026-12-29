---
id: the-joined-teapots-spout-bore-is-plugged-by-the-belly-wall
kind: issue
title: The joined teapot cannot pour: the belly wall plugs the spout's bore, and the spout's root hangs in the cavity
status: open
opened: 2026-12-06
priority: P2
cost: M
---

Filed by the SPLICE unit that ships the joined teapot (PR 8540). Seen in
the re-baselined FreeCAD frame, `demos/renders-freecad/teapot.png`.

## What

The spout's root station `SPOUT_ROOT` (`demos/tour/src/teapot.rs`) is at
(-1/32, 3/64, 0), inside the CAVITY. The joined teapot
(`Node::Union[cup, handle, spout]`) is therefore exactly what its operands
say. Where the bore crosses the belly wall, the wall's material fills it,
so the bore is plugged at the outer sphere. Inside the cavity, the spout's
tube stands on as a stub that ends at its root annulus. The union is right
for these operands, and `demos/tour/tests/teapot.rs`
(`the_pot_joins_its_spout_and_its_handle`) holds it closed, wound, one
solid and of genus 1: the handle is the one loop, and the plugged bore
makes none. It is
not a teapot that pours.

When the spout was drawn apart, the operands did not have to make sense as
one part. Joined, they do.

## Fix

A modelling change in the scene, through the public doors. Set the
spout's root into the wall, as `HANDLE_OVER` sets the handle's. Then
cut the pour hole: subtract the bore's continuation through the wall, a
`Node::Subtract` of the bore's own loft or of a cylinder along the root
tangent. Then re-measure the walls (the union's section edges move) and
re-baseline the frames. If a door is missing on the way, such as a
section loft that cannot be reused as a tool, that is a library finding.
