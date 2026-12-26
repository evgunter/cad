---
id: a-list-left-with-one-whole-family-stands-after-two-combines-are-deleted
kind: issue
title: Two combines of a family's members, deleted first to last, leave the product reading a list of the family alone
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Found by the review of PR 10573.

A pattern of three is the product. Combine member 0 with a body, and then member 1 with another. The first combine writes a `⊔` for the product, and the second adds its result there. Delete the first combine and then the second: the product still reads the `⊔`, which now lists the family and nothing else. The body is the same one, and the graph holds a node that says nothing. Deleted in the other order, the `⊔` goes and the product reads the family as before.

The rule is `written_for_it` in `crates/editor-core/src/continuation.rs`: a `⊔` left with one whole family goes only where it is younger than each node deleted, so that a list which a person wrote, with its name, outlives a feature that was added to it and deleted. **What the list says cannot tell the two apart**: a person's own `⊔` of the family reads the same as one that a combine wrote. Nothing records who wrote a list, and the order of ids stands in for it.

**Closes when** both orders of deleting leave the product as it was, and a person's own `⊔` of one family still outlives a feature on a member of it.
