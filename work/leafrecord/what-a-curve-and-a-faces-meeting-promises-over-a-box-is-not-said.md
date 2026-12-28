---
id: what-a-curve-and-a-faces-meeting-promises-over-a-box-is-not-said
kind: issue
title: What the place of a curve's meeting with a face promises over a box is not said
status: open
opened: 2026-12-25
priority: P2
cost: M
---


**`curve_face::Meeting::place`** (`crates/geom-brep/src/curve_face/cross.rs`) is where a curve's root
on a face's surface is. Its doc says that a root held at an end may stand off the arc. It does not
say what the place promises at the members of a box.

Two curves' meeting promises only that its point is on the first curve and within the zero of the
second at every member (`curve_pair::Meeting::point`); a member's own crossing can lie outside
it. A closed form's root over a box encloses its members' by its arithmetic. A spline's root is
searched for, and a search at an enclosing scalar moves by the brackets' middles, as the polish of
two curves does.

**Not known:** which of the place's sources enclose a member's root and which do not, and which
readers ask which side of a third thing the place is on. `boolean::reduce` places a pierce in a
face's trim at it.

**Closes when** the place says its promise over a box with its proof, and each reader that decides at
it is shown to ask for no more.
