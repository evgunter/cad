---
id: a-combine-is-stopped-by-a-reader-the-product-never-shows
kind: issue
title: Which readers of a list may stop a combine: too many stop it, and some that should do not
status: closed
opened: 2026-12-24
priority: P2
cost: E
closed: 2026-12-24
pr: 10758
---

Found by the review of PR 10530. `lists::shapes` (`crates/viewer/src/lists.rs`) refuses a press where a body would leave a list that is a tool of a cut, or an operand of an intersection, with no result in its place: that reader would change shape. It asks this of every reader in the document, so a leftover that the product never shows stops a plain press. Witness: `a − n5`, stopped by an unread `d − [d, a]` (the review's sweep, on `doors/lists-keep-their-entries-review`).

**Closes when** it is asked only of readers that the product shows (`lists::in_the_product`), with a row for a shown one and one for an unread one.

The review's other half, that the walk did not follow a union (`a − ∪(l)` was filled where `b` left `l`), is fixed in PR 10530, with the row `lists_keep_their_entries::a_tool_of_a_cut_keeps_its_bodies`.

**Widened by the review of the landed arm** (probes `n6` to `n8` on `doors/lists-keep-their-entries-review`). Three more cases, each of which landed and should not:

- **A tool taken for the body cut.** `P[0] − P[1]`, `P` a pattern of `l`: both sides name one node, so the walk passed over the cut. `d ∪ b` took the cut from 4 to 1 cm³.
- **A walk that stopped at a feature or another cut.** `a − (l − c)` and `a − shell(l)`, with `c` beside them: `c ∪ b` filled the hole (7 to 13, 8.3 to 13).
- **Material lost.** `l − l` and `[l, d] − l`: `b ∪ d` put the result into `l`, where the cut takes it away again.

**Closed by one rule** (`lists::holding`, `lists::shaping`, off the product's own walk): the result stands only where the product holds all of it, and a list that shapes the product gives no body up without the result in its place. The row is `lists_keep_their_entries::a_combine_keeps_what_the_product_holds`, by volume.

**What it leaves as it was**: a body united out of a list that is cut leaves that cut behind. `l − a` beside `c`, `b` of `l` overlapping `a`: `c ∪ b` shows `b` whole. Nothing is lost, and the press named the uncut `b`.
