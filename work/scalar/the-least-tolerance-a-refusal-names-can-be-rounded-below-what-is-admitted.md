---
id: the-least-tolerance-a-refusal-names-can-be-rounded-below-what-is-admitted
kind: issue
title: The least tolerance a refusal names can be rounded below what the kernel admits
status: open
opened: 2026-12-26
priority: P3
cost: C
---


`EpsFloor`'s sentence (`crates/geom-core/src/tolerance.rs`) and the
recourse of `EditError::InvalidTolerance`
(`crates/editor-core/src/edit.rs`) print `eps_min(K)` as `{:.2e}`, which
rounds to nearest. Where it rounds down, the value offered is itself
refused. At K = 3 the least ε is 6.1535e-12 m, and the refusal offers
6.15e-12. At the default K it rounds up (1.3675e-12, printed 1.37e-12), so
a run that sets no K does not meet this.

The number should be rounded up at the digits it is printed to, in one
place that both sentences read.
