---
id: a-thin-rod-a-hundred-units-out-refuses-a-cap-against-its-wall-on-departure
kind: issue
title: A rod of radius 1e-6 a hundred units out refuses a cap against its wall on Departure at the default ε, whole or as a 100° or 170° sector
status: closed
opened: 2026-12-10
priority: P2
refs: [a-turned-narrow-sector-of-a-thin-rod-spends-the-pair-budget-at-interval-below-1e-9]
closed: 2026-12-24
---


Found by the narrow-sector row's closing measurement (2026-12-10, main
`933083f6b6`, hosted `probe.yml` run 48694338016, sweep, default ε
`1e-9`; a temporary probe test, since deleted).

A valid body refused. `self_intersection_proves_injectivity`'s rods,
length 1 along `z`, moved by the translation `(100.3, -99.7, 100.1)`
(the "a hundred units out" pose of
`a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_holds_turned`),
read at both scalars alike:

| rod | radius | in place | a hundred units out |
|---|---|---|---|
| whole (`thin_rod_at`, two half cylinders) | `1e-4`, `1e-5` | `Embedded`, 7 splits | `Embedded`, 7 splits |
| whole | `1e-6` | `Embedded`, 7 splits | `Uncertified { 1v1, 3v1, shared: Edge(5v1), arm: Departure }`, 3,267 splits, about 2.8 s |
| 100° sector (`sector_rod`) | `1e-4`, `1e-5` | `Embedded`, 7 | `Embedded`, 7 |
| 100° sector | `1e-6` | `Embedded`, 7 | the same refusal, 3,223 splits |
| 170° sector | `1e-5` | `Embedded`, 7 | `Embedded`, 7 |
| 170° sector | `1e-6` | `Embedded`, 7 | the same refusal, 3,089 splits |

(The 20° sector does not build at `1e-6`: `ArcDiameterClearance`.) At ε
1e-12 the 100° sector refuses the same way (run 48693539113, 2,795
splits). Face 1v1 is a cap (a plane) and 3v1 a wall; the pair shares
their rim edge, so the refusal is a cap leaving its wall at the rim. A
hundred units out a coordinate's rounding is about `1.4e-14`, and the
rod's radius is `1e3·ε`: the departure is likely read at a cell whose
rim is a few roundings of its radius off the stored circle, the same
refusal the whole rod a thousand ε round gives turned at ε 1e-12
(`a-turned-narrow-sector-of-a-thin-rod-spends-the-pair-budget-at-interval-below-1e-9`,
"The whole thin rod"). Not traced: which arm reads the departure
(`topo::clearance`'s walk or `topo::injective`'s reading) is the first
question, and so whose ground the fix is.

Pinned, so a move is seen, by
`a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_holds_turned`
(the 100° sector at `1e-6`, a hundred units out).

## 2026-12-10 — under the per-cell depth floor (EMBEDCONE, PR 8930)

Evidence only; the status is EMBEDWALK's. With the walk's depth floor read per cell on area (`clearance::at_floor`), `a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_holds_turned`'s 100° rod of radius `1e-6` a hundred units out no longer refuses its cap against its wall on `Departure`. It spends the pair budget on that cap and wall, at both scalars: 65,527 splits at the default ε (hosted probes 48719401928 and 48724574109) and at `1e-12` (48719039110). PR 8930 re-pins the leg so.

## 2026-12-13 — the 100° sector certifies once no run gates a cell (EMBED no-run-gate)

Evidence only; the status is EMBEDWALK's. On `embed/no-run-gate` with main `7adcfa85a9` and near-run `7698d5dab5` merged, the 100° sector of radius `1e-6` a hundred units out is `Embedded` at both scalars at the default ε: 9 candidate pairs, 7 splits, 6 cells certified, 4 by kind. That is the as-built sector's receipt. `a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_holds_turned` re-pins it `Embedded`. The whole rod a hundred units out was not read here, and neither was the sector at `1e-12`.

## Closed (2026-12-24): every rod of the table holds

On main as of `5ab24b01fe`, with `embedgate/side-names-its-graph`'s change off
and on alike: the whole rod, the 100° sector and the 170° sector, of radius
`1e-5` and `1e-6`, a hundred units out, are each `Embedded` in 7 splits, at both
scalars, at ε 1e-9 and at 1.37e-12.
