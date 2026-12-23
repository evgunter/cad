---
id: the-evaluation-worker-has-a-default-stack-and-a-union-uses-most-of-it
kind: issue
title: The viewer evaluates on a thread with the default 2 MiB stack, and a union of two boxes uses over 1.7 MB of it at opt-level 1
status: open
opened: 2026-12-23
priority: P2
cost: M
---


The evaluation worker is spawned with no stack size (`crates/viewer/src/evalseam.rs:1426`), so it has the standard library's 2 MiB. A stack overflow there is an abort: the application closes, and unsaved work goes with it.

Found on PR 10107, where a viewer test that evaluates on its own thread overflowed the same 2 MiB (`app::properties_pane_tests::a_fitted_picture_says_every_stand_in_it_shows`). Its document is two boxes that cross, one with a filleted edge, joined by a union. With only that scene's frames on the thread, it overflows at 1.70 MB and passes at 1.85 MB, in the test profile (libraries at opt-level 1).

The frames are the kernel's, at the scalar `Sym<f64>`. The largest on that path, read with a debugger where it overflows:

- `Body::split_edge_landing`, 367 KB (`crates/topo`)
- `EdgeCurve::attach`, 160 KB, and `MintedEdge::minted`, 140 KB (`crates/geom-brep`, `certify`)
- `eval::wire::run_op`, 99 KB (`crates/editor-core`)

**Not measured:** the shipped release build, whose frames may be smaller, and the browser's stack.

**Next.** Measure the release build on the same document. Then give the worker a stated stack size, and shorten `split_edge_landing`'s frame, which holds a fifth of the total.
