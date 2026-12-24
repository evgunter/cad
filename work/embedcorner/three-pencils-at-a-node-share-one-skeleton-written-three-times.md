---
id: three-pencils-at-a-node-share-one-skeleton-written-three-times
kind: issue
title: The three pencils at a node share one skeleton, written three times
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## Finding

`injective::pencil` (two shared arcs), `arc_pencil` (one) and `vertex_pencil`
(the node alone) each look up what tier 3 kept of the two corners, read each
wall's quadric against the other's and a product of two planes, decide the
residual, sign the planes over the presented face, and hold the side to tier
3's. The steps are one argument, and each function spells them out. Found by
PR 10175's third review, which left them as they are.

A fourth is planned, for two walls tangent along a ruling that share a node
alone, whose second plane is at infinity
(`two-walls-tangent-along-a-ruling-share-a-node-alone-and-no-separator-reads-them`).

## Repair shape

One reading of a node's pencil that takes the planes and how each is signed,
and three or four callers that find them. Best done with the fourth.
