---
id: boolean-bound-parallelism-verdicts-are-levered-at-a-short-or-unit-arm
kind: issue
title: The boolean's bound-parallelism verdicts (parallel_same, levered at the shorter of two sectors' arms) read a Zero as 'same ray' for long bounds that part by many bands
status: open
opened: 2026-09-29
priority: P2
cost: M
---


Filed by CONTACT-9's class sweep. Unverified: no fixture has reached
it.

Two verdicts in the boolean's vertex lanes still read a direction
levered at a length that is not the bounds' own:
- `sectors.rs` `parallel_same` (`bool_dir_parallel`, `bool_dir_same`)
  levers two coplanar sectors' bounds at the shorter arm of the pair.
  Its Zero means "these bounds are one ray", and `sector_overlap` then
  reads the identical-region case.
- `recl.rs` `parallel_same_dir` (`bool_ee_collinear`) levers two On
  mentions at `T::one()`. Its Zero groups them into one ray event, so
  the edge-edge engine runs where two edge-sector events were due.

Two 10 m bounds 1e-9 rad apart part by 10 bands at their far ends, and
both readings call them one ray.

Both are downstream of side codes that CONTACT-9 now reads at the far
vertex. A pair reaching `sector_overlap` has all four bounds On in
metres. A mention reaching `parallel_same_dir` is a metric On. So the
two bounds already lie within the band of each other's planes, which
narrows the pose but does not close it. The metric reading here is the
far vertices' distance from each other's line, or each far vertex's
distance from the other bound's ray.

## 2026-10-29 — one check now, both readings at the shorter arm (SPLITDOOR)

`recl.rs` `parallel_same_dir` is gone: PR 5983 merged it into
`sectors.rs` `parallel_same`, which both readings now call with their
own `Parallelism` (`refusal_routes.rs`): `BOUNDS_PARALLEL`
(`bool_dir_parallel`, `Coincide::Sectors`) and `RAY_COLLINEAR`
(`bool_ee_collinear`, `Coincide::EdgeOnEdge`), both normalized before
the lever. The second bullet's "at `T::one()`" premise was already
stale before that merge: `recl_edges` levers the ray-event grouping at
`mentions[i].arm.min(mentions[j].arm)`, the shorter mentioning sector's
arm. So both readings are now the first bullet's case, a Zero at the
shorter arm where each bound's own reach is known. The pose above
stands for both.

Moved from SECTOR to CONTACTHOLD on 2026-11-20, by `git mv`, when SECTOR merged into CONTACTHOLD: SECTOR held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CONTACTHOLD carries.

Moved from `work/contacthold/` to `work/hone/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live. Re-banded P3 → P2: a lever that is sound for one verdict and not the other is error propagation, P2's standing example.

## Read 2026-12-26 (nothing run)

- Still live. The one check is now named `parallel_same_as` (`boolean/sectors.rs`), and it still levers the sine at one arm. Its production callers: `bounds_overlap` (the identical-region readings) and a bound's bend reading beside `bound_bend`, both through `exact_lever`, the shorter of the two reaches; and `recl.rs`'s ray-event grouping, at `mentions[i].arm.min(mentions[j].arm)`.
- Where the false Zero can bite first: `bounds_overlap` asks the four `within_curve_signs` readings before the two identical-region ones, and stops at the first that holds, so the parallel reading matters only where neither sector's bound reads inside the other. There a Zero on both pairs answers `Overlap`.
- In `recl.rs` a Zero groups two mentions as one ray event, then every pair in the group is read again at the same shorter arm, so that second reading does not catch it.
