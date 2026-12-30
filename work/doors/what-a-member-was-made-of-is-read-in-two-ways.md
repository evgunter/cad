---
id: what-a-member-was-made-of-is-read-in-two-ways
kind: issue
title: What a member was made of is read in two ways, and one add in a function of 300 lines
status: open
opened: 2026-12-30
priority: P3
cost: M
---

Left by the review of PR 12199, for whoever reads `crates/viewer/src/group.rs`.

- `made_into` reads what a member was made of off each entry of the feature. `members_made_into` answers the same by the keys of the members, and where those do not match, says every member that the feature takes. The first was wrong for a union of a splice until it asked the entry; the second is still used for what the product shows (`Shows::found`) and what a press has lost (`AsNow::versions_lost`).
- `Group::of_beside` is some 300 lines, and runs `give_way` twice: once to see what goes, and once to write it with the other halves.
- The words of a button are mended as text: `named_once` and the order of the items with a "but" look for "with ", "and " and " but " in the finished sentence (`crates/viewer/src/session/product.rs`), so a name that a person gave with such a word in it is misread.
