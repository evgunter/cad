---
id: main-red-boolean-reduces-doc-examples-hand-topo-finish-a-plain-body
kind: issue
title: Main red (doc tests): boolean_reduce's two no_run examples hand topo::finish a plain Body where it takes a Built
status: open
opened: 2026-12-01
priority: P2
cost: C
---


Found by ONEROUND's whole-face-verdicts lane (PR 7931's fix pass, 2026-12-01) on its head merged level with main at `d141a178a`…`origin/main` of 2026-12-01; the lines are identical on `origin/main` and the diff does not touch them.

`cargo test --doc -p topo`: 50 passed, 2 failed. Both are the "the same call on finished bodies compiles" examples under `boolean_reduce` in `crates/topo/src/boolean/mod.rs` (the two `no_run` blocks after the `compile_fail,E0308` ones):

    error[E0308]: mismatched types
    let body = topo::finish(Body::<f64>::new(), Tol::witness()).unwrap();
                            ^^^^^^^^^^^^^^^^^^ expected `Built<_>`, found `Body<f64>`

`topo::finish` takes a `Built` now, and the examples were not re-spelled. No PR job runs doc tests (the doc gate renders, it does not compile examples), so nothing reds on it. The two `compile_fail` blocks beside them still "pass", and would whatever they failed on: the pinned stable toolchain does not check a `compile_fail` block's error code.
