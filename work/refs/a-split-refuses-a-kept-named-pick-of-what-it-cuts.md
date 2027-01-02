---
id: a-split-refuses-a-kept-named-pick-of-what-it-cuts
kind: issue
title: split refuses a named pick that the remainder keeps over what it cuts, which inline and flatten carry
status: closed
opened: 2026-12-26
closed: 2027-01-02
pr: 12546
priority: P2
cost: M
---

`split` refuses a named pick of a cut copy that a kept node, the product or
nothing reads, and a named source over such a pick
(`SplitError::NamedReadUncarried`, `crates/editor-core/src/refactor.rs`). The
reason it gives is that a definition writes no pick. `inline` and `flatten` no
longer need one to: a seat made for the pick writes it under its name and is
taken away again (`body_by_seat`,
`crates/editor-core/src/refactor/moved_reads.rs`).

Not done with them in PR 11500, for two reasons:

- `split` decides which copy of the instance each read goes to by its heirs,
  read by read, and not by one copy that takes another's place. So `MovedReads`
  does not serve it as it is.
- Three tests of `p2_split.rs` pin the refusal
  (`a_named_source_of_a_named_pick_over_the_cut_refuses_typed` and the two others
  that expect `NamedReadUncarried`), and each has to say what is kept instead.

**Wanted:** the pick is written over the instance's copy, by the part's product
path to the piece, under its name. The refusal stays for a read that no piece of
the instance's copy carries.
[A named source whose heir is a piece](../doctail/a-named-source-over-a-cut-copy-whose-heir-is-a-piece-is-stranded.md)
is the same writing, and goes with it.

## Closed

The change that carries a pick through a cut member carries this one too. The
pick is written over the instance's copy by a seat made for it, under its name.
`NamedReadUncarried` stays for a read no piece carries, for one that a cut node
reads too, and for a direction, a pivot or a flag that no node reads.

The three tests of `p2_split.rs` now say what is kept, and
`a_refactor_carries_every_pick::a_named_read_of_what_is_cut_is_kept_by_a_split`
says it of each reader.
