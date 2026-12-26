---
id: two-round-rods-that-cross-refuse-at-some-radii-since-a-ladder-answers-only-where-it-agrees
kind: issue
title: Two extruded round rods whose axes cross at right angles refuse every Boolean at some radii, as a kernel defect, since PR 11053
status: open
opened: 2026-12-26
priority: P0
cost: M
refs: [a-rod-less-a-cross-pin-panics-in-debug-where-a-ring-path-search-leaves-a-box-reading]
---

Found by a BORDERS review, and bisected there.

## What a user meets

An extruded circle of radius 0.6 along z (z from -1 to 3) and one of 0.4 along
y (y from -3 to 3), their axes meeting at z = 1. Every Boolean of the two
refuses:

> which way a ring run of the section winds is undecided: enclosure
> [3.16e-11, 6.21e-7] cannot be classified against the ambiguity band
> (1e-9, 1e-8). There is no way through: this is a kernel defect; report it

Site: `winding_undecided` in `crates/topo/src/boolean/join.rs`
(`SelfCheck::RingWinding`). Never a wrong body.

## Which merge

**PR 11053** (`d02f0ce8fd`, 2026-12-25). Through Python at ε 1e-9, the second
rod's radius along the top, "turned" being 0.4 with that rod turned 45° about
its axis:

| Main at | | 0.4 | 0.5 | 0.599 | 0.45 | 0.4, turned |
|---|---|---|---|---|---|---|
| `787ed6be33` | PR 11223, the last before it | builds | builds | builds | builds | builds |
| `1014c13b19` | PR 11239, the next that compiles | panics | panics | panics | panics | builds |
| `59de2c6fd9` | PR 11194 | panics | panics | panics | panics | builds |
| `f1fd798af8` | | refuses | refuses | refuses | builds | builds |

Between the first two, only PR 11053 and one line that makes it compile with
main differ under `crates/`. The panic is the assertion that
`a-rod-less-a-cross-pin-panics-in-debug-where-a-ring-path-search-leaves-a-box-reading`
cured by PR 11303 (`ladder.rs`, "a point ladder's rung left a reading over a
box"). By reading, not yet shown: with the assertion narrowed, the ladder still
ends undecided on the same shape of reading (an enclosure of ONE number from
two bounds, minted by `k_stats::straddle`) in some poses. That row found that
its own bodies were right without the assertion; these refuse.

PR 11053's body says that at a point nothing changes in the answers but for a
margin that is no number. These rods are a counterexample.

## Measured at `f1fd798af8`, ε 1e-9 unless said

"Roll 0" is both rods as `extrude` leaves them, which is what a user draws.

| What changes | Result |
|---|---|
| Union, both subtracts, intersect, each in both orders | all six refuse |
| Roll, each rod at 0, 15, 45, 90, 180 | refuses only where both are at 0 or 180 (4 of 25) |
| Roll of one rod by 0.001° to 5° | all build |
| Second radius 0.30 to 0.59 in steps of 0.01 | 4 of 30 refuse: 0.40, 0.44, 0.46, 0.50. 0.599 as well; 0.400001 builds |
| Second radius 0.02 to 0.35, and 0.6 with 0.6 | all build |
| Crossing height, z from -0.5 to 2.5 in steps of 0.1 | 3 of 31 refuse: -0.2, 1.0 and 1.1 |
| 60 random pairs at roll 0 | 4 refuse |
| 100 random pairs, one or both turned | none refuses |
| ε 1e-6, 1e-7, 1e-8 | 0.4, 0.45 and 0.5 all build |
| ε 1e-10 and 2e-12 | some refuse, at other radii |

## Not known

- Which predicate leaves the reading.
- Why the kernel alone does not show it: the same rods as a `sweep` test build
  at `f1fd798af8` for all four radii tried, three of which refuse through
  Python there. A kernel row has to find first what the document hands down
  otherwise.
- Crossings that are not at right angles.

The probes are `rods.py`, `rt.py`, `nm.py` and `zz_rods.rs` in
`analysis/review/split-crossings/` on `borders/lost-regions-by-extent-review`.
The reviewer looks at the first two questions now, and what comes of it goes
here.

**Done** when every pose of the table builds at each ε, with a row of the first
pose in the fast set that goes red on `f1fd798af8`.

## Read 2026-12-26 (nothing run)

On which predicate leaves the reading, narrowed and not settled:

- No function `winding_undecided` is in this checkout. `SelfCheck::RingWinding`
  is now made by `AskedReading::of_ring_run` and `of_run_corner`
  (`boolean/refusal_routes.rs`), both called from `ring_run_turn` in
  `boolean/join.rs`, and there only past its match on the closing.
- `IslandClosing::Planar` and `Wall` return earlier, through `flat_run_turn`. So
  if the path is the same here, the refusal comes of a `Quadric` or a `Carried`
  closing. On two rods that is likely `Carried`, which its doc gives to a
  carried chord's cylinder, read by `chord_join::path_island_winding_closed_by`.
- The ladder over reference points in `chord_join.rs` is `read_paths_from`, by
  `climb_agreeing`. The path's own reading there is `RingPathRead::Lean` or its
  `parity`, so these are the likely candidates.

Next: print the predicate of the `WindingMargin` that `of_ring_run` is given,
before the self check's name goes over it.
