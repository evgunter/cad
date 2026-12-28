---
id: a-touch-lines-flush-end-between-two-faces-of-one-plane-refuses
kind: issue
title: The link at a touch line's flush end does not decide where the two undersides are on surfaces of their own
status: open
opened: 2026-12-24
priority: P3
---

## Finding

The link at an end of a recorded touch line reads `Curved(Unreadable)`, or in band, where the line ends flush and the two edges' other faces lie on one plane but are two faces on surfaces of their own.

- **Seen in a fixture only.** `stand` in `crates/topo/src/census/touch_line_rows.rs` is a half-disc post and a cube, both a metre tall, the cube's side tangent to the post's wall, with four caps on four surfaces. It is no valid body: its one solid has two outer shells. It is a fixture for `census::self_ties`. `flush_ends_on_two_surfaces_are_undecided` pins the reading.
- **No valid body is known that does this.** The Boolean puts coplanar faces on one stored surface. A rod on the floor against a plate's side, joined to the plate by a block above the floor (z from 0.5 to 1), comes out with both undersides on one surface, and the link reads its lower end. That body is refused behind it, `EmbeddingUncertified` with `Departure` between those two faces: it is `two-faces-tangent-to-a-plane-through-their-vertex-have-no-separator` (P1), and not this row. An import may be a way to two surfaces. Not looked at.

## Why

The link reads the end with the gap between the two walls taken out (`crates/topo/src/link/README.md`, *Two faces along a recorded touch line*). What is left is the two undersides, two halves of one plane that meet along a ray. The winding reader ties two sheets by an arc between them, and every arc between two halves of one plane lies in it, so nothing ties the two.

`rest::stitched` joins them where they are on one stored surface, which is the body's structure. It does not compare two surfaces' planes: at ε that would be a new decision in the link, and it was ruled out for that reason.

## Next

First a valid body whose two undersides are on two surfaces. With one, either:
- a fact that already says the two faces are coplanar (a contact record between them, or a decision tier 3 keeps), handed to the link with the touch; or
- a reading that needs no coplanarity: along the ray one of the two sheets ends and the other starts, with no third sheet there, so the region in front of one is the region in front of the other, whatever angle they make. It has to be argued, and to refuse a third sheet.

## Done when

Such a body is found and finishes, `flush_ends_on_two_surfaces_are_undecided` asserts that the link is read, and undersides 3 ε and 30 ε apart still refuse. If no operation or import makes one, the row closes on that.
