---
id: one-home-for-the-clearance-witness-verifier
kind: issue
title: One home for the clearance witness verifier: the closest-station search by upper end is copied in shell.rs, editor-core and three tests
status: open
opened: 2026-11-01
priority: P3
cost: E
---


## Finding

Found by SHELL-4's review (PR #6183).

The verifier a clearance sweep's caller hands `Sweep::run` /
`ClearanceLane::sweep` has the same core everywhere:
1. take `Candidate::on_face_stations`;
2. evaluate every station pair on the two stored charts;
3. keep the closest pair (by upper end or by `f64` distance);
4. decide it at the bound's own funnel site (`ClearanceBound::predicate`,
   strict zero for `StrictlyPositive`).

That core has no home in `topo::clearance`. It is written out in five
places:
- `crates/topo/src/shell.rs` `cavity_embedded`'s closure (closest pair
  by upper end, on the charts lifted to `Interval`); no longer a copy:
  it calls `topo::clearance::embedded` (2026-12-11, below);
- `crates/editor-core/src/clearance.rs` `verify_witness` (closest by
  `f64` distance on an `f64` rebuild);
- `crates/sweep/tests/self_intersection_proves_injectivity.rs` `verify`;
- `crates/topo/tests/a_seamless_pipe_cut_by_an_oblique_plane_measures.rs`;
- `crates/sweep/tests/clearance_reads_an_iso_bounded_wall.rs`.

## What would close it

One door in `topo::clearance` that takes the two charts (or a lift),
the stations and the bound, and answers the witness or the reason it
could not confirm one. Every caller above becomes a call to it. The
editor-core verifier keeps its own `f64` rebuild of the leaf and hands
the door the rebuilt charts.

## Update (2026-11-02, DOORS' `a-clearance-assertion-is-decided-by-the-sweep`)

Step 4 has one home now: `topo::clearance::Ask::confirms` decides a
found pair against the question its candidate was offered for (below a
lower bound, strict or not, or within an upper one), and `shell.rs`'s
cavity gate and editor-core's `clearance::closest_pair` (the assertion's
verifier and `verify_witness`'s core) call it. Steps 1–3 (stations,
evaluation on the charts, the closest pair) are still spelled per
caller, and the three test verifiers still decide by hand.

- 2026-11-02 — moved from CLEARTAIL to CLEAR when CLEARTAIL merged back into CLEAR (the budget rule now counts P0/P1 only); id and body unchanged.

## The copies now differ (2026-12-11, EMBEDWALK, `embedwalk/loft-crosses`)

The verdict door's verifier (`topo::clearance::embedded`) now passes
over a station pair of one face that is one place of its wall within the
band (`Enclosure::one_place`; since PR 10576 of a trimmed face too), so two stations of one
short ruling are not confirmed as a crossing
(`work/embedwalk/a-loft-wall-pinched-to-a-few-hundred-eps-reads-crosses-against-itself-within-the-band.md`).
Of the five places the Finding lists, `shell.rs` is no longer a copy:
`cavity_embedded` now asks `embedded` itself (`crates/topo/src/shell.rs`,
`cavity_embedded`), so it carries the guard. The other four do not.
`crates/editor-core/src/clearance.rs` `closest_pair` confirms the
closest station pair of a strict same-body question as before, so the
editor's clearance door can still read `Violated` on the pinched loft
elbow where the verdict door refuses; not measured there. The three
test verifiers (`self_intersection_proves_injectivity.rs`,
`a_seamless_pipe_cut_by_an_oblique_plane_measures.rs`,
`clearance_reads_an_iso_bounded_wall.rs`) are test harnesses, not a
door, and are left as they were. `joins` is private to `topo::clearance`; a
shared door would carry it to every caller.
