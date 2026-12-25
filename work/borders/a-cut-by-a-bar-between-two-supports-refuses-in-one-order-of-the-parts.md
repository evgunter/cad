---
id: a-cut-by-a-bar-between-two-supports-refuses-in-one-order-of-the-parts
kind: issue
title: A cut by a bar between supports, put together as an Assemble, refuses as a kernel bug in some orders of the parts and builds in the others
status: open
opened: 2026-12-25
priority: P1
cost: M
---

## What a user meets

A bar lies across supports, all put together as an `Assemble` and cut from a
block that holds the bar's whole length and rests on the supports' tops. Some
orders of the parts refuse: "A/B lockstep invariant violated: a cell or
record of a cut's material reads back to no cell or record of its tool
(kernel bug or corrupt reduction)". The others build, with one set of names
and the right volume, 0.44.

| Supports, x (each ±1 × -0.1..0.1) | Refuses |
|---|---|
| -1.5..-1 and 1..1.5 | 1 order of 6 |
| -1.5..-1, -0.25..0.25 and 1..1.5 | 7 orders of 24 |

The bar is ±2 × ±0.2 × 0.1..0.3, and the block ±3 × ±0.5 × 0.1..0.2. In the
first the order that refuses is the second support, the first, then the bar:
the bar joins last.

Measured at `f64` on the cure of
`a-block-cut-by-a-bolt-assembled-on-its-plate-panics-or-refuses-its-names`.
On `main` at `a72ea3769d` every order refuses with these words.

P1: the order of the parts decides whether it builds, and the words blame the
kernel. Uniting the parts first builds.

## Why

Not traced. The words are `UNREAD` of `crates/topo/src/boolean/material.rs`:
`Through` lost a cell of the material that one step of the fusing merged or
divided and a later one took on.

## Done when

Every order of both scenes builds, with one set of names.
