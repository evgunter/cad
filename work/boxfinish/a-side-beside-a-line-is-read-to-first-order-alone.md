---
id: a-side-beside-a-line-is-read-to-first-order-alone
kind: issue
title: What a solid holds beside a line of its boundary is read to first order alone, so a tangent sheet and a cusp say no side
status: open
opened: 2026-12-27
priority: P2
cost: M
---

`boolean::join`'s `material_beside` says what a solid holds in a direction from a line of its boundary, by the solid's
link there: half-planes about the line, one for each sheet's part, read by parity. The join asks it of a section loop's
chords and the shell witness of a shell's lines. It reads first order, and two poses need the second:

1. **The direction runs along a sheet**, a wall tangent to it along the line. The line passes, so where no other line
   says a side, the union refuses `SectionLoopUndecided` or `CoincidentShell`. The document is the grooved plate with
   rounded rims (`a-shell-that-leaves-the-other-boundary-tangent-to-it-refuses-coincident-shell`).
2. **The only sheets at the line lie on each other**, with opposed normals: a cusp edge, or two solids flush along a
   wall. A knife's two sheets and a slit's look alike, and so do a contact's, so the line is left open. No document is
   known where nothing else decides. The rows are `sheets_that_lie_on_each_other_alone_leave_the_line_open`
   (`crates/topo/src/boolean/join/material_beside_rows.rs`).

`link::second_order` holds both kinds of reading for tangent links (`parts`, `cusp`), at a vertex. For two flush walls
no order at all is needed: a body at rest holds no material of no width, so what lies outside both is solid.

**Done when** both poses read a side, or refuse for what the second order leaves in band.
