---
id: main-red-boolean-reduces-doc-examples-hand-topo-finish-a-plain-body
kind: issue
title: Main red (doc tests): boolean_reduce's two no_run examples hand topo::finish a plain Body where it takes a Built
status: closed
closed: 2026-12-10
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

## Closed

No nightly has run the doc tests since 2026-12-07, so this is closed on a read of the code. Commit `81fc28d0f5` (PR 7962, `embed/records`) re-spelled both `no_run` examples as `topo::finish(topo::Built::of(Body::<f64>::new()), Tol::witness())` (`crates/topo/src/boolean/mod.rs:6877, 6902`). The re-spelled call matches the signatures on main. `finish` takes a `Built<T>` and returns `T::Finished` (`crates/topo/src/finish.rs:1204`), and `Built::of` takes a `Body<T>` (`finish.rs:54`). `f64`'s `Finished` is `AtRestBody<f64>` (`crates/topo/src/props.rs:8796`), which is a `FinishedBody` (`finish.rs:463`), and that is what `boolean_reduce` takes. `AtRestBody`, `Built` and `finish` are all re-exported from `topo` (`crates/topo/src/lib.rs:1909-1913, 1951-1952`). The row's note on the two `compile_fail` blocks (stable does not check their error code) is a property of the toolchain, not a red.
