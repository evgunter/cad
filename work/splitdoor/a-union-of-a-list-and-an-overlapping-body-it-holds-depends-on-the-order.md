---
id: a-union-of-a-list-and-an-overlapping-body-it-holds-depends-on-the-order
kind: issue
title: A union of an assemble and a body it lists beside an overlapping one refuses in one operand order and builds in the other
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the review of PR 10530 (its probe `h1_listed_touching`, "overlapping", on the branch `doors/lists-keep-their-entries-review`).

`l = ⊔[a, b]`, `a` and `b` two boxes that overlap with flush sides. `Union[l, a]` refuses with `SectionLoopUndecided`, and `Union[a, l]` builds. The two are one body by definition.

The viewer no longer writes either: a union of a list and a body that it lists takes the body out of the list first (`lists::Plan`, `crates/viewer/src/lists.rs`). The API still reaches it.

**Closes when** the two orders answer alike, with a row for each.

**Reached from the viewer after all** (the review of PR 10530): four unions of repeated operands that main's viewer refused now land and have no product value, such as `a ∪ ⊔[⊔[a, c], c − d]`. The sweep that found them is on `doors/lists-keep-their-entries-review`.
