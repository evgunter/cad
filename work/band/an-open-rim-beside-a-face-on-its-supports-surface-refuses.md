---
id: an-open-rim-beside-a-face-on-its-supports-surface-refuses
kind: issue
title: An open rim refuses a face clearance where another face lies on its support's surface and the rim's arc is wide
status: open
opened: 2026-12-28
priority: P3
cost: M
---

**What it does.** A washer of outer radius 2 and height 1 with a groove in
its flat top, from radius 1 to 1.4, turned through part of a turn. Its top
is two faces on one plane, one each side of the groove. The groove's inner
rim alone, filleted or chamfered at 0.02 or at 0.08, builds through 0.5
radians and refuses `FaceClearance` through 1 and more, naming the far
face, which is 0.4 from the rim. The outer rim builds through 1 and
refuses through 2. The reading is `-1.2e-8` at an epsilon of 1e-9, a bound
(`bounded: true`). The full turn builds. It is the safe side.

Main refuses the same way without a torus: the groove cut square (its walls
cylinders), its rims filleted or chamfered at 0.05, builds and refuses at
the same angles (measured at 7433b5c4e8b).

**Why.** `crates/sweep/src/blend/reach.rs` cuts a face into cells of its
box, and a cell of the surface may lie off the face's trim (module docs,
"The meter"). An annular sector's box holds places nearer the axis than
its inner arc, up to the inner radius times the cosine of the half turn or
less, and there the plane runs through the other rim's band. A face on any
other surface is cleared by its own distance; one on the support's own
surface lies on the side's zero set and is not. A full rim's bounds are
functions of the meridian sheet, whose cells are cut to the face's own
range of radii; an open rim's wedge is not, so space decides.

**What would close it.** Reading a plane face's cells in the meridian
sheet for the bounds that are functions of it, and the wedge in space, so
that a cell is clear by either. The wedge's own frame is the gap that
`the-reach-reads-two-open-arcs-beside-one-another-coarser-than-two-closed-rims`
names.

**Rows.** `coaxial_blends::a_parts_open_rims_fillet_to_their_share` and its
chamfer turn these parts through 0.5 only.
