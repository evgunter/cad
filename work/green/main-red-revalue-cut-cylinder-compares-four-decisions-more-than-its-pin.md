---
id: main-red-revalue-cut-cylinder-compares-four-decisions-more-than-its-pin
kind: issue
title: Main is red on revalue_cut_cylinder: it compares 3,118 decisions in step where its pinned red names 3,114
status: closed
opened: 2026-12-24
closed: 2026-12-25
---


Met by MSOLVE's PR 10857, which does not move it: main's own `be2b9dfc41`,
built and run beside that branch, fails the same way.

`editor-core::all revalue_corpus::revalue_cut_cylinder` (slow set) is a
pinned red. At the default ε it still stops where it is pinned to stop, on
the row's move (`left: Some(InStep)`, `right: Some(Apart)`), but it names
`compared: 3118` where the pin names 3114. On main's `f5fdd8adbf`, merged
into the same branch, it agreed with its pin, so what moved it merged
between those two. Not bisected.

`revalue_boss_union_apart_to_its_parting` and
`revalue_plate_param_apart_to_its_parting`
(`main-red-three-tilted-cut-rows-and-two-revalue-rows-moved-on-12-24`) moved
in the same range: `(3014, 2205)` to `(3032, 2205)`, and `(4471, 5425)` to
`(4493, 5425)`.

## Closed

PR 10682 took its pin off, `a04d913923`. The row passes at 1e-6, 1e-9 and 1.37e-12 with main's `506aa77356e` merged into PR 10857's branch.
