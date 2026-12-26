---
id: tier-3-refuses-a-major-1300-torus-tube-at-1e-12-that-the-measurement-converges-on
kind: issue
title: at 1e-12 tier 3 refuses the major-1300 torus tubes, hollow and solid (VolumeUncomputable, an escalated sign read), that the measurement door converges on, so the typed door cannot measure them
status: open
opened: 2026-10-23
priority: P2
cost: M
---


Found by F2 (the test-site migration onto the typed door), at
`CAD_TOLERANCE_EPS=1e-12`.

## Measured

`crates/sweep/tests/verbs_tubewall_r1_probes.rs`'s `closed_forms_at_varied_geometry`
and `the_bore_differences_out_against_the_solid_door` measure the torus
tubes of their `CASES` (`:57`), hollow and solid.

- At 1e-12, `AtRestBody::validate` refuses exactly the case of major
  radius 1300 (outer 2.5, wall 0.001):
  - the hollow tube, windowed and full;
  - its solid tube (the bore row builds solid tubes for the windowed cases only).
- The error is `VolumeUncomputable { source: Face { face: FaceKey(3v…),
  source: Escalated { cause: Indeterminate { margin: Enclosure { lo: 0.0,
  hi: 2.256e-11 } …, predicate: "props_chart_loop_whole" } } } }`. Check
  7's sign read on one face escalates. The solid tube refuses as well, so
  the cause is the scale, not the thin wall.
- The raw walk over the same bodies converges.
- At 1e-9 and 1e-6 every case finishes. Both rows pass on main, where
  they measured unvalidated, and match their closed forms to 1e-9.

So at 1e-12 these bodies are admitted by the measurement and refused by the
gate in front of it. Since Ev's decision on PR 4822, the typed door reads
only finished bodies, so a caller cannot measure these tubes at 1e-12.

The two rows (three sites) read the raw door where the gate refuses and the typed door
otherwise, with a reason that names this row.

## What closes it

One of:
- check 7's sign read decides where the reporting walk converges;
- the gate says why it cannot, typed;
- the reporting door is shown to be wrong to converge here.

Then the three sites go back to the typed door at every ε.

## Evidence added by BOXFINISH (2026-11-14, main `b363f5fa`)

- **The major-1300 tube no longer reaches tier 3.** `sweep::revolve`
  refuses it `OutsideSessionBox` (margin −302.5), hollow and solid, and
  `verbs_tubewall_r1_probes.rs`'s `CASES` no longer holds it, so the
  arms that name this row are unreachable.
- **With the session box bypassed locally,** today's refusal is
  `props_rim_span_winding` (`[0, 1.1524e-12]`), not
  `props_chart_loop_whole`: `a-whole-turn-rims-headroom-is-read-through-a-one-ulp-tau`
  beside this row.
- **An in-box witness for `props_chart_loop_whole`:** a tube about the
  axis (1,1,1)/√3, outer 2.5, wall 0.001, refuses from major about 300 m
  at ε = 1e-12 (`[0, 2.63e-12]` at 300, `[0, 1.71e-11]` at 1100).
  Measurements and the row that carries the fix:
  `work/boxfinish/cylinder-and-torus-edge-misses-are-read-back-about-the-axis.md`.
- **After the edge-turns unit** (branch `boxfinish/edge-turns`) the
  unreachable major-1300 arms are gone from `verbs_tubewall_r1_probes.rs`,
  and the in-box tube builds through major 750 at ε = 1e-12; from about
  800 m it refuses on the whole-turn parallels' carried misses:
  `work/nearpoint/a-carried-arcs-miss-is-charged-its-ends-enclosure-width-at-the-interval-scalar.md`.

## Evidence added by BOXFINISH (2026-12-05, main `533ea02208`)

**A ring torus finished at home is refused once turned, at ε = 1e-12.**
The torus of major 450, minor 400 (`sweep::test_support::try_revolved_about_y_at`,
profile `[(450, −400) bulge 1, (450, 400) bulge 1]`, `Revolution::Full`)
finishes at home. Turned 1.2992118052213777 rad about
(−0.6819546443669604, −0.6197745770461575, 0.3883520782403376) through
the origin (`topo::transform_rigid`), `topo::validate_geometric` refuses
it with `VolumeUncomputable { face: 3v1, Escalated { margin: [0, 9.60e-12],
band {1e-12, 1e-11}, predicate: "props_chart_loop_whole" } }`.

- **The reading** is `closed_loop_turns`' interval lane
  (`crates/geom-brep/src/props/closure.rs`), in the tube coordinate.
  The two half-meridian circles (lever 400 m) charge `lever·|miss|`.
  Their miss is read back against their ends' enclosures.
  - **At home** each miss is ±2.3e-15 rad, so the two sum to 1.86e-12.
    That is 62% of the slack of 3ε = 3e-12, so the read passes.
  - **Turned** each miss is ±1.7e-14 rad, 7 times wider, so the two sum
    to 1.37e-11, past the slack.
  - The `f64` lane reads 1.6e-14 at home and about 2e-13 turned, and
    passes both times.
- **What widens it.** At home the meridians lie in the xy plane with
  the axis, so their `z` terms are exact zeros. Turned, every
  coordinate of each end's offset from the centre carries rounding at
  about 650 m.
- **Why it is the ε floor.** The reading is not exact at home either:
  the width is the ends' own enclosure, and the turn only multiplies it
  past `VERTEX_SLACK·ε`. This is the meridian twin of
  `work/nearpoint/a-carried-arcs-miss-is-charged-its-ends-enclosure-width-at-the-interval-scalar.md`,
  which covers the rim and parallel arcs.
- **Its class** in r2's differential (14 revolved profiles, 4 revolutions
  each, 14 random turns, each taken turned and turned-and-shifted by up
  to 250 m along each axis). At 1e-12 only 154 of the 756 bodies finish
  at home. Of those, about 50 placements of four ring tori refuse this
  way: R 450 r 400, R 300 r 250 (oblique seams), the fat torus R 350
  r 300, and the spool. At 1e-9 and 1e-6 none do.

## Read 2026-12-26 (nothing run)

- The reading named in the 2026-12-05 evidence still stands: `closed_loop_turns` (`props/closure.rs`) sums `lever * miss.abs()` over a loop's edges and decides the excess over the slack as `ChartLoopRead::LoopWhole`.
- That function is the generic one run at the interval scalar. The separate `interval_loop_turns` in the same file reads each edge's own chart ends and, by its neighbour's doc, asks no such question, so it is not the lane that refuses.
- The titled case is recorded above as unreachable, so what is left of this row is the turned meridian case. Its twin for rims and parallels (`work/nearpoint/`, named above) is P3 and this row is P2.
