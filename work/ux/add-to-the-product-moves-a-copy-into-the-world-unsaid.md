---
id: add-to-the-product-moves-a-copy-into-the-world-unsaid
kind: issue
title: Add to the product places or moves a body into the world, and its button does not say so
status: closed
opened: 2026-12-22
priority: P2
cost: E
branch: ux/said-at-the-button
closed: 2026-12-23
pr: 9989
---


## Finding

Found by the named-press lane (PR 9153), sweeping for controls that write
a placement they do not name. Read in the tree, not driven.

"Add to the product" (`crates/viewer/src/recourse.rs`, `ADD_TO_THE_PRODUCT`;
drawn in `crates/viewer/src/pane/properties.rs`) does one of three things
(`DocSession::add_to_product`, `crates/viewer/src/session.rs`, by
`ProductDoor`): it adds a body that is in the world already; it moves a
copy standing in another space into the world (`ProductDoor::IntoWorld`,
a target change with its values kept); or it places a body nothing places
into the world by the identity bundle (`ProductDoor::Place`). The button
reads the same for all three.

The viewer README's Place section says a tool writes no placement, and
changes no placement's target, that its control does not say. The other
two writes here are not said.

PR 9783's branch (`ux/ev-into-the-world-together`) names the members of a
mated group on this control ("Add HollowTube 1 and the copy of
HollowTube 2 to the product"). It does not say that the control places or
moves them into the world, nor change the label for a lone body.

## Fix

Say the move or the placement on the control, by the words a combine's
commit uses (`combine::relating_words`), or on the line beside it. Weigh
it with PR 9783, which rewrites the same control.

## Closed (2026-12-23)

PR 9989. The button says what its press writes, in the words of a combine's
commit, for one body and for bodies mated together ("Place Extrude 1 into the
world and add to the product"). A generated test checks the label both ways.
