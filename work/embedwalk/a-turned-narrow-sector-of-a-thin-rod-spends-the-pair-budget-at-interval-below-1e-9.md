---
id: a-turned-narrow-sector-of-a-thin-rod-spends-the-pair-budget-at-interval-below-1e-9
kind: issue
title: Turned thin rods still refuse at ε 1e-12 — a 20° sector of radius 1e-4 spends Budget(Pairs) at Interval (f64 certifies it in 9 splits), and the whole rod a thousand ε round refuses on a cap-to-wall departure at f64 and the pair budget at Interval
status: closed
opened: 2026-12-10
priority: P2
closed: 2026-12-24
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

## The 100° and 170° sectors (2026-12-10, main `933083f6b6`)

Hosted `probe.yml` at ε 1e-12, run 48691264889 (a temporary probe test
on `sector_rod`, as built, turned and mirrored). Every f64 read and
every as-built read is `Embedded` in 7 splits; at `Interval`:

| sector, radius | turned | mirrored |
|---|---|---|
| 100°, `1e-4` | `Embedded`, 7 splits | `Embedded`, 35,672 splits, 17.6 s |
| 100°, `1e-5` | `Budget(Pairs)` 3v1 × 4v1, 65,527 / 26,335 discharged, 22 s | `Budget(Pairs)`, 65,527 / 27,249, 23 s |
| 100°, `1e-6` | `Budget(Pairs)`, 65,527 / 27,189, 23 s | `Budget(Pairs)`, 65,527 / 27,289, 23 s |
| 170°, `1e-3` | `Embedded`, 7 splits | `Embedded`, 7 splits |
| 170°, `1e-4` | `Embedded`, 7 splits | `Embedded`, 17,074 splits, 8.2 s |

So the class is not the 20° sector's alone: a wider sector refuses or
spends tens of thousands of splits at `Interval` once its radius is small
against its length, the same pair of walls. At the default ε every one
of these is `Embedded` in 7 splits (run 48691251561). The 100° sector
at `1e-6` is pinned beside the 20° one in
`a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_holds_turned`.

## Closed (2026-12-24, `embedgate/side-names-its-graph`): fixed

Where both walls are read by a side along one and the same of the two seams,
that seam's graph is offered (`injective.rs`, `one_side_edge`), and no plane
through both is needed. At ε 1.37e-12, the least the tests now run at, and
`Interval`, with that switched off and on:

| rod | pose | off | on |
|---|---|---|---|
| 20° sector, `1e-3` | mirrored | `Embedded`, 8,618 splits | `Embedded`, 8 |
| 20° sector, `1e-4` | turned | `Embedded`, 53,994 | `Embedded`, 8 |
| 20° sector, `1e-4` | mirrored | `Budget(Pairs)` | `Embedded`, 8 |
| 100° sector, `1e-6` | turned, mirrored | `Budget(Pairs)` | `Embedded`, 7 |
| whole, `1.37e-9` | turned | `Budget(Pairs)` | `Embedded`, 7 |

The cap against its wall, which refused on `Departure` at ε 1e-12, is
`Embedded` at 1.37e-12 with the change off too, at `f64`. Which change on main
did that was not found. The turned torus finishes there now, and runs out of
pairs:
`a-turned-thin-torus-in-an-upper-and-a-lower-half-runs-out-of-pairs-below-a-tenth-of-a-micrometre`.
