---
id: the-leaves-that-differ-are-parted-row-is-red
kind: issue
title: the_leaves_that_differ_are_parted_and_none_is_a_flip is red: 31 and 15 of the refused leaves where it pins 33 and 13
status: closed
opened: 2026-12-24
closed: 2026-12-25
pr: 10503
priority: P2
cost: M
---

`crates/editor-core/tests/a_tilted_cut_with_a_pocket_parts_and_is_never_a_flip.rs`,
`the_leaves_that_differ_are_parted_and_none_is_a_flip`, counts what became
of a drive's 64 leaves and fails:

```
left: (18, 31, 15)
right: (18, 33, 13)
```

The 18 that certify are as pinned. Two leaves have moved between the two
kinds of refusal that it counts. Found by the review of PR 10591, on that
PR's merge base (`195e40faa3`) too, and seen again with main's own
`crates/topo/src` on 2026-12-24. Which merge turned it is not known.

**Closed by PR 10503.** Those leaves parted at candidates that the Boolean's
searches read clear, and those are off the record now. The row that counted
them is replaced by `a_tilted_cut_with_a_pocket_parts_nowhere`.
