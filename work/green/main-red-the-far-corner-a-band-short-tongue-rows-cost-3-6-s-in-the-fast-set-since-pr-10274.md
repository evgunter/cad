---
id: main-red-the-far-corner-a-band-short-tongue-rows-cost-3-6-s-in-the-fast-set-since-pr-10274
kind: issue
title: Main red (fast set): topo's the_far_corner_a_band_short_is_refused_and_a_band_past_is_embedded costs 3.6 s at each scalar since PR 10274
status: closed
opened: 2026-12-24
priority: P1
cost: E
refs: [10274]
closed: 2026-12-24
---


Found by SPLICE's PR 9793 landing lane on main `e10a354bb7` (4.60 s at `f64` and 3.73 s at `Interval`, run alone, locally; about 0.25 s an hour earlier), and bisected by SPLICE's torus-P0 unit.

## What

`topo`'s `tongue_rows::{at_f64,at_interval}::rows::the_far_corner_a_band_short_is_refused_and_a_band_past_is_embedded` (`crates/topo/src/tongue_rows/rows.rs`) passes, but costs past the gate's 1 s bar for a fast-set test. Its cost is red, not its verdict.

## The bisection

Each test alone, three runs, wall clock with the process's start, local debug build (these are local readings, not the hosted measurement):

| main | at `f64` | at `Interval` |
|---|---|---|
| `21523eaf21` (PR 10227) | 0.43–0.53 s | 0.47–0.48 s |
| `99f141d992` (PR 10207) | 0.39–0.44 s | 0.45 s |
| `cc6f6e928e` (PR 10274) | 3.65–3.83 s | 3.68–3.94 s |
| `e10a354bb7` | 3.59–5.06 s | 3.62–4.10 s |

The two merges between `99f141d992` and `cc6f6e928e`'s first parent change no file of `topo`, `geom-brep`, `geom` or `geom-core`. So the step is PR 10274 (`embedgate/depth-floor`), which lets the injectivity question split past the depth floor (`crates/topo/src/clearance.rs`). EMBEDGATE is its likely owner.

**What done is.** The row under the bar again at the same assertions, or in the slow set of `.config/nextest.toml`.

## Closed (2026-12-24): moved to the slow set

Both scalars are now in the slow set of `.config/nextest.toml`, beside the
tongue rows' other slow entries, so they run every night at every ε and on
a PR that edits their file. The hosted gate read them at 1.19 s and 1.21 s
(PR 10421's closure job, runner at 1.23× the median). The same job read
editor-core's
`a_rerun_asks_again_only_what_changed::two_halves_of_one_split_land_again_deciding_nothing`
at 1.38 s past the 1 s bar, with no row; it moves to the slow set too. The
3.6 s cost is PR 10274's split past the depth floor. Whether the row
should be cheaper again is EMBEDGATE's to judge; no fix row is filed, since
nothing reads wrong.
