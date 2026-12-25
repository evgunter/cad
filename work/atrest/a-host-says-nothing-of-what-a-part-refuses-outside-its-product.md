---
id: a-host-says-nothing-of-what-a-part-refuses-outside-its-product
kind: issue
title: A document that instantiates a part says nothing of a node the part refuses outside its product, so a space of the part that did not evaluate reads as clean
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## What

Found while building `a-parts-loose-spaces-and-member-reads-drop-its-census-rows`,
and measured there with a throwaway row at the default ε. A part holds a
clean block in the world, its product, and a `⊔` in a new space whose one
operand fails (an extrude of zero length).

| Where | What is said |
|---|---|
| the part | the extrude's refusal, on its node. The `⊔` has no value. The at-rest check reports nothing |
| a host of the part | nothing. The instance has a value, and the at-rest check reports no finding |

In the part the node's refusal is enough. In the host nobody hears of it:
`PartStore` (`crates/editor-core/src/eval/parts.rs`) takes the part's
product and lets the rest of its evaluation go, but for the at-rest and
coincidence rows. `product::assemble_gathers` skips a node with no value,
since where it is asked the refusal already stands on the node. So a `⊔`
that never ran its census is not told apart from one that found nothing.

`Refusals` on the part's value already holds the ids of the nodes that it
refused, for the dual's record.

## To decide

- Whether a host reports only a part's `⊔` that could not be evaluated
  ("a `⊔` the product does not read is checked all the same", DESIGN
  `[assertions]`), or every node that the part refuses outside its product,
  which takes in an unfinished feature that nothing uses.
- What it is reported as: a could-not-look finding of the at-rest check, or
  a report of its own beside it.

## Done when

A row pins what a host says of the document in the table, or
`crates/editor-core/ASSEMBLY.md` A5 says that a part's refusals outside its
product are the part's alone.

## Note from SCALAR (2026-12-25)

The refusals that a *cap* made are said now: `checks::at_rest::cap_readings`
hands each to the part's rows as `AtRestEvidence::CapReached`, which crosses
the seam as the part's other could-not-look findings do. A refusal of the
model's is still silent, and is this row's. It can take the same way: one more
kind of evidence, from the same walk over the refused nodes.
