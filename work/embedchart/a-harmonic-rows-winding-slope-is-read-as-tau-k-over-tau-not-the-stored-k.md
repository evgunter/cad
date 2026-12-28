---
id: a-harmonic-rows-winding-slope-is-read-as-tau-k-over-tau-not-the-stored-k
kind: issue
title: geom_brep::angle_rate(k) computes a harmonic row's winding slope as τ·k/τ, an interval a few ulps around k at Interval, where ratified C4 says the winding is structure the row stores
status: open
opened: 2026-12-05
priority: P2
cost: E
---


## Finding

From the clip-end design pair (designer B, measured on main `6b41c429`;
probes on `embedchart/design-clip-end-B`, gate `CLIPEND_RATE_EXACT`). A
`Harmonic` row's `u = phase + β·t` reads β = `angle_rate(k)` = τ·k/τ,
which at `Interval` is a few ulps around the integer `k` the row stores.
Times a 1-ulp-wide `t1 = [TAU]`, that makes a ~9e-15 end. The
geom-brep README's C4 says a harmonic image's winding is structure the
row stores, so the code disagrees with ratified text, and that text
needs no change.

## Fix

`angle_rate(k)` returns `T::count(k)`, which is exact at both scalars.
`f64` is unchanged, since `fl(τ/τ) = 1`. Every enclosure still holds the
true image; it only gets narrower.

**Land after `embedchart/clip-end-k` (K), never before.** Alone, it
reddens `a_nodes_corners_hold` (on the grid, ∪, mirrored at Interval)
and `a_two_arc_lunes_hollow_holds_at_both_scalars_in_every_placement`
(split at 0, mirrored, `Uncertified{Departure}` across 6v1). Both
designers measured both green under K plus the exact slope.

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

Shape only, not re-measured: a code finding with no failing case on main. `angle_rate` in `crates/geom-brep/src/pcurve_cache.rs` still reads `tau.rate(winding, tau)` (by inspection).

## Read 2026-12-26 (nothing run)

- The "land after K" condition is met: `log.md` records PR 8328 (clip-end K)
  as merged on 2026-12-05. The two rows named above were not re-run.
- No scalar door called `T::count` was found. The exact one is
  `T::integer(k)`, which `Period::times` (`crates/geom-core/src/period.rs`)
  already uses, so the fix is `angle_rate` returning `T::integer(winding)`.
- `ChartCurve::harmonic` (`crates/topo/src/injective.rs`) already reads the
  winding as `at(f64::from(winding))`, exact, not through `angle_rate`, so
  `deck` sees 0 or ±1. Two readers of one row therefore differ at `Interval`
  today: that one, and those through `Channel::stated` and `Channel::rates`.
- Other callers that would narrow: `chart_region.rs` in topo, `division.rs`
  in mesh, `pcurve_cache.rs` and `trig.rs` in geom-brep.
