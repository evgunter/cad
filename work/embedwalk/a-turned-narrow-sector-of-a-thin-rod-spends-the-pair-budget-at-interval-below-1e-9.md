---
id: a-turned-narrow-sector-of-a-thin-rod-spends-the-pair-budget-at-interval-below-1e-9
kind: issue
title: A 20° sector of a rod of radius 1e-4, turned or mirrored, refuses Budget(Pairs) between its walls at Interval and ε 1e-12, where f64 certifies it in 9 splits
status: open
opened: 2026-12-10
priority: P2
---


Found by PR 8769's measurement (hosted `probe.yml`, ε 1e-12, slow set,
run 48634812537 on the merged head `3d2f8d8ee7`).

`self_intersection_proves_injectivity`
`a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_holds_turned`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`,
`sector_rod`): the 20° sector at radius `1e-4`, turned about a generic
axis or mirrored across a generic plane, reads at ε 1e-12:

| pose | f64 | Interval |
|---|---|---|
| r 1e-4 turned | `Embedded`, 9 splits | `Budget(Pairs)` 3v1 × 4v1, 65,527 splits / 27,780 discharged |
| r 1e-4 mirrored | `Embedded`, 9 splits | `Budget(Pairs)` 3v1 × 4v1, 65,527 / 27,169 |
| r 1e-3 mirrored | `Embedded`, 9 splits | `Embedded`, 10,175 splits |

At the default ε every one of these is `Embedded` in 9 splits at both
scalars. At f64 the two seam lines get the plane through them as
stated (`crates/topo/src/injective.rs` `stated_parallel`); at
`Interval` only the banded reading (`line_alike`, `Banded`, `near_zero`)
offers one, so the likely cause is that reading at a band of `1e-12`:
either the lifted directions do not meet (`line_alike`), or the second
seam's distance from the plane through the first does not read zero at
the band over the side's box. Not traced. The row pins the refusal so
that a move is seen.
