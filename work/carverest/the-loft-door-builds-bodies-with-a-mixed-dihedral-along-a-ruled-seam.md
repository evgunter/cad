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
- `crates/sweep/tests/degree1_loft_slabs.rs`
  `an_arc_refined_at_non_uniform_breaks_lofts_at_degree_two_with_mixed_seams`:
  seams between sub-walls of one smooth arc. These are G1 at every
  section row and crease up to about 4.7° between rows, a defect of the
  loft's construction rather than of the input
  (`work/lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections.md`),
  so this witness leaves the row once that is fixed.
- `crates/sweep/tests/self_intersection_proves_injectivity.rs:544`
  the carvetail loft, whose joint turns +170° in one section and −170°
  in the other. It is built to fold, and is asked on fixture facts.

The helper `refused_mixed`
(`crates/sweep/tests/pinned_corners_at_the_loft_door.rs:55`) pins the
current state: the build goes through, and then validation refuses it.

**Open: what the door does with such a seam.** Two remedies, and the
choice between them is a design fork, to be weighed (one Opus and one
Fable designer, `docs/prompts/designer.md`) and put to Ev before either
is built:

- **The door refuses.** The loft door refuses the body before the
  build, with a reason of its own that names the section pair and the
  seam whose dihedral changes sign, and the witnesses re-pin to that
  refusal. The user then cannot loft these shapes at all.
- **The seam splits at its sign change.** The door splits the ruled
  seam's edge at each point where the dihedral's sign changes, so each
  piece is a convex or a concave crease (or smooth), and the body
  builds. That needs the sign change located to the band on a spline
  wall, which is the bound over a span that
  `work/embedsmooth/a-spline-faces-smooth-edge-walk-carries-no-drift-bound.md`
  owes, and it raises what the tangent point between the pieces is.

Either way the carvetail keeps its fixture-facts route, because it is a
deliberately folded construction.
