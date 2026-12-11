---
id: a-turned-narrow-sector-of-a-thin-rod-spends-the-pair-budget-at-interval-below-1e-9
kind: issue
title: Turned thin rods still refuse at ε 1e-12 — a 20° sector of radius 1e-4 spends Budget(Pairs) at Interval (f64 certifies it in 9 splits), and the whole rod a thousand ε round refuses on a cap-to-wall departure at f64 and the pair budget at Interval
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
`Interval` only the banded reading (`line_alike`, `Banded`, `side_on` read as a distance)
offers one, so the likely cause is that reading at a band of `1e-12`:
either the lifted directions do not meet (`line_alike`), or the second
seam's distance from the plane through the first does not read zero at
the band over the side's box. Not traced. The row pins the refusal so
that a move is seen.

## The whole thin rod (same run's head, `baec73dd5b`, run 48640041118)

`a_thin_tube_turned_off_its_stored_pose_is_embedded`'s rod, radius
`1e3·ε = 1e-9`, turned about `(1, 2, 3)` by `0.7`, at ε 1e-12:

- f64: `Uncertified { a: 1v1, b: 3v1, shared: Edge(5v1), arm: Departure }`,
  469 splits / 399 discharged (a cap against its wall at their rim);
- Interval: `Budget(Pairs)` 3v1 × 4v1, 65,527 splits / 27,424
  discharged, about 40 s.

At the default ε and at `1e-6` it is `Embedded` at both scalars (16
discharged / 7 splits at the default). The `Interval` refusal is the
same pair of walls as the sector's, so likely the same banded reading;
the f64 departure is another cause. The torus at `1e-12` does not
finish once turned (its volume does not decide its orientation), so
it is stood down by name. The row pins both refusals.
