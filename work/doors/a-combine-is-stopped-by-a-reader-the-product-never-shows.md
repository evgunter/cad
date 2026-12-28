---
id: a-combine-is-stopped-by-a-reader-the-product-never-shows
kind: issue
title: A combine is refused for a cut or an intersection that reads the list and that the product never shows
status: open
opened: 2026-12-24
priority: P2
cost: E
---

Found by the review of PR 10530. `lists::shapes` (`crates/viewer/src/lists.rs`) refuses a press where a body would leave a list that is a tool of a cut, or an operand of an intersection, with no result in its place: that reader would change shape. It asks this of every reader in the document, so a leftover that the product never shows stops a plain press. Witness: `a − n5`, stopped by an unread `d − [d, a]` (the review's sweep, on `doors/lists-keep-their-entries-review`).

**Closes when** it is asked only of readers that the product shows (`lists::in_the_product`), with a row for a shown one and one for an unread one.

The review's other half, that the walk did not follow a union (`a − ∪(l)` was filled where `b` left `l`), is fixed in PR 10530, with the row `lists_keep_their_entries::a_tool_of_a_cut_keeps_its_bodies`.
