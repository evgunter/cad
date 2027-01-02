---
id: the-uncut-shell-witness-reads-no-curved-face-interior
kind: issue
title: The uncut-shell witness reads no curved face's interior, so a shell whose vertices and edges all lie on the other boundary and whose other faces are curved refuses ShellWitnessExhausted
status: closed
opened: 2026-10-01
closed: 2026-12-28
priority: P1
cost: M
---



## What

`crates/topo/src/boolean/shell_witness.rs`, tier 3: `face_plane`
answers `KindUnsupported` for a curved face, and the tier passes over
it. Suppose every vertex and edge midpoint of a shell lies on the other
operand's boundary, and every face of it that is off that boundary is
curved. The shell then refuses `ShellWitnessExhausted`, although a
point inside one of those curved faces would decide it. The refusal is
honest: its prose names the flat-face limit.

## Measured

No fixture reaches it yet. The PR 3655 review tried tangent-cylinder
configurations aimed at this shape. Each refused earlier, at
`CurvedPierceUnsupported`, before the witness ran. A flush-capped
cylinder inside a block (`crates/sweep/tests/contained_flush_cylinder.rs`)
does not reach it, because its straight seam edges decide at tier 2.

## What a fix would be

A certified interior point for the curved kinds that
`curved_face_containment` already places. For example, a chart-space
candidate inside the face's trim, evaluated on the surface and accepted
only when that door answers `In`.

## Both callers (CLEAVE `cleave/ladders`)

Section-loop role resolution (`boolean/join.rs`
`resolve_roles_geometric`) now reads the same ladder (`complex_side`)
over each loop's region faces. A curved region face is passed over
there too. A loop whose regions are all curved, with every vertex and
edge midpoint on the other boundary, reads undecided, and the other
loop decides. If neither loop decides, the join refuses
`Join(SectionLoopUndecided)` (`join.rs` `loop_roles`). The rows above
under "Evidence" reach that refusal.

## Under the `On` verdict (FUSE, branch `fuse/on-verdict`)

The uncut-shell caller no longer ends at `ShellWitnessExhausted` when
every witness read `OnBoundary` with none in band: it then asks the
`On` question (`shell_witness::on_verdict`). This row's shape reaches
it, and where the off-boundary curved face has no settled coincidence
pair it refuses `CoincidentShell { orientation: Unpaired { face } }`
instead. Still a refusal, still unreached by a
fixture; the fix above is unchanged. The join caller is untouched.

## Evidence (2026-10-03, `reach/arc-from-pairing`): the role read reaches it

The join's arc now comes from the germs, so three poses whose section
lies along a revolved ball's seam edges — the seam great circle in a
plane face of the other operand — get past the join's chords and stop at
the role read, `Join(SectionLoopUndecided)`: both section loops' region
faces are the ball's two hemispheres, and every witness the probe holds
for them lies on the plane face (measured on the pip: `Tally {
on_boundary: 4, in_band: 0 }` for each loop).

- the cube against the `y`-poled ball(0.3) at `(0.5, 0.5, 1)`, every op
  (`crates/sweep/tests/tilted_sphere_pair.rs`,
  `a_pip_with_its_seam_in_the_cubes_top_stops_at_the_role_read`;
  `germ_coplanar_conic.rs`, the y-poled pip);
- the slab `[−2, 2]² × [0, 1]` less the unit ball at the origin
  (`m5_pr9c_sphere_doors.rs`,
  `the_die_pips_shape_stops_typed_at_its_section_roles`);
- the cylinder of `review_ring_clearance_r1_probes.rs`
  `r1_diag_cylinder_pierces` against a `y`-poled ball(0.16) on its top
  cap (recorded, not asserted, there).

## Evidence (2026-10-07, TANG `tang/sphere-ring-island-winding`): a well under a ball

The slab `[0, 4]² × [0, 1]` with a well `[0.1, 0.4] × [1.8, 2.2] ×
[0.5, 1]` cut into it, against the `y`-poled ball(0.5) at
`(0.3, 2, 1.2)`: the slab's top edge pierces the ball's face, and the
well's walls cut it in a ring inside that island, which the sphere
ring re-homing moves in. Every op in both member orders then stops at
the role read, `Join(SectionLoopUndecided)`: the section loop about the
well flanks only patches of the sphere, every vertex and edge of which
lies on the slab (`crates/sweep/tests/a_ring_on_a_sphere_face.rs`,
`a_ring_inside_a_sphere_island_moves_and_stops_at_the_role_read`). A
through hole stops the same way.

## The planar cousin is closed (JOIN, `join/annular-tube-roles`)

A planar region face whose vertex chords all leave it, or that has one
vertex, now offers a witness: rung 3 also runs a line inward from each
edge's midpoint and proposes its midpoint to the first carrier it
meets (`stands.rs` `across_edges`). The same move, taken in a curved
face's chart and evaluated on its surface, is one shape the curved fix
above could take.

The declared plug flush in a bore reached this row's shell refusal
for planar faces: on main it refused `CoincidentShell` (`Unpaired` on
a one-vertex cap, or `Mixed`), and it now decides
(`crates/sweep/tests/an_annular_tube_through_a_plate.rs`
`a_plug_flush_in_a_bore_is_sided_by_its_caps`).

## Slate triage (2026-10-26, CLEAVE)

- Moved to HONESPLIT (`work/honesplit/`) by `git mv`, id and body unchanged: whose charter is split and carve bookkeeping, unproven walks and the reads nothing reaches. No fixture reaches it. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

## Evidence (2026-11-01, CLEAVE PR 6177): a wall piece with every edge on the other boundary

Once the join closes a one-segment cylinder's loop at a vertex of a
planar face's boundary (`boolean/join.rs` `closes_at_its_site`), two
poses reach `SectionLoopUndecided` that `main` refused earlier as
`SingleSiteSectionLoop`:

- `a_closed_conic_in_the_partners_face.rs` `a_boss_over_a_hole_by_pose`,
  the aligned one-segment row: the boss `r = 0.3`, `z ∈ [0, 1]`, beside
  the plate `[−1, 1]² × [0, 0.5]` holed by `r = 0.1` about `(0.2, 0)`,
  tangent inside the boss's rim, vertices at azimuth 0. Every op in both
  orders, at the default ε, `1e-6` and `1e-12`; pinned there as a red
  citing this row.
- The PR 5808 review probe's S10 (a cylinder tangent inside a wider one,
  the wider one's top at `z = 0.5`), one-segment, `B ∖ A`, `aaz = 0`.

In both the null face of the floor rim's section has two loops: one
whose region is the boss's floor, flush with the plate's floor (reads
the other boundary), and one whose region is the piece of the boss's
wall between the two floors. Every edge of that wall piece lies on the
plate's boundary: its rims in the plate's floor and top, its wrap edge
along the hole's wall, tangent to it. So the ladder reads it nowhere,
and `seam_germ_side` reads nothing at a seam on a curve. S10's two-arc
form builds: its wall has a ruling at azimuth π inside the wider
cylinder's material, which reads (the aligned row's two-arc form
refuses `UnpairedLooseEnds` first). A reading at a curved seam (the region's direction off
the conic chord against the holding face's normal) would decide both
poses without an interior point.

(Superseded, 2026-11-01: `seam_germ_side` now reads a seam on a curve,
and the aligned one-segment pose's unions build. See the SPLITDOOR note
below.)

## The role read's seam fallback reads curved chords (2026-11-01, SPLITDOOR)

PR 6221 (`splitdoor/wrap-tip-boolean`) extends `boolean/join.rs`
`seam_germ_side`, the role read's fallback where neither section loop's
witnesses decide. Before, it read only a line chord on a planar region.
Now it reads every chord at first order, by one rule:
- the chord's carrier point and tangent at its mid-parameter, oriented
  along the mate;
- the region's outward normal there.

The region leaves the chord along `n_r × t`. That is signed against the
holding face's outward normal (`germ_side`) and levered by the chord's
extent along its carrier, so a closed chord reads as any other. A
graze (the region tangent to the face along the chord) or a flush
region reads Zero and nothing, so the loop stays undecided and
`loop_roles` refuses as before (`germ_side_rows`).

**The rows that hold the read.** Each is at its closed form, with tiers
3 and 3′ and a `point_in_solid` lattice against the analytic region,
and each builds wrong with the read's tangent flipped:
- the slab well's ring in a sphere island, all six ops, at the PR's
  pose and four more: wide in `y`, narrow, a lower ball, `x`-poled
  (`a_ring_on_a_sphere_face::a_ring_inside_a_sphere_island_moves_and_builds`,
  `…::the_well_at_other_poses_builds_at_the_seam`);
- the die pip's slab standing above the unit ball, `z ∈ [0, 1.3]`, its
  seam great circle in the bottom face, every op
  (`m5_pr9c_sphere_doors::the_die_slab_above_the_ball_builds_at_its_closed_form`);
- the unit ball whose one wrap edge runs pole to pole, cut by a
  half-space or quarter holding the wrap edge
  (`a_wrap_tip_reads_its_full_turn_in_the_boolean`).

**What the role read no longer blocks, without guarding the read.** The
y-poled pip on the cube's top builds every op
(`tilted_sphere_pair::a_pip_with_its_seam_in_the_cubes_top_builds_at_its_closed_form`,
`germ_coplanar_conic`'s row), but it builds right with the tangent
flipped too.

**What it still does not read:**
- **The shell witness's caller** (`shell_witness`), whose
  `ShellWitnessExhausted` / `CoincidentShell` arm is unchanged.
- **A chord whose region grazes the face.** Its side is the second
  order's.
- **A chord whose midpoint no one face holds strictly inside.**

**Measured elsewhere.** PR 9c's die pips (`m5_pr9c_sphere_doors`, the
slab less the unit ball) now pass the role read. They stop later and
typed, at the crossings path's interior-loop guard
(`CurvedPairUnsupported` at `InteriorLoopGuard`, pinned as
`the_die_pips_shape_stops_typed_at_its_tangent_top`). The slab of height
0.7, which cuts the sphere in a circle inside its top face, refuses the
same way. So the cause is the interior-loop class
(`work/germ/interior-loop-cut-in.md`), not the tangency.

**Measured against CLEAVE's evidence above.** The reading CLEAVE
proposed decides the aligned one-segment pose of
`a_closed_conic_in_the_partners_face.rs` `a_boss_over_a_hole_by_pose`
once a closed chord reads, levered by its length rather than its ends'
distance, which is nought. Its rims in the plate's floor and top are
closed. On the merge of main, at ε 1e-9, 1e-6 and 1e-12:
- both unions build at their closed form, `SOUND`;
- both intersections refuse `MixedSeam`, typed;
- both differences refuse `EdgeUndescribed`, typed, past the join.

The row is re-pinned so. The two-arc form still refuses at the join
(`UnpairedLooseEnds`). The PR 5808 review probe's S10 is not re-run
here.

This row's status and priority are left to HONESPLIT.

Moved from HONESPLIT to CLEAVETAIL on 2026-11-20, by `git mv`, when HONESPLIT merged into CLEAVETAIL: HONESPLIT held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CLEAVETAIL carries.

## The shell witness's caller reads beside edges (2026-12-27, BOXFINISH)

A shell none of whose witnesses is off the other boundary is now asked
beside its faces' edges, curved faces with the flat ones
(`shell_witness::beside_edges`, `join::beside_line`), as `seam_germ_side`
reads a chord for the join's caller. So a curved face that leaves the
boundary at an angle gives its shell a side. What is left of this row at
that caller is a face that leaves it tangent, which has a row and a document
of its own
(`work/nearcopy/a-shell-that-leaves-the-other-boundary-tangent-to-it-refuses-coincident-shell.md`),
and a spline face, whose normal no point of its edge gives.

## Closed 2026-12-28: a fourth rung reads a point inside a spline face

`crates/topo/src/stands.rs` (`spline_offer`), asked last by both callers: the
first point of the face's chart grid that its trim holds. Mid-operation a
face's new edges have no chart image yet, so the trim is then read on a copy
of the body with those images filled in.

A whole shell is asked after its lines (`beside_edges`), a section loop's
regions after the seam (`seam_germ_side`). There the point is not taken where
it puts both loops on one side: a point of a region's inside may lie past a
section loop that the join left uncut.

A trim or a probe that refuses is left unread and is not one of the witnesses
the reading counts, so the rung can only add a side.

What it answers that nothing did is a notched loft and its piece: their
difference and meet, and the sides their union reads
(`crates/sweep/tests/a_spline_face_shows_its_inside.rs`).

**Splines only.** A prototype offered a point of every curved kind, stepped
inward from the face's edges and moved onto its carrier. Over topo's library
tests and sweep's, at ε 1e-9, no such point named a side: every one that was
asked lay on the other body too (a cone, a cylinder or a sphere against its
copy). Those kinds give a normal at a point of an edge, so the lines and the
seam have read them by then. What that leaves is a face of such a kind that
leaves the other boundary tangent to it. No drawn body is known to reach that:
in the grooved plate of
`work/nearcopy/a-shell-that-leaves-the-other-boundary-tangent-to-it-refuses-coincident-shell.md`
the face off the boundary is a flat one that lies on it in part.
