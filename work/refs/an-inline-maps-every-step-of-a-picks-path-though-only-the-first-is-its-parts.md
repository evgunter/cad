---
id: an-inline-maps-every-step-of-a-picks-path-though-only-the-first-is-its-parts
kind: issue
title: an inline maps every step of a pick's path into the document, though only the first is an id of the part, so a later step that meets one strands the pick
status: closed
closed: 2026-12-26
pr: 11500
opened: 2026-12-25
priority: P2
branch: reads/inline-carries-picks
cost: M
---

Found by the second review of PR 10961, by reading. It is main's, and loud.

A pick's path (`VarDef::Pick { placement, of }`) crosses one part per nested
assembly: its first step is a read of the picked part, and each later one a read
of a part inside. An inline maps the path with `host_path`
(`crates/editor-core/src/refactor.rs`), which sends **every** step through
`read_map`, the reads of the part that is spliced in. Two documents whose first
edits are alike mint one id, so a later step can be an id that the spliced part
minted too. It is then sent to the host's read of that, which the inner part
does not hold, and the pick refuses with `NoSuchPiece`.

**Wanted:** the first step alone is mapped, and the rest stay as the parts below
spell them.

Not the same as
`work/refs/an-inline-of-an-instance-that-a-pick-names-as-a-piece-strands-the-pick.md`,
where the first step names the instance that goes.

## Closed

Fixed, by another rule than the one wanted above. "The first step alone" is not
right: a part whose product lists a list takes two steps in its own ids, and a
pick of a copy of the instance's copy reaches the part after no step of its own.
`Stand` (`crates/editor-core/src/refactor/moved_reads.rs`) walks the path and
says whose ids each step is in. Inline maps the steps in the part it splices,
and leaves those of a part nested in it. Tests: `a_pick_into_a_nested_part_is_kept`,
`a_pick_of_a_list_within_the_list_is_kept`,
`a_pick_of_a_copy_of_the_instances_copy_is_kept`.
