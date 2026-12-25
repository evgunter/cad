---
id: a-cut-by-two-parts-of-one-width-refuses-as-a-kernel-bug
kind: issue
title: A cut by a part standing on another of the same width refuses its names as a kernel bug: a piece of a face held as several borders no recorded discard
status: open
opened: 2026-12-25
priority: P1
cost: M
---

## What a user meets

A block stands on another of the same width, flush with it on two opposite
sides and set back on the other two. The two are put together as an
`Assemble` and cut from a block that holds both. The names refuse: "name
emission found a kernel bug ... a piece of a face held as several borders no
recorded discard between them. There is no way through". Both member orders
do. The recipe is fine, and uniting the two first builds.

| Lower, x × y × z | Upper | Cut from |
|---|---|---|
| ±0.3 × ±0.3 × 0..0.2 | ±0.3 × ±0.1 × 0.2..0.5 | ±0.5 × ±0.5 × 0.1..0.4 |
| ±0.3 × ±0.3 × 0..0.2 | ±0.1 × ±0.5 × 0.2..0.5 | ±0.6 × ±0.6 × 0.1..0.4 |

The second is a beam across the lower block, longer than it, and it refuses
with the same words. Measured at `f64` on main's naming and on the fix of
`a-block-cut-by-a-bolt-assembled-on-its-plate-panics-or-refuses-its-names`.

P1: a plain recipe is refused, in words that send its author to report a bug.

## Where

`emit_topo.rs`, the pass that names the pieces of a face held as several.
The face is divided by the fusing and not by the cut, so the likely cause is
that the cut's discard rows (`BooleanNaming::discards`) hold only the cut's
own: the faces that the inner union dropped between the pieces are in its
steps' rows, which `Through::restate` (`crates/topo/src/boolean/material.rs`)
does not pass on. Read from the code, and not checked.
