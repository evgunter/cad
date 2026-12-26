---
id: a-name-gone-under-an-unchanged-recipe-is-blamed-on-the-recipe-and-offers-nothing-to-pick
kind: issue
title: A saved name that is gone though no one edited the recipe is blamed on a node's definition, and the message does not say what to pick instead
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Measured on PR 10527 (`96624bd591`), at `f64`, through Python.

**What a user meets.** A document holds a pick made under an older kernel: one
half of a collar's wall, which the kernel then left in two faces along a seam.
The kernel now gives the wall as one face, so the half's name is gone. No one
edited the document. A measure that reads the pick refuses:

> this measure's reference 0 no longer resolves in this evaluation: the
> recorded reference disagrees with the recipe as it stands on the derivation
> path (Subtract ...'s definition differs). Recourse: rebind it

Two things in it do not help:

- **The reason is false.** The subtract's definition is the one that was saved.
  With no earlier run to compare against, the resolver falls back to naming a
  node on the derivation path (`ResolveError::vanished_fallback` and
  `Diagnosis::cause_not_in_evidence`,
  `crates/editor-core/src/resolve/mod.rs:391`), and `RecipeEditRef::NodeChanged`
  says "'s definition differs" (line 1015). The code beside it calls that "a
  difference statement, not an edit claim", and a reader takes it for one.
- **The recourse does not say to what.** Often the result has the answer: a
  face under the gone name without its last qualifier. Over the poses that build
  before and after that PR, 689 face names are gone. 300 of them end in a
  qualifier, and for 179 of those the unqualified name is a face of the result.
  For 25 more its pieces are, under other qualifiers. The other 389 end in no
  qualifier (their operand's name changed, or they are a `Merged`), and this
  does not find them.

PR 10527 renames a cell that did not move in 163 of 840 poses that built before
it too, so its merge is an occasion for this. Any later change of what the
kernel merges is another.

**Related.** `d-prime3-fallback-diagnosis-blames-the-sources-minting-node-for-a-re-pointed-copy`
(P3) is the same fallback blaming a wrong node after a real edit. Here there is
no edit to blame.

**Done** when

- the message gives no cause that the resolver does not have: where nothing is
  on record, it says that this evaluation has no such face, and not that a
  definition differs;
- where the result has the gone name without its last qualifier, or pieces of
  that, the message offers them. The pick is not moved by
  itself: which face was meant is the user's to say;
- a row holds a document whose saved pick is half of a wall that is whole.
