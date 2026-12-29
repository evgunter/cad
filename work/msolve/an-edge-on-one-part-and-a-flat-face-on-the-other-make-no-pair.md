---
id: an-edge-on-one-part-and-a-flat-face-on-the-other-make-no-pair
kind: issue
title: An edge picked on one part and a flat face on the other make no pair, though each names a direction
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## What

A lever is on its hole and rests on a plate. Its long edge is picked, which
the cursor takes for its side face where the side is seen nearly edge on, and
then a flat face of the plate. The row's kind follows the first pick (`axis`),
and the second is refused: "an axis mate cannot read the flat face `to` held"
(`PlacementError::KindDoesNotRead`, `crates/viewer/src/placement.rs`). The
person meant "this way, that way", and beside an axis that is held each of the
two says a way: an edge the one it runs in, a face the one it looks in.

The kind `direction` takes both, and a mate of the two lands when it is chosen
by hand first. An edge beside a face lies along it more often than across it,
so read as directions the two stand the edge square to the face, which a
person may not mean: what the pair should say is the question.

Found by driving the panel for `a-pivot-and-a-flat-make-no-finer-pose`.

## Done when

An edge and a flat face picked beside a held axis land as what a person means
by them, or the refusal names the `direction` kind and what it would do.
