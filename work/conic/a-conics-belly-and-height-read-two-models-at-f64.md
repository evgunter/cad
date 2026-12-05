---
id: a-conics-belly-and-height-read-two-models-at-f64
kind: issue
title: A conic's belly and its height read two models at f64 (the stored seam as it lies; the stated plane), parting by about u·a, and a decision pairing their extremes is off by as much as a near-coplanar pair's swing
status: open
opened: 2026-12-01
priority: P2
cost: M
design: true
---


Filed by ONEROUND from PR 7543 (`oneround/conic-pair-readers`), its second delta read (`analysis/oneround/conic-pair-readers/delta2-report.md` on `oneround/conic-pair-readers-review` at `4dc4409c1`, m1 and m2), at the orchestrator's ruling on W2.

## The two models

`crates/geom/src/curves/conic.rs` reads a conic's height over a plane through `o` with unit normal `n` two ways:

- **`Conic::height_along` → `Height`** takes the frame as square ("A unit frame, by its type"). `Conic::along` crosses `n` into the stated plane, `(w × n) × w`, and dots the stored `u_ref`, `v_ref` with it. That is the height of the conic its frame states.
- **`Conic::belly_along`** (`Real::harmonic_belly`, exact at `f64`) reads the stored seam as it lies: `A = a·(u·n)`, `B = b·((w × u)·n)`, `D` from the stored point. That is the height of the curve the stored numbers state.

At an enclosure scalar both are read over a box holding a rotation, where they are one formula (`work/onehome/an-enclosure-frame-holds-a-rotation-by-its-mints-and-no-type-states-it.md`). At `f64` they are two reals. The stored seam's departure from square (`u·w`, a few `u`) puts the stored conic's far side about `u·a` off its stated plane. The review measured the parting at 1.1e-14 m for `a` = 1e2, 1.1e-13 at 1e3, 1.2e-10 at 1e6 and 1.8e-7 at 1e9 (`review3/out/meet.txt`).

## What it costs

- **A decision that pairs the belly's nearer extreme with the height's far one** is off by as much as the swing on a near-coplanar pair, whose swing is itself about `u·a`. Two arc-held ellipses of one size in one plane, turned 0.7 rad about a shared point (the suspects' family G, fat, `a` = 1e8, at 0, 0.3 and −3 m of arc, ε 1e-12, `f64`): their stored frames tilt by about `u`, so `conic_conic` reads them across planes. With the belly in `Over` the roots were off and the polish refused on `curve_pair_pose_basin`. Main at `812374b83` reads all three wrongly. PR 7543 now reads `Over` on the height's own extremes alone; `arc_held_rows`' `two_arc_held_ellipses_in_one_plane_meet_where_they_are_turned_at_f64` pins it.
- **Posing roots from one model's extremes cancels where the other would not.**
  - The review's `probe_far_roots` (`review3/probe_far_roots.rs`): a centre-held ellipse with its centre `a` off, crossed 1e-9 m deep at its vertex. Roots posed from the height's `c₀ ∓ A` stand off the belly's half-chord by 3.8e-9 m at `a` = 1e3, 5.1e-7 at 1e4, 1.5e-5 at 1e5 and 5.4e-4 at 1e6. PR 7543 poses `line_conic`'s and the plane door's roots from the belly's extremes (`Height::roots_from`), pinned by `held_bound_rows::a_shallow_crossing_of_a_far_centred_conic_reads_its_roots_from_the_belly`.
  - In `conic_conic`, which now reads one model, the transverse roots come from the height's cancelling extremes. Three `Interval` circle poses of the unit's ladder slice refuse on `curve_pair_pose_basin` at 1e-12: a circle across a thin section (`a` = 1e4), at 0.3 m with γ 90°, at −3 m with γ 30° and with γ 5°. They answered with the belly's extremes. Main reads all three wrongly; they are listed in `ladder_rows`' `REFUSING`.

So neither placement of the belly is right everywhere. The belly buys digits where the swing stands far past the parting, and costs the answer where the swing is about the parting.

## The candidates

1. **Gate the belly on a bound of the parting against the swing.** The parting is bounded at `f64` from the stored seam's departure (`|u·w|`, `|v − w×u|`) times the semi-axes. The belly's nearer extreme replaces the height's only where the swing clears that bound by the decision's margin; elsewhere both extremes are the height's.
2. **One model for both readings.** Either the height reads the stored seam as it lies (`Conic::along` without the crossing into the stated plane, and the seam's own `w × u` for `v`), or the belly is formed on the stated conic (the frame squared at `f64`, `RigidMotion::squared_about`, before the exact expansions). Every reader then pairs extremes of one curve. The first changes what "the conic" is for every height reader; the second gives up the belly's exactness about the stored numbers.

**Done when** a decision reads its extremes from one model with the belly's digits where they are owed, the three G readings and the three ladder circles answer, and the far-roots probe holds.
