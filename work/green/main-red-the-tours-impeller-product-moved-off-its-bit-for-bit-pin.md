---
id: main-red-the-tours-impeller-product-moved-off-its-bit-for-bit-pin
kind: issue
title: Main red at f2b488fa7: the tour's impeller product reads one ulp and another digest off its bit-for-bit pin
status: open
opened: 2026-12-02
priority: P2
cost: E
---


## What

`demo-tour::all impeller::tests::the_impellers_product_is_the_hand_written_rings_bit_for_bit`
(`demos/tour/tests/impeller.rs`) fails on clean main at `f2b488fa7`,
default eps, ordinary dev build:

```
assertion `left == right` failed: the impeller's product moved
  left: (4614309978810060333, 6501090659911577601, 108)
 right: (4614309978810060332, 3530927026014514401, 108)
```

The first figure is one bit off its pin and the digest beside it
differs; the count holds.

Found by GERM `[sizes]` stage S4's lane (PR 8014), whose hosted `demos
(tour + wild)` job went red on it at `6137ba899`. The branch reads the
same two tuples as main, on this lane's box and on the runner, so the
move is main's and not that PR's. No file under `work/` named the test.
Which merge moved it was not bisected.

## Owed

Find the merge that moved the product, and decide whether the new
reading is right: re-pin with its reason, or fix what moved it.
