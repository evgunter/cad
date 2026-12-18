---
id: the-one-chart-reading-is-never-asked-of-the-lune-witnesses-whose-sphere-axis-is-no-point
kind: issue
title: "The one-chart reading is never asked of the lune witnesses: their sphere's lifted axis is no point enclosure, so one_sphere_value reads one sphere as two"
status: open
opened: 2026-12-16
priority: P1
cost: M
refs: [two-lunes-of-one-balls-sphere-sharing-meridians-and-a-pole-spend-the-pair-budget, a-column-beside-a-shared-meridian-near-a-pole-is-placed-only-by-the-point-door, props-sites-read-equal-certified-brackets-as-one-stored-datum, carrier-coincidence-is-decided-by-seven-readings]
---


## Finding

Filed by EMBEDWALK `lune-column` (2026-12-16). Its witnesses are `1v3`/`2v1`
of `lunes_poled` (`crates/sweep/tests/lune_meridian_probe.rs`, from
59ea8102c4). On main and on `embedgate/gate-main`, `clearance::one_sphere`
(`crates/topo/src/clearance.rs:3462`) returns at
`one_sphere_value` (`:3498`) before any frontier or column is read.

`one_sphere_value` asks `chart_region::surface_bits_equal`
(`crates/topo/src/chart_region.rs:2667`). That function reads every
scalar through `exact_pair` (`:2655`), which requires a point bracket.
The two faces' lifted carriers print identically, but the axis is not a
point: y ∈ [6.123233995736765e-17, 6.123233995736767e-17] and
z ∈ [0.9999999999999999, 1.0000000000000002] (diag run 49909489275, on
the gate merge). So the pair is read as two spheres.

The point requirement entered with PR 9355's review fix pass
(a2b3c29250). The 2026-12-14 measurement that reached the reading
(union `Uncertified{Departure}`, 18,033 splits) predates it. All three
runs below give `union` and `unit − off` as `Budget(Pairs)` on `1v3`/`2v1`
(65,526 splits), the same as main before 9355:

- run 49912226761, at 9355's merge;
- run 49907173476, on main;
- run 49907150447, on main + `lune-column`.

## Measurement (not a fix)

A probe reads the two carriers as one sphere where every datum is
certified and the two brackets are equal end for end, with no point
required. This is the shape
`spiricarm/props-sites-read-equal-certified-brackets-as-one-stored-datum`
calls unsound in general (`Interval::same_enclosure`: bracket identity
is "never a coincidence decision"). Results, `slow=true`:

- On main alone: `union` and `unit − off` refuse
  `Uncertified{Edge(3v1), Departure}` (run 49912727311).
- On main + `lune-column`: both are `Embedded`, with 2,124 and 482
  splits (run 49918944042).

## Owed (a design fork, not settled by either row)

How two faces of one stored sphere are certified as one sphere, given
that their lifted data are rounded brackets. Candidates:

- an identity of the stored carrier (a key, or `GeomSource`) rather
  than of values;
- reading the stored `f64` data before the lift;
- or arguing that equal certified brackets suffice here, because the
  reading reads one chart of whichever true sphere the bracket holds.

`honeone/carrier-coincidence-is-decided-by-seven-readings` is the class.
Until this is settled, the lune witnesses never reach `SphereChain`.

Under the same relaxation, on the gate (run 49921129737), the two
`the_door_reads_seam_regions_as_tier_3_does` blockers go green. The
three `seam_siblings_flipped_together` blockers still refuse
`Budget(Pairs)` on `4v3`/`5v3`.

Their pair does reach the reading (diag run 49927763777): it refuses at
depth 60, at the north pole, in two cells that meet at
`u = 3.0995999`. Both carriers are one sphere, and both frontiers and
chains exist, yet the reading declines. Which step declines is not
traced.
