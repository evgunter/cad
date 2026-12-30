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

Two plates side by side, each with a post, one foot filled, was such a scene
too: main left 7 pairs unread and the blend none. Main now reads those pairs, so
the assembly records the rest and the blend carries it
(`two_plates_with_posts_keep_their_rest_when_the_feet_are_filled`, in the file
above).

What a trim leaves of a face is part of what was there, so it can touch nothing
that the operand's face did not. The blend made nothing there. And the assembly
before the blend says all of these, by the pair or by its finding that the two
pieces were not checked, so nothing is silent in the document as a whole
(`what_an_assembly_could_not_record_it_says_beside_a_blend_of_it`, in the same
file). The blend's own answer is short of `blend(p) ⊔ q`.

**Done when** the blend of such an assembly records what the direct side does,
or says of the two solids what it did not read.
