---
id: a-blend-says-nothing-of-a-touch-that-its-assembly-could-not-record
kind: issue
title: A blend says nothing of a touch that its operand's assembly found and could not record
status: open
opened: 2026-12-29
priority: P2
---

Found by the confirming read of PR 11327 (2026-12-29).

Where every corner of one piece lies on the other's boundary, a `⊔` cannot tell
which side the piece is on. It says the touches it found (`UnrecordedContact`)
and records none. A blend of that assembly carries records, so it has none to
carry, and reads only the cells that it made. So it says nothing of the
touches, while the pieces blended first and then assembled record them.

Scene: the L of `crates/editor-core/tests/a_blend_over_an_assembly_is_each_pieces_blend.rs`
(`ell`), and beside it the triangle (1, 1.3), (1, 1.05), (1.1, 1) from z 0.2 to
0.6, whose edges lie on the L's two walls. Chamfer the L's concave edge at 0.2.
The fill takes one of the corners off the walls, so the assembly of the blended
L decides, and records what is left of the touch.

The assembly before the blend does say the touches, so nothing is silent in the
document as a whole. The blend's own answer is short of `blend(p) ⊔ q`.

**Done when** the blend of such an assembly records what the direct side does,
or says of the two solids what it did not read.
