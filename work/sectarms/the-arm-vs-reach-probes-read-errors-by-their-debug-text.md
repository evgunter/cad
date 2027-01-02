---
id: the-arm-vs-reach-probes-read-errors-by-their-debug-text
kind: issue
title: The arm-against-reach probe rows pin tier 3' findings by their Debug text
status: open
opened: 2026-12-26
priority: P3
refs: [10478]
---


`crates/sweep/tests/review_arm_vs_reach_probes.rs` reads what a tier 3′ finding
says out of `format!("{e:?}")` (`finding`, and `run`'s test for an invariant),
and its known failures are matched as strings against the line it prints. A
renamed field or variant changes what a pin matches, and nothing says so.

What would close it: `finding` matching `topo::ValidationError`'s variants, and
the known failures held as typed poses.
