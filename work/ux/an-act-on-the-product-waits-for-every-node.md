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
