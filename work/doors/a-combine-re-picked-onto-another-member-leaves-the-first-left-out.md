---
id: a-combine-re-picked-onto-another-member-leaves-the-first-left-out
kind: issue
title: Re-picking a combine onto another member leaves the first member out of the product and the second in it twice
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the unit on `a-combine-of-a-world-copied-familys-member-leaves-the-copy-drawing-it` (PR 10573).

A pattern of three is in the product. Combine member 0 with another body: the product lists the family less member 0, and the result. Now change the combine's **member 1 index** from 0 to 1 in its panel. The list still leaves out member 0. So member 0 stands outside the product, and member 1 is in it twice, by itself and in the result.

Seen in the app. The at-rest check does say it: "interference: 1 loud".

**Whole bodies do the same**, read off the code: an edit of a feature's operand does not touch the lists that its creation rewrote (`lists::Plan` runs only for a new operation), so the body it used to read stays out of the product and the one that it reads now stays in. An answer should cover both. For a member, the key could follow the index: the entry's left-out key and the operand's index are two slots with one value.

**An index that is a variable does the same with no re-pick** (review of PR 10573, N1). A union of `xs[which]` writes the value that `which` had then into the list: it leaves out member 0. Change `which` to 1, and the union reads member 1 while the list still leaves out member 0. A key that is the index itself, as the last sentence above has it, would answer this too.
