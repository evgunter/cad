---
id: a-pair-a-door-made-and-could-not-read-is-said-again-by-the-product
kind: issue
title: Where a split's or a shell's operand holds several solids that no door decided, a made pair that does not read is said twice: over the door's output and again by the product
status: open
opened: 2026-12-25
priority: P2
cost: E
---

## Finding

A split and a shell read the cells they made against their operand's other
solids, and say over their output each pair that does not read
(`topo::MadeRead::unread`). The product's census then discards what it
finds between two solids whose meeting some door decided
(`crates/editor-core/src/eval/framed.rs`, `DecidedPairs`), and
`groups_past` tells two solids apart only where the operand's own doors
decided the solids they descend from.

So where the operand is a Boolean's result of several solids, which no door
read against each other, the two solids stay in one group. The product
reads their pair again and says it, the made cells included, which the door
said already. Nothing is lost: one pair is reported in two places.

## Owed

The product should discard the made part alone, or the door should hand its
finding on in place of the product's. A reading of which cells a door made
is not on the value today, only which solids it told apart.
