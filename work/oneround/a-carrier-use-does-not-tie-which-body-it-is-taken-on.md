---
id: a-carrier-use-does-not-tie-which-body-it-is-taken-on
kind: issue
title: A one-carrier use does not tie which body it is taken on: the key check passes on any body whose arena holds the keys
status: open
opened: 2026-12-05
priority: P3
cost: H
---



Found on 2026-12-05 by the lane building `one-record-per-set-of-faces-is-built`, reading the tree against the use's mint that `a-uses-mint-and-a-folds-given-decisions-take-the-shape-of-where-the-act-runs` asks for.

## What

A use of a one-carrier glue (`boolean::carrier_pair::verdict`, `CarrierUse`) is minted by a key check: each face is one the glue holds, and the record it wears on the body handed in is the record the check expects. Nothing ties the body. Any body whose arena holds those face and record keys passes: a clone, a moved image, a body built by the same calls.

**The standing instance is the carve.** `boolean::mod`'s `boolean_reduce_declared_strategy` builds `GluedPairs` from the operands and then clones them into `carved_a` and `carved_b` under surgery guards; every use actor (`GluedPairs::glued_use` from `recl`, `vtxfac` and the reduction's sector closure) is handed the carved clones. So "another body with the same keys" is how the pipeline itself works, and a use tied by borrow to the operands the glue read could not be taken on the body the actors act on.

**Three constructions that pass the check on a body no verdict was read of** (from `a-uses-mint-…`; no production path does any of them):

- a verdict read on two stacked bricks, used on a `transform_rigid` image of either (the same keys, moved off the other);
- the same verdict used on a third brick built by the same calls elsewhere;
- a verdict read through `seated_pair_decided` with one brick seated against the other, used on the two at rest, where the door reads them apart.

What the check does catch is a record moved after it: the face's live record key is compared at use with the record the check holds, the use is none, and its callers (`GluedPairs::settled`, `GluedPairs::glued_use`) panic, a kernel defect, not a refusal (built with `one-record-per-set-of-faces-is-built`, which holds each set's kept record key per arena in `GluedPairs`).

## What would close it

Either a guard-typed carve, a body type only the reduction's carve constructs, carried through the `declared: &GluedPairs` signatures of `reduce`, `recl`, `insert`, `vtxfac` and `factored_crossing` (about fifty), so a use can be taken only on the operation's own carved clones; or a body identity (an arena stamp that a clone keeps and a fresh build does not) that the use records and checks.
