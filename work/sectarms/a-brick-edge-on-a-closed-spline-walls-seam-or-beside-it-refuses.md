---
id: a-brick-edge-on-a-closed-spline-walls-seam-or-beside-it-refuses
kind: issue
title: A pocket in the side of a closed spline barrel refuses three ways as its brick's edge stands on the wall's seam, beside it or a little off
status: closed
opened: 2026-12-24
priority: P0
cost: M
closed: 2026-12-30
---


The solid is a straight barrel of one closed spline wall, radius about 1,
z = 0 to 1 (`topo::test_support::barrel_solid(&straight_barrel(), (0.2,
0.7))`), whose seam is the generator through (1, 0). The tool is a brick
that makes a pocket in its side: x 0.7 to 3, y from `y0` to 0.3, z 0.3 to
0.7. On main 1ac9d0096e, alike at ε 1e-6 and 1e-9, and at 1.37e-12 for the
first two:

| `y0` | `subtract` | `intersect` |
|---|---|---|
| 0 | `SplineCrossingUnsettled { operand: B, face_of: A, why: Floor }` | the same |
| -0.01 | `Join(BooleanJoin(UnpairedLooseEnds { count: 4 }))` | the same |
| 0.02 | `Escalated { decision: LeverArm(Seam), margin: Invalid }`, predicate `WedgeRead::Arm` | builds, tier 3 |

At `y0 = 0` two of the brick's straight edges pierce the wall on its seam.
At -0.01 the brick's lower face crosses the wall beside the seam and the
pocket runs over it. At 0.02 the pocket is clear of the seam, and only the
subtraction refuses.

These are not the crossing of a spline **edge** at its own knot, which
builds since PR 10365: the edge here is a line and the wall the spline.

**They are three causes.** The barrel is the same every 22.5°, so the brick
turned by that much stands on an ordinary knot instead of the seam. Turned,
all three poses answer alike: `intersect` builds and `subtract` refuses
`LeverArm(Seam)`. So that refusal, the third row's, is the pocket's at any
place on the wall: `subtract` keeps both of the wall's faces, and the edge
between them, a generator of the one wall, is read again
(`an-edge-between-two-faces-of-one-spline-wall-refuses-when-an-op-re-reads-it`).
The first two rows are the seam's.

**`y0 = 0`** meets these stops in turn:

1. the crossing: the state walk ended at the seam. It now reads across it
   (`crates/geom-brep/src/curve_face/spline_face.rs`, `Cover`);
2. the crossing's place in the face's trim, whose window was clipped at the
   seam. `Trim::windows` no longer clips it;
3. the wall's normal there. `chart_normal_at` called every closed seam a
   crease, and now reads whether the wall turns there;
4. the brick's lower face cuts the wall along its seam, and the section's
   boundary pass reports the one line twice, along the chart's low side and
   along its high side. On a wall closed there the listing holds it once,
   ending on the chart's other two sides (`on_the_wall`,
   `crates/geom-brep/src/pair_section/spline_implicit.rs`).

`intersect` builds since. `subtract` refuses `LeverArm(Seam)` as the third
row does.

**`y0 = -0.01`** has no crossing on the seam; its section runs over it. The
march works on the chart's rectangle, so it ends one arc at the seam and
starts another at the opposite side, inside the face. No edge of either solid
is there, so no site is, and the two arcs' germs name two components and are
left loose. A brick from y = -0.13 to 0 refuses alike, and so does a plane
across the axis, whose loop comes back as one arc with both ends at the seam.

Built since: where a section crosses the seam inside both faces the listing
joins the two arc ends (`SectionJoint`), and the Boolean mints a vertex there
(`mint_joints`, `crates/topo/src/boolean/node.rs`). The pocket's brick, a
notch's and a leaning one's meet the wall in their closed forms
(`crates/sweep/tests/a_closed_spline_wall_cut_across_its_seam.rs`), and so do
their differences and unions.

**Perhaps the third row's cause again (SPLINEWALL, 2026-12-26).** Measured on `splinewall/ovoid-probe` (`8ad512f803`, not for merge), release, ε 1e-9, bodies about 1 m tall: a
spheroid stored as a net, less a square post up its axis, refuses the same
`LeverArm(Seam)` at `WedgeRead::Arm`, as a quarter turn and in four walls. Not
traced.

## Read 2026-12-26 (nothing run)

Where does the third row's `LeverArm(Seam)` with an invalid margin come from?
Likely from the must-carry rule asked of a spline pair, not from any length.

- `describe_edges` (`crates/topo/src/boolean/ops.rs`) reads an edge's two faces
  by `seam_reading`, which reads a spline by its chart. Where they are smooth
  it goes on to `must_carry_reading` whatever the kinds.
- `must_carry_over_edge` (`crates/geom-brep/src/dihedral.rs`) reads both faces
  as `FaceJet::Implicit`. A spline has no implicit form (`implicit.rs` answers
  poison), and the doc of `must_carry_reads` says that the rule then "answers
  in band at its first station whatever the geometry".
- `must_carry_reads` is the test for that, and this call does not ask it.
- So any edge on that worklist between two spline faces that meet smoothly
  should refuse so: a piece of the closed wall's own seam, or a net's quarter
  walls, as the spheroid above. Which edge is on the list at 0.02, and why the
  pocket's subtraction alone puts it there, is not traced.
- Next step: a run that names the edge. The first two rows of the table do not
  come from this place.

## Closed 2026-12-30: the three poses build

Run on main with PR 12285: `y0` 0, −0.01 and 0.02, each as it stands and turned
by 22.5° about the axis, on the straight and the bulged barrel, under
`subtract`, `intersect` and `union`, at ε 1e-9 and 1.37e-12. All 72 build. Each
holds the volume of an integral over chords made apart from the kernel, meshes
closed to 0.02, and is the same body after a rigid move. The slowest took under
95 s in release.

What cured each row: the second-to-fourth stops of `y0 = 0` as listed above;
the joints of a section at the seam for −0.01; and
`an-edge-between-two-faces-of-one-spline-wall-refuses-when-an-op-re-reads-it`
for 0.02.
