---
id: a-tools-own-edge-flush-with-the-blocks-side-is-named-as-a-seam
kind: issue
title: An edge of a cut's tool that lies in the block's side is named as a seam where the tool's face there is flush with that side
status: open
opened: 2026-12-29
priority: P1
cost: E
---

## What a user meets

A block, `x` in -0.9..0.6, `y` in -0.4..0.4, `z` in 0..0.5, is cut by an L-shaped bar,
`z` in 0.2..0.3, of section (-0.6, -0.5), (-0.3, -0.5), (-0.3, -0.4), (-0.5, -0.4),
(-0.5, -0.2), (-0.6, -0.2). The bar's step, at `y` = -0.4, is flush with the block's side.
The bar's own upright edge at (-0.5, -0.4), between the step and the wall `x` = -0.5, is
an edge of the result over all its length. It is named the seam of that wall and of the
two flush faces, and not the bar's edge.

P1: a wrong name (`crates/editor-core/src/names/README.md`, "Flush edges": a stretch
within one operand's edge is a piece of it). The same edge has the
bar's name when the step stands further inside the block.

It is so for a tool that stands alone, for one of several parts and for a `Union`, so no
uniting of the tool plays in it. A notched bar has two such edges.

## Why

Not traced. The step touches the block's side from outside, so the cut takes no material
behind it, and the block's face is what the result keeps there.

## Done when

The edge has the bar's name, and a test says so for the step flush and for the step
further inside.
