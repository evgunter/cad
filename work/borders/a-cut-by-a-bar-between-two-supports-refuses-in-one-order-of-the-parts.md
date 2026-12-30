---
id: a-cut-by-a-bar-between-two-supports-refuses-in-one-order-of-the-parts
kind: issue
title: A cut by a bar between supports, put together as an Assemble, refuses as a kernel bug in some orders of the parts and builds in the others
status: dispatched
opened: 2026-12-25
priority: P1
cost: M
branch: borders/a-fused-tools-steps-are-named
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

Two L-shaped blocks, one on the other and turned half round, refuse with the
same words in both orders, and build when united first (volume 0.25): lower
±1 × ±1 less its x > 0, y > 0 quarter, z 0..1; upper ±1 × ±1 less its x < 0,
y < 0 quarter, z 1..2; cut from ±0.5 × ±0.5 × 0.5..1.5. The cut leaves two
pockets that meet at the inner corner alone. It is not known to have the same
cause. Until it builds, no cut reaches the naming of a tool's corner held as
several vertices beside what the fusing took (`Obstacles::split_corner`,
`crates/editor-core/src/names/borders.rs`), and one row over the record stands
in for it (`a_tools_fold_gives_the_walls_that_its_union_gives`, same file).

P1: the order of the parts decides whether it builds, and the words blame the
kernel. Uniting the parts first builds.

## Why

Not traced. The words are `UNREAD` of `crates/topo/src/boolean/material.rs`:
`Through` lost a cell of the material that one step of the fusing merged or
divided and a later one took on.

## Done when

Every order of both scenes builds, with one set of names.

## Read 2026-12-26 (nothing run)

`UNREAD` does not say which reader failed: `material.rs` gives the same words
from `assembled`, `lost_after`, `Through::of`, `Through::absorb`,
`Through::read_again`, `Through::restate` and `Through::respell`. So the "Why"
above holds only as one candidate.
Two kinds of failure are under it. In `Through::of` a face of a step's result
has no entry in the holders or a record cites no place. In `restate` and
`respell` a cell of the material did not read back: `Through::face`, `edge` and
`vertex` return an unknown key unchanged, and it is refused only later, by
`held_by(tool)` or `tool.get_face`. Next step: give each site its own words, or
log the site, and run the one order that refuses.

## A pinwheel of three boxes, 2026-12-29

Three boxes that touch each other in a ring refuse with the same words:
x 2..3, y 2..3, z 0..3; x 1..2, y 0..3, z 0..2; and x 0..3, y 1..2, z 2..3. United first, they
cut a block of 1.5..2.5 each way to 0.25, and one of -1..5 each way to 204. That the cause is the one
above is a guess. The first place to look is `Through::images`
(`crates/topo/src/boolean/material.rs`).
