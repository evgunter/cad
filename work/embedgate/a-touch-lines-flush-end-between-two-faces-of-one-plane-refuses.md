---
id: a-touch-lines-flush-end-between-two-faces-of-one-plane-refuses
kind: issue
title: A touch line's flush end between two faces of one plane, on surfaces of their own, refuses undecided
status: open
opened: 2026-12-24
priority: P3
---

## Finding

A valid body refuses `BoundaryCrossesItselfUndecided`, `Curved(Unreadable)` or in band, at an end of a recorded touch line. It happens where the line ends flush: the two touching faces stop at two edges, and those edges' other faces lie on one plane but are two faces on surfaces of their own.

- **The body:** `crates/topo/src/census/touch_line_rows.rs` (`stand`), a half-disc post and a cube of one solid, both a metre tall and on one floor, the cube's side tangent to the post's wall. Its caps at `z = 0` and `z = 1` are four faces on four surfaces. `flush_ends_on_two_surfaces_are_undecided` pins the refusal.
- **As a boolean would make it:** a rod standing on the floor against a plate's side, joined to the plate only by a block above the floor. I have not run that body.

## Why

The link reads the end with the gap between the two walls taken out (`crates/topo/src/link/README.md`, *Two faces along a recorded touch line*). What is left is the two undersides, two halves of one plane that meet along a ray. The winding reader ties two sheets by an arc between them, and every arc between two halves of one plane lies in it, so nothing ties the two.

`rest::stitched` joins them where they are on one stored surface, which is the body's structure. It does not compare two surfaces' planes: at ε that would be a new decision in the link, and it was ruled out for that reason.

None of the 15 tests that the landing census counted at the tangent refusal needs it.

## Next

One of:
- a fact that already says the two faces are coplanar (a contact record between them, or a decision tier 3 keeps), handed to the link with the touch;
- a reading that needs no coplanarity: along the ray one of the two sheets ends and the other starts, with no third sheet there, so the region in front of one is the region in front of the other, whatever angle they make. It has to be argued, and to refuse a third sheet.

## Done when

`flush_ends_on_two_surfaces_are_undecided` asserts that the body is read, and a body whose undersides stand 3 ε and 30 ε apart still refuses.
