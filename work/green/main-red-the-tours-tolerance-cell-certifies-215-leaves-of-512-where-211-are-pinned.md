---
id: main-red-the-tours-tolerance-cell-certifies-215-leaves-of-512-where-211-are-pinned
kind: issue
title: main red (demos): the tour's tolerance cell certifies 215 leaves of 512 where its header and its row pin 211
status: open
opened: 2026-12-24
priority: P2
---

## Finding

`demo-tour::all eps_regression::certified_cells_run_green_at_default_eps`
is red at main's `454f729091`, run there alone in a checkout of its own
(2026-12-24):

> `src/tolerance.rs:475:17`: the header's leaf counts at 512 leaves:
> `Receipt { certified: 215, refused: 297, splits: 511 }`, left
> `(215, 297)`, right `(211, 301)`

The demos job runs this test on every pull request that selects it
(`.github/workflows/ci.yml`, the tour suite). It was green on
`f2ece83688`, whose main is `4c7a1ec00f`, so what moved it is among
main's merges between `4c7a1ec00f` and `454f729091`. Not bisected.

Four more leaves certify and four fewer run out of budget: the certified
mass the cell prints is 95.6683%, against the 94.9% in the header. So it
reads as a gain in what the interval lane proves, and not as a wrong
answer.

## What a fix needs

The merge that moved it found, and the pin with it: the counts at
`demos/tour/src/tolerance.rs` (the row, and the "211 leaves" and "301
refused" of the module docs and of the mass column's comment), and the
masses the header quotes, from one run.
