---
id: the-lilys-leaves-and-sepals-read-no-bracket-at-1e-12
kind: issue
title: At 1e-12 the demo K sweep brackets no lily body (lily_leaf_a and the sepals read as numbers, their enclosures the same as at 1e-9)
status: open
opened: 2026-12-10
priority: P3
cost: M
---


Filed by GREEN (`green/main-reds-12-10`, 2026-12-10).

## Finding

`demos/tour/tests/k_probe_brackets.rs`
`k_probe_brackets_the_lofted_leaf_and_the_sepals_at_eps_1e_12` expects
the demo K sweep to read `lily_leaf_a` and the three sepals as
brackets at 1e-12 (a face's quadrature lane stopping short of the
`1024·ε` target). Since the lily's stem builds at 1e-12 again (the row
had been pinned to the stem's stop since PR 5728), the sweep records
every lily body at 1e-12 as a `number`, with exactly the enclosures it
records at 1e-9 (scratch probe run 48501860841):

```
lily_leaf_a  number  3.64837624146772e-2   3.648637099573654e-2
lily_sepal_a number  2.3534004335167263e-3 2.3537116169591397e-3
```

An enclosure 2.6e-6 wide on a 3.6e-2 volume is far wider than
`1024·1e-12` relative, so a `number` there says the lane reported its
stop as met. Whether the reporting target or the stop's reading is
wrong at 1e-12 is the question; QUAD owns the quadrature lanes and the
`k_probe_brackets` row's docs.

GREEN pinned the row red at 1e-12 on "bracketed bodies at eps 1e-12"
(`test_utils::pinned_red::row`), so it goes red when the reading moves.

Reproduce: `cd demos/tour && cargo test --features probe --test all
k_probe_brackets` (with the pin removed), or
`CAD_TOLERANCE_EPS=1e-12 cargo run --features probe -- k-probe /tmp/k.csv`
and read the `k_probe(demo)\tvolume\tlily` records.
