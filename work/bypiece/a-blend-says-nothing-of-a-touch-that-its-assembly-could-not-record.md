---
id: a-blend-says-nothing-of-a-touch-that-its-assembly-could-not-record
kind: issue
title: A blend says nothing of a touch that its operand's assembly found and could not record
status: open
opened: 2026-12-29
priority: P2
---

Found on PR 11327 (2026-12-29).

Where a `⊔` cannot check two of its pieces against each other, it says the
touches it found (`UnrecordedContact`) and the pairs it could not read, and
records none. So a blend of that assembly has no record to carry, and it reads
only the cells that it made. It says nothing of the touches, while the pieces
blended first and then assembled say or record them.

Main said more before PR 11327. It counted a face whose outline the blend cut
as made, and with it each edge and corner round that face, and read them all
again. DESIGN `[topology.records]` has the operation that changes a cell write
its records, so a cell that the blend did not change keeps the operand's word.

- **The L and a triangle.** The L of
  `crates/editor-core/tests/a_blend_over_an_assembly_is_each_pieces_blend.rs`
  (`ell`), and the triangle (1.3, 1), (1, 1.05), (1, 1.3) from z 0.2 to 0.6,
  whose corners all lie on the L's walls, so that the `⊔` cannot tell which side
  it is on. Chamfer the triangle's edge at (1.3, 1) at 0.1. Main recorded 6
  touches on the wall x = 1, all of edges and corners that the blend did not
  change. `blend(q) ⊔ p` records the rest of the two faces there. The blend says
  nothing.
- **Two plates side by side, each with a post**, resting on each other at x = 1:
  2 by 2 by 1, posts of radius 0.3. The `⊔` does not read a face with a round
  edge near the other piece. Chamfer the foot of one post at 0.3. Main left 7
  pairs unread: 3 of an edge and two corners that the blend did not change, and
  4 of the plate's top, which the foot's trim cut, against faces of the other
  plate. `blend(p) ⊔ q` leaves 7 unread too. The blend says nothing. Of both
  feet, by a chamfer or a round, main left 10.

What a trim leaves of a face is part of what was there, so it can touch nothing
that the operand's face did not. The blend made nothing there. And the assembly
before the blend says all of these, by the pair or by its finding that the two
pieces were not checked, so nothing is silent in the document as a whole
(`what_an_assembly_could_not_record_it_says_beside_a_blend_of_it`, in the same
file). The blend's own answer is short of `blend(p) ⊔ q`.

**Done when** the blend of such an assembly records what the direct side does,
or says of the two solids what it did not read.
