---
id: an-act-on-the-product-waits-for-every-node
kind: issue
title: An act on the product is greyed while any node is worked out
status: open
opened: 2026-12-25
priority: P3
cost: M
refs: [a-cheap-result-waits-for-the-slow-one-beside-it]
---

## What a person sees

While a node is worked out that has nothing to do with the selection, the acts that a trial judges
("Place … into the world and add to the product" among them) are greyed until the whole run and
its checks are in, naming that node.

The loft tool is one of them: its match is tried as an act is
(`DocSession::loft_tried`), and its commit writes only a match that was tried. So "Commit loft"
waits for the whole run, though the loft reads its sections alone.

## Why

An act is tried on a scratch document and judged by the failures that it adds to the landed ones,
the product's and the checks' among them
(`DocSession::try_acts`, `crates/viewer/src/session/product.rs`). Those are known once the run is
whole. So the wait is true of what the answer reads today.

## What would cure it

A judgement by the nodes that the act touches and those that read them, with the product's own
failures left to the run that follows the press.

## Read 2026-12-26 (nothing run)

Does the loft's trial read the landed failures, as an act's does? Not for its verdict: the bench's
`loft` (`crates/viewer/src/session/product.rs`) runs the scratch document and reads only the loft's own
node (`node_error(node)`, `usable(node)`), its section planes and its struts. Where that run stops
early it already tries the loft "with what it reads alone" (`evaluate_reads`).
So the loft's wait comes from the shared gates and not from its answer. There are two, and both have
to let it by: `trial_of`, which asks no question while `whole_waits` answers, and `try_acts`, which
submits nothing until `whole_run()` is there and `checking()` is over. `trying` has the first too.
Next step: the loft can be parted from the acts on its own, by a wait on its sections alone. Not
checked: whether the moment that keys a kept answer would hold over a run that is still landing.
