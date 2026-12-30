---
id: the-angle-between-two-edges-or-axes-turns-on-which-way-each-is-stored
kind: issue
title: The angle between two edges, or two axes, is a or 180 degrees minus a by which way each is stored
status: open
opened: 2026-12-26
priority: P1
cost: M
design: true
refs: [answers-that-turn-on-something-the-kernel-picked, a-face-read-as-a-plane-has-no-stated-sense]
---


Found by the TOPO orchestrator's search for answers that turn on something the kernel picked (2026-12-26, `122462aba6b`, eps 1e-9, through `pncad-py`). The list is `work/topo/answers-that-turn-on-something-the-kernel-picked.md`.

## What is wrong

`angle` (`crates/editor-core/src/eval/measure.rs`) takes `atan2(|u x v|, u . v)` of two `Carrier::Line` directions. Which way an edge's line runs is a choice of whatever made the edge, and nobody wrote it.

**Run:** one wedge (volume 1.5), made as the intersect of two blocks. The angle between the same two edges reads 135 degrees, and 45 with the members listed the other way round. Drawn, or cut from a block, it reads 135.

## The question

What the angle between two edges means: at a shared corner, between the two directions leaving it; otherwise 0 to 90 degrees, unless the author states a sense. `flag` and `edge_facing` already give an edge a sense by naming a face with it.

The half about faces is `work/coincide/a-face-read-as-a-plane-has-no-stated-sense.md`.
