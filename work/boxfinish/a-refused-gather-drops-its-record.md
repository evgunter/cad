---
id: a-refused-gather-drops-its-record
kind: issue
title: A refused gather drops its record: ProductError has no place for what the gather decided before it refused, so a replay's receipt is short by it
status: open
opened: 2026-12-12
priority: P2
cost: M
---

**Band: P2**, not P1: no replay decides differently for the missing
record. What is dropped is the refused gather's own record, its counts
and the record it read; nothing downstream reads a product's record
for identities (`Product::sym` feeds no node's scope), so what is short
is the receipt's total, not any decision.

Split out of `a-documents-registrations-do-not-reach-its-products-gather`
(its "Also"), which the gather-records unit closes without it.

**The fact.** `product::gather_sources`
(`crates/editor-core/src/product.rs`) runs the gather in a scope of
its own (`geom_core::sym::apart`) and writes the scope's record on the
product, `Product::sym`, on `Ok` alone. Where the gather refuses after
deciding (`ProductError::Graft`, `Frame`, `ProductInvalid`,
`ContactLineage`, all raised inside `gather_into`), the record is
dropped: the counts reach the enclosing scope (the session's root, at
the product door), and no record holds them. A receipt read off
records (`drive::rests`' sum, the "nodes, parts and the product" sum
of `a_nodes_result_at_the_symbolic_scalar_is_its_keys`'
`the_products_gather_is_on_the_product`) is then short by what the
refused gather decided.

**Why it is not a small change.** `ProductError` has no place for a
record, and adding one to the four post-decision arms touches every
match of them (35 sites across `crates/`); the other carrier, a
`product_recorded` that returns its record beside its refusal, touches
its 174 call sites. A door's census is a second case: a refused
verdict is not kept (`Census::verdict`) and runs again at every ask,
each run deciding again in whatever scope asked, so "the refused
gather's record" there is one per ask, and which of them a receipt
holds is a decision of its own.

**What done looks like.** A refusal of the gather carries the record
its scope closed with, and a row over a product that refuses after
deciding finds the refused gather's counts on what the refusal hands
back.
