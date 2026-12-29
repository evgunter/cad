---
id: a-cut-by-a-stepped-tool-finds-no-classified-piece-at-a-crossing
kind: issue
title: A cut by a stepped tool refuses its names as a kernel bug: a crossing's edge has no piece the boolean classified
status: dispatched
opened: 2026-12-25
priority: P1
cost: M
branch: borders/a-fused-tools-edges-are-told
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

## Read 2026-12-26 (nothing run)

`sense_of` finds nothing in either of two cases, and the words do not say which:
`senses_at` (`emit_topo.rs`) made no entry for the edge, because no
`BooleanNaming::edge_classes` row at the vertex's keys is on it, or it made one
under another name than the crossing's line asks for (the match is on side and
whole name). A tool edge that reads as `OperandEdge::Seam` is a third way in:
`senses_at` puts it in the separate `fused` list, which `sense_of` is not given.
Next step: print the vertex's keys, its class rows and the name asked for.
