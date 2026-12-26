---
id: inserting-a-section-strands-a-wall-reference-with-no-offer
kind: issue
title: A section inserted into a loft strands a reference to the wall it cuts, and offers nothing
status: open
opened: 2026-12-26
---

In a loft of two sections A and C, take a reference to the wall between
them. Insert a section B between the two. The reference answers `Vanished`
with no offers, though what it named is now the walls A–B and B–C, or one
face over both where the three lie in one plane.

Measured on PR 11433 (2026-12-26), in the document of
`crates/editor-core/tests/loft_section_ids.rs`: four walls, no offer for any
of them, both where the sections taper evenly (each side is then one merged
face) and where they do not (each side is then two walls, named as they
were before lofts merged). So the merge is not the cause: a wall's name holds
the sections that it joins, and no wall of the edited loft joins A and C.

What is wanted is an offer of the walls that now run from A to C, as an edit
that parts or joins a side already gives
(`a_reference_to_a_wall_an_edit_parts_is_stranded_with_what_it_became`).
No reference moves to another face, so nothing is silently wrong.

Found by the review of PR 11433.
