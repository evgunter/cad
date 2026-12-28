---
id: a-pick-whose-copy-goes-leaves-a-document-no-save-takes
kind: issue
title: Deleting a picked copy, or taking the picked member out of its assembly, lands and leaves a document that save refuses; inline and flatten do it to a named pick
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by reading; none of the three was run.

The load's own check asks every pick in the document whether its path still
names a piece (`validate_snapshot`, `crates/editor-core/src/persist/check.rs:2681`,
through `pick_fault`, `crates/editor-core/src/edit.rs:2107`), and `save` runs
the same check. A pick whose copy is no live placement or instance answers
`Some(None)` there, and one whose step the `⊔` no longer reads answers
`Some(Some(k))`: both are `SnapshotError::PickPath`. The edit door asks
`pick_fault` only where a pick is written (`mint_pick`, `edit.rs:1972`) and
where a source is redefined (`check_source_readers`, `edit.rs:8193`). So these
land, and the next save refuses:

1. **Delete the copy.** `x` places `P`, a pick of the copy `c`. `DeleteNode`
   of `c`'s placement removes `c`; `P` is still read by `x`, so it is not swept
   with the unread variables, and it reads a variable that is gone.
   `remove_node` (`edit.rs:11888`) reports the strand and refuses nothing.
   `the_products_pick_lives_as_long_as_the_slot_reads_it`
   (`crates/editor-core/tests/p2_split.rs`) holds that state with the product
   slot as the reader, and does not save it.
2. **Take the piece out.** `P` picks `[a]` of a copy of `a ⊔ b`. `SetMembers`
   on the `⊔` with `[b]` goes through `write_reads` (`edit.rs:8767`), which
   checks the written node and not the picks passing through it.
3. **`inline` and `flatten`, on a named pick.** Both write each reader of a
   pick of the copy again over the new body, as a fresh pick
   (`host_body` and `in_source`, `crates/editor-core/src/refactor.rs`), and
   then delete the copy's node. Neither moves the pick's name: only the copy's
   own name is carried across. So a named pick `P` of the copy stays, held by its
   name, reading the deleted copy. The outcome does not save, and `P` no longer
   names what its readers read. `split` accounts for named picks
   (`named_over_cut`); these two do not.

For 3 the refactor should carry the name to the pick written afresh, as it
does for a named selection. For 1 and 2 the choice is the one that
[deleting a named variable](deleting-a-named-variable-can-leave-a-document-no-save-takes.md)
and [a rank change](../refs/a-rank-change-leaves-readers-unsaveable.md) ask:
the door refuses, or the check admits a stranded pick and evaluation refuses it.

Done when each of the three is a test that applies the edit and then saves.
