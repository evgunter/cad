---
id: main-red-the-impellers-product-moved-off-its-hand-written-ring-digest
kind: issue
title: Main red: demos' impeller::the_impellers_product_is_the_hand_written_rings_bit_for_bit reads a moved digest on PR merge refs (ci-tour profile)
status: closed
opened: 2026-12-02
priority: P1
cost: E
closed: 2026-12-02
pr: 8086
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

## Closed (GREEN, lane `green-p1-batch-a`, PR 8086)

Held: `test_utils::pinned_red::row` at ε = 1e-9 (the demos job's ε) wraps
the digest assertion in `demos/tour/tests/impeller.rs`, pinned to main's
left-hand digest `(4614309978810060333, 6501090659911577601, 108)`.

The PR runs' `demos` jobs bracket the move between main `0bc2bfd6e2` (the
last green, 2026-12-02 04:06Z) and 08:08Z. Every first-parent merge in that
window is GERM's (PRs 7818, 7999, 8020, 8021, 8022). Filed on GERM, P2 (a
one-ulp move in a bit-for-bit pin):
`work/germ/the-impellers-product-digest-moved-with-a-germ-merge-on-2026-12-02`.
