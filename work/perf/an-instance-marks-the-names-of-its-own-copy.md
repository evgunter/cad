---
id: an-instance-marks-the-names-of-its-own-copy
kind: issue
title: an instance marks the names of its own copy, and not the first operation that continues it
status: closed
opened: 2026-12-24
priority: P1
branch: perf/names-pass-through-what-continues-a-body
pr: 11250
closed: 2026-12-26
---

**The rule** is N1's (`crates/editor-core/src/names/README.md`) and A3's
(`crates/editor-core/ASSEMBLY.md`), decided by Ev on PR 10510: an instance
marks every name of its copy with its own node id, so a selection on a
placed part names the mark. The segment is there, `RoleSeg::Copy`. Today
the instance's own table, and that of a placement, a mirror, a draft or a
split of it, holds the part's names bare, and the first cut, blend or shell
writes the mark (`crates/editor-core/src/names/placed.rs`).

**What that leaves wrong:**

- A selection read at the instance breaks when an operation goes in between
  the instance and what reads the selection. It is loud.
- `Doc::spelled_at` (`crates/editor-core/src/doc.rs`) infers whose ids a
  name is in from where it is read. It cannot tell a name of the part from
  one of this document where both minted one id before the instance, as a
  split that both made (`PassedOn::spelled` answers `None`).
- A split of an instance's copy names what it divides over the part's bare
  name, so an operation put in between the instance and the split renames
  the split's pieces.
- A split of an instance's copy can refuse with a name on two faces. Its
  section face is `SectionFace` at the split's node, which cites nothing.
  Where the part was cut by a split with the same id, and that split is then
  read off the instance, the part's section face and the new one have one
  name, and the split refuses (`NamingError::Duplicate`). Run: a block
  `0..12` split at `x = 6` in both documents, the part's product its upper
  half, posed by a half turn so that its section stands at `x = 7`, and the
  host's own split re-pointed to it. It needs the re-pointing, since an id
  minted after the instance is in no document that the instance reads. A
  mirror and a draft mint no name of their own, so neither can (read, not
  run). A second recipe refuses with `NamingError::Unnamed { Face }`, on main
  too: the part is the lower half at `x = 6`, and the host's split, re-pointed
  to it, cuts at `x = 3` (a reviewer's run).
- A piece picked out of a copy (`eval::wire::pick_of`) has the marks of the
  instances inside the copy, and one read as a member of the copy's `⊔` has
  not. So one entity has two names by the way it is read.
- A family of a copy, or of a piece picked out of one, holds the part's names
  in `Member { at, of }` without the copy's mark. So a family whose source is
  re-pointed from one copy of a part to another carries a selection over in
  silence, where it should refuse. Run on main `91dc5c2ad` and on PR 10961,
  which read the same: a part instanced twice, a family of two over the first,
  assembled and cut, and an edge selected past the cut; and the same over a
  piece picked out of each. It is no small cure by itself, since a split below
  a family respells no name inside `Member`, and would strand what it moves.

**Done when** nothing on that list is so any more, and there is a row for the
last of it: a selection past a family refuses when the family's source moves to
another copy of the part, over a plain copy and over a picked piece.

**The work.** The instance's naming (`eval::wire::wire_instantiate_part`,
`names::name_copy`) writes the mark, and so do the tables of the pieces of
its product. Then what is in place for the interim goes: `names::Bare`,
`names::continued_table`, `names::marked_through`, `Doc::placed_part`, `Doc::spelled_below`,
`ReadIn::unmarked_without`. What reads a name at an instance follows:
selections, mate sides, interface crossings, picks, paint keys, split,
inline, a part's update, `ReadIn` and `spelled_at`, and the words. A
placement and a mirror can write the same segment later, which is the next
unit's (`work/refs/a-union-renames-what-its-members-hold-when-one-is-re-pointed.md`).

## Closed (2026-12-26, PR 11250)

The instance writes the mark once, `RoleSeg::OfPart`, on each name of its
part's product as it comes in, and nothing asks any more whose a name is by where it is read. Each
line of the list has a row, in
`crates/editor-core/tests/names_pass_through_what_continues.rs`:

- a selection at the instance: `a_selection_at_a_placed_part_outlives_an_operation_put_in`;
- whose a name is, under equal ids: `a_name_of_a_placed_part_has_one_mark`, and
  the file `a_copys_entity_is_said_as_its_parts.rs`;
- a split's pieces: `an_operation_put_in_before_a_split_of_a_placed_part_renames_no_piece`;
- a split that both documents made, both recipes:
  `a_split_of_a_placed_half_that_both_documents_made_names_both_sections`;
- a pick and a `⊔`'s member: `a_pick_and_the_assembly_spell_a_piece_alike`;
- a family: `a_selection_past_a_family_refuses_when_its_source_is_another_copy`,
  over a plain copy and over a picked piece.

The second recipe of the split was no clash of names. A product that is a
split's lower half lost every name it had, since the gather looked its rows up
at body 1 of a table that numbers each half's body 0. Any instance of such a
part refused.

What a boolean makes over a copy of an assembled part still names the piece by
the part's bare read
(`work/refs/a-boolean-over-a-copy-of-an-assembled-part-spells-the-parts-read.md`).
