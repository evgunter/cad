---
id: a-cut-by-a-stepped-tool-finds-no-classified-piece-at-a-crossing
kind: issue
title: A cut by a stepped tool refuses its names as a kernel bug: a crossing's edge has no piece the boolean classified
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: M
---

## What a user meets

Blocks stacked in steps, put together as an `Assemble` and cut from a block
that holds the steps. The names refuse in every order of the parts: "name
emission found a kernel bug ... a crossing's edge has no piece the boolean
classified at the crossing". The recipe is fine, and uniting the parts first
builds.

| Parts | Cut from |
|---|---|
| ±0.3 × ±0.3 × 0..0.2; -0.3..0.1 × ±0.3 × 0.2..0.6; -0.3..-0.1 × ±0.3 × 0.6..0.8 | 0..0.5 × ±0.5 × 0.2..0.5 |
| ±0.6 × ±0.6 × 0..0.2; -0.1..0.6 × 0.2..1 × 0.2..0.3 | -0.3..0.7 × -0.3..0.4 × 0.2..0.6 |
| (±1 × ±1 × ±0.1 with ±0.2 × ±0.2 × 0.1..0.5 on it) less ±1 × ±0.05 × ±1 | 0..0.6 × ±0.4 × 0.1..0.4 |

Measured at `f64` on the cure of
`a-block-cut-by-a-bolt-assembled-on-its-plate-panics-or-refuses-its-names`,
and the first two refuse with the same words on `main` at `a72ea3769d`. There
the third refuses so in one order, and in the other the cut itself refuses.

P1: plain blocks, and the words blame the kernel.

## Why

Not traced. In all three the block's bottom or a wall of it lies in a face of
the tool, so the crossing stands on a flush pair. The words are
`sense_of`'s in `crates/editor-core/src/names/emit_topo.rs`.

## Done when

The three scenes build, with one set of names in every order of the parts.

## Closed

The edge that crosses ran where one part had a rim that the uniting took: the parts still
have it, and the naming looked rims up on the parts. It now takes a rim only where the
united tool still has an edge along it, so the edge is the seam of its two faces. The
three scenes build with one set of names in every order
(`a_stepped_tools_glued_rim_names_no_edge_of_the_cut`).
