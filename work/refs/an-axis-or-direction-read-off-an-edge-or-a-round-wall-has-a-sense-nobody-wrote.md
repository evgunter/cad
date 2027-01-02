---
id: an-axis-or-direction-read-off-an-edge-or-a-round-wall-has-a-sense-nobody-wrote
kind: issue
title: An axis, a direction or a pivot read off an edge or a round wall points a way that nobody wrote, so a cut can go the other way
status: open
opened: 2026-12-26
priority: P0
cost: M
design: true
refs: [answers-that-turn-on-something-the-kernel-picked]
pr: 12484
---


Found by the TOPO orchestrator's search for answers that turn on something the kernel picked (2026-12-26, `122462aba6b`, eps 1e-9, through `pncad-py`). The list is `work/topo/answers-that-turn-on-something-the-kernel-picked.md`.

## What is wrong

The axis and pivot poses (`crates/editor-core/src/eval/wire/pose.rs`, `K::Axis` and `K::Pivot`) take the stored direction of an edge or of a round wall. Which way it runs is a choice of whatever made it.

**Run:**

- A 2 x 1 x 1 box, made as the intersect of two blocks. Its end plane is slid 0.3 m along an edge, and the box is split there. One member order gives 0.6 and 1.4 m3. With the members swapped the plane goes the other way and misses the box.
- Two stacked rods of one radius, one of them turned over, united. The wall's axis is +z or -z by member order. A split 0.3 m along it cuts the body, or misses it.

**Read, not run:** spin, a draft's pull, the steps of a pattern along an edge, and axis mates read the same value.

P0: the same part, made by everyday steps, is cut in another place or not at all, and nothing says so.

## The question

An axis pose needs a sense that the author states: a face that it leaves, say, or a point that it runs towards. What does one without it do: refuse, or build where the sense doesn't matter (a spin by a half turn, a coaxial mate)? The viewer's half is `work/ux/an-axis-mate-between-two-rims-opens-by-their-axes.md`.
