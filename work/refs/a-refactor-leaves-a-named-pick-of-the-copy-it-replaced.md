---
id: a-refactor-leaves-a-named-pick-of-the-copy-it-replaced
kind: issue
title: inline and flatten write each reader of a copy's pick afresh and leave the pick's name behind, on a pick of a copy that is gone
status: closed
closed: 2026-12-26
pr: 11500
opened: 2026-12-26
priority: P1
cost: M
branch: reads/inline-carries-picks
---


Split on 2026-12-26 from case 3 of `a-pick-whose-copy-goes-leaves-a-document-no-save-takes.md`,
since no ruling bears on it: a refactor keeps what the document means, so it
may not leave a read with nothing to read.

`inline` and `flatten` write each reader of a pick of the copy again over the
new body, as a fresh pick (`host_body` and `in_source`,
`crates/editor-core/src/refactor.rs`), and then delete the copy's node. Only the
copy's own name is carried across. A *named* pick `P` of the copy stays, held by
its name, and reads the deleted copy. The document does not save, and `P` no
longer names what its readers read. `split` accounts for named picks
(`named_over_cut`).

**Wanted:** the refactor carries the name to the pick that it writes in its
place, as it does for a named selection. P1, as the rows beside it that leave a
document no save takes.

## Closed

Fixed. `MovedReads` (`crates/editor-core/src/refactor/moved_reads.rs`) finds
every variable that reaches the copy, and writes each again over what takes the
copy's place, with its name. A named pick that nothing reads is kept too. A
named selection or pose that no node reads refuses (`UnreadOfCopy`), since only
a seat writes one. Tests: `crates/editor-core/tests/a_refactor_carries_every_pick.rs`.
