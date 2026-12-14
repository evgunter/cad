---
id: the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam
kind: issue
title: The loft door builds bodies with a mixed dihedral along a ruled seam, which tier 3 refuses
status: open
opened: 2026-12-14
priority: P1
cost: M
---


Filed by EMBEDSMOOTH from the row that reads a spline face's wedge
off its jet (`work/embedsmooth/tier-3-reads-a-spline-faces-wedge-from-its-jet.md`).
Once tier 3 reads an edge beside a `Nurbs` wall at the wall's
parametric jet, a ruled loft edge whose dihedral turns convex → flat →
concave along its length refuses at rest as
`ValidationError::MixedDihedral` (`crates/topo/src/validate.rs:1397`),
D1's mixed-edge refusal. The by-kind exemption used to hide these
edges. The loft door still builds the bodies, so `loft_body` reports
them as `LoftError::NotFinished` carrying only `MixedDihedral` findings.

**Witnesses.** Each one probes the sign of `(n₊ × n₋)·τ̂` along the
seam, and that sign genuinely changes:

- `crates/sweep/tests/pinned_corners_at_the_loft_door.rs:398`
  `a_tilted_d_whose_arc_rows_step_back_builds_unless_its_wall_turns_through_its_cap`:
  bottom arc edge, +1.0 → −0.17.
- `crates/sweep/tests/pinned_corners_at_the_loft_door.rs:445`
  `a_tight_bend_tube_sweeps_from_any_start_unless_a_ruled_crease_turns`:
  the middle section's ruled creases, −0.54 → 0 → +0.54. A
  piecewise-ruled kink is convex on the outside of the bend and concave
  on the inside.
- `crates/sweep/tests/pinned_corners_at_the_loft_door.rs:634`
  `a_tilted_circle_elbow_just_clear_of_its_tangent_builds_unless_its_wall_turns`,
  and `:732` `an_elbow_reads_alike_from_every_spelling`: the rim arc,
  +0.41 → −0.27 → +0.81, where the axis passes close to the circle.
- `crates/sweep/tests/degree1_loft_slabs.rs:650`
  `an_arc_refined_at_non_uniform_breaks_lofts_at_degree_two_with_mixed_seams`:
  seams between sub-walls, +0.71 → −0.17 → +0.50.
- `crates/sweep/tests/self_intersection_proves_injectivity.rs:544`
  the carvetail loft, whose joint turns +170° in one section and −170°
  in the other. It is built to fold, and is asked on fixture facts.

The helper `refused_mixed`
(`crates/sweep/tests/pinned_corners_at_the_loft_door.rs:55`) pins the
current state: the build goes through, and then validation refuses it.

**What this row does.** The loft door refuses these bodies itself,
before the build, with a reason of its own that names the section pair
and the seam whose dihedral changes sign. Today the user gets tier 3's
edge finding on a body they never see. Once the door refuses, the
witnesses above re-pin to that refusal. The carvetail keeps its
fixture-facts route, because it is a deliberately folded construction.
