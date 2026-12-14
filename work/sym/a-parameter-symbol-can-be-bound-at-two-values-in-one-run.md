---
id: a-parameter-symbol-can-be-bound-at-two-values-in-one-run
kind: issue
title: Sym::param binds a symbol at whatever value each call is handed, so one symbol can carry two numbers in one run
status: open
opened: 2026-12-10
priority: P3
cost: E
---


`Sym::param` (`crates/geom-core/src/sym.rs`) binds its symbol at whatever value each call is handed, so two calls at two values put one symbol at two numbers in one run. The struct's own doc comment admits this. Under EX2 (PR 8855) a parameter is an input leaf, so its binding should be one per session.

Fix: inside a session, record a symbol's first binding and fail loudly on a different second one. `param_over` already checks this in debug builds. Both designers of fork 8855 agreed on the fix. They differed only on whether it rides with the valuation unit, and it was put here as a separate row.
