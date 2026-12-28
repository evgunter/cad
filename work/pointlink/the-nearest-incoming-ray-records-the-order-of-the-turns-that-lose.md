---
id: the-nearest-incoming-ray-records-the-order-of-the-turns-that-lose
kind: issue
title: link's face_piece records the order of every two incoming rays, those that lose included, so a turn between two of them costs a leaf
status: open
opened: 2026-12-25
priority: P2
cost: E
---


**Read, not run.** `link::face_piece` (`crates/topo/src/link.rs`) takes the nearest incoming ray by turn through `argmin_decided`,
free of exact ties. The nearest is its answer and belongs on the record. `argmin_decided` compares every pair, though, so the order
between two rays that both lose is on the record too. Where that order turns inside a box, the leaf is a flip and the piece is the same.

`shell.rs`'s `MovedWallOrder` is the same shape with nothing to answer: it sorts heights, and the sorted heights do not depend on which
crossing is which.

**Done when** each records only what its caller goes on from, or a site says why the rest cannot turn alone.
