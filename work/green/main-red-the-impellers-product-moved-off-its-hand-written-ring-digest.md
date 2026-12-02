---
id: main-red-the-impellers-product-moved-off-its-hand-written-ring-digest
kind: issue
title: Main red: demos' impeller::the_impellers_product_is_the_hand_written_rings_bit_for_bit reads a moved digest on PR merge refs (ci-tour profile)
status: open
opened: 2026-12-02
priority: P1
cost: E
---


Found by TANG's `tang/circle-locus-arm` lane (PR 7987), whose `demos` job
failed on the merge with main on 2026-12-02. Not that PR's: PRs 8014,
7573 and 7923 fail it identically on their merges the same morning, and
main's own pushes skip `demos`.

## Measured

`demos/tour`'s `tests/impeller.rs`, hosted CI's `demos (tour + wild)`
job, `cargo nextest run --cargo-profile ci-tour --profile ci`:

```
assertion `left == right` failed: the impeller's product moved
  left: (4614309978810060333, 6501090659911577601, 108)
 right: (4614309978810060332, 3530927026014514401, 108)
```

The volume's bits moved by one, and the points' digest moved. Locally on
the dev profile, at PR 7987's head before main's latest 87 commits, it
passes.

## Owed

Find the main commit that moved the digest (bisect the merge refs),
and either re-cut `WANT` with its reason, as the test's doc does for its
last move, or fix what moved it.
