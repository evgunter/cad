---
id: an-interval-run-may-read-an-f64-runs-root-outside-its-bracket
kind: issue
title: An Interval run reading an f64 run's stored root past the rounding reach may find it outside its own bracket, unmeasured
status: open
opened: 2026-12-14
priority: P2
refs: [9181]
---


Filed by the SCALAR orchestrator from `[ev]` PR 9181's ruling (2026-12-14).

#8145's leaf-against-witness reading holds an `Interval` leaf's bracket to every member's root. The `f64` witness's stored number then falls inside the leaf's reach, and where the leaf answers, the witness answers the same.

After 9181 the `f64` number says which root, not how near. Past the rounding reach it can lie u·L ÷ sine from the model's root (56 bands measured at ε 1e-12 on a 1 km cylinder, sine 1e-3). That is outside the `Interval` leaf's proved bracket.

Not measured: what a reader does when the `Interval` run meets an `f64` run's stored root outside its own bracket. A loud refusal is acceptable. A silent different answer is not.

**Owed.**
- Find the readers that carry an `f64` witness's parameter into an `Interval` run (the dual and lane differentials, the census).
- Build one row past the reach (the 56-band body), and show that it refuses or agrees.
