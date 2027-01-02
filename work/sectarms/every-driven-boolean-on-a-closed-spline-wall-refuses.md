---
id: every-driven-boolean-on-a-closed-spline-wall-refuses
kind: issue
title: Most driven booleans on a closed spline wall refuse typed: tilted planes at the join, balls and steep planes at the pads, a crossing cylinder at a chart loop
status: open
opened: 2026-12-23
priority: P1
---

Filed by the lane that built the seam crossing of a wall's image
(`a-wall-image-does-not-cross-a-closed-side-in-the-cover`), which drove
these first, on main at `2a888799b`.

## What

Two closed spline walls of height 1, a rounded square barrel and a
sixteen-sided ring extruded straight, each capped by planes and cut into
two faces at `u` 0 and 0.5 (the seam on an edge), the barrel also at 0.05
and 0.95 (the seam inside a face). Each was cut by the partners below, by
`topo::subtract` at ε = 1e-6. No pose gave a wrong body, and none gave a
body. At 1e-9 and 1e-12 the refusals that came back were the same; two
poses (`tiltxy`, 1e-12, barrel) ran past 100 s.

| Partner | Refusal |
| --- | --- |
| a half space tilted 0.3 rad about x, y or an oblique axis | `Join(BooleanJoin(UnpairedLooseEnds { count: 2 }))` |
| a half space tilted 1.2 rad | `GermSectionUnbuilt`, `Carry(PadsMeet { stop: Work })`, pads about 3e-5 |
| a ball of radius 1.5, and one of radius 0.3 on the seam edge | `GermSectionUnbuilt`, `Carry(PadsMeet { stop: Work })`, pads about 1e-5 |
| a ball of radius 0.3 inside one face | `FallbackExtentUnsupported`: a closed loop interior to both faces (`work/germ/interior-loop-cut-in.md` is the kind) |
| a cylinder of radius 0.2 crossing the axis | `GermSectionUnbuilt`, `Carry(Unminted(ChartLoop))` |
| a half space through the seam | the seam inside a face: builds, both halves with half the volume (`a_half_space_through_the_seam_leaves_half`). The seam on an edge (cuts at 0 and 0.5): `ConicBend` at margin 0 |
| a half space 20ε off the seam | `Escalated`, `bool_spline_region_carrier`, margin 4.74e-6 |
| a half space across the axis, level | the section comes back with a branch of no length |

Two partners build under all three operations, since a wall's image crosses
its seam, a face past the seam has its volume, and an edge may span part of
its stored image: a cylinder of radius 0.3 parallel to the axis, and a half
space 1e-3 off the seam. They were driven on three walls (a sixteen-sided
barrel besides) at three pairs of cuts each at ε = 1e-6, 54 operations, and
their volumes agree with a second path
(`crates/sweep/tests/a_closed_spline_wall_cut_across_its_seam.rs` keeps two).
At 1e-12 a curved wall's pieces refuse their volume there for the number of
knot spans in a trim image, whether or not a seam is crossed; a straight
wall's build.

The rest of the table was driven again on those walls cut at 0.05 and 0.95:
the same refusals, on the seam's face or beside it.

**Which stage raises each**, read off the source by the refusal's name and
not by following each pose in it:

| Refusal | Raised in | Stage | Program |
| --- | --- | --- | --- |
| `UnpairedLooseEnds` | `crates/topo/src/boolean/join.rs` | the join, once the sections are made: their ends do not pair | SPLICE |
| `PadsMeet` | `crates/geom-brep/src/pair_section.rs` | the section of a face pair: two arcs' tubes are not told apart | SECTARMS |
| `Unminted(ChartLoop)` | `crates/geom-brep/src/pair_section.rs` | the section of a face pair: a component has no carrier | SECTARMS |
| `FallbackExtentUnsupported` | `crates/topo/src/boolean/ops.rs` | the extent scan before the narrow phase | GERM, by `interior-loop-cut-in` |
| `SplineCrossingUnsettled` | `crates/topo/src/boolean/reduce.rs` | an edge's crossing of a spline face | SPLICE |
| `bool_spline_region_carrier` | `crates/topo/src/spline_region.rs` | a crossing's place in a spline face's trim | SPLICE |

**Who brings such a wall in.** No verb makes one on main: `loft` writes a
one-segment section as four walls
(`one_segment_loop::a_lofted_one_segment_section_is_four_quarter_walls`),
a profile segment is a line or an arc, and `revolve` makes the analytic
kinds. What is left is a face described by its surface
(`FaceSurface::New`), which made every body here, and a STEP file.

Which of these are one cause is not known. The tilted planes are the
ordinary case: a plane cutting a tube across is a normal boolean on
normal geometry, and has to build.

## Done when

Each pose of the table builds with its volume against a second path, or
has a row of its own that says what stops it; the tilted half spaces
build.

## 2026-12-24: the plane split refuses across such a wall too

`topo::split` of the smooth barrel (its two faces cut at `u` 0 and 0.5) by a
level plane refuses `Reduce(WallSection { why: Unpaired })`
(`splitting::wall_runs`), where the boolean's level half space refuses
`UnpairedLooseEnds`: the section is listed as one open component whose two
ends meet at the seam, so the arc that arrives at the seam finds its site at
the component's start. Along the wall (y = 0.3) the split reduces, joins and
then refuses the halves' volume for a trim image read over a sub-range. A
loft reaches neither: it cuts its walls at every joint.

## 2026-12-26 — a level cut of a one-wall solid of revolution (SPLINEWALL)

Measured on `splinewall/ovoid-probe` (`8ad512f803`, not for merge), release, ε 1e-9, bodies about 1 m tall. A solid of revolution clear of its axis whose side is one closed wall,
C¹ across its seam, refuses every level cut: the split as
`WallSectionFault::Unpaired`, and the Boolean less a slab as
`SectionInvariant` ("a carried chord would cross its component's seat"). The
second reads as a defect and not a limit. The weights are not the cause: an
unweighted meridian refuses the split alike. In two walls or four the same
cuts build.

Traced: the section lists the ring as open, its two ends at one point. SPLINEWALL
has taken that as
`work/splinewall/a-section-ring-that-crosses-a-closed-walls-seam-is-read-as-open.md`,
and the level cut above of the smooth barrel is likely the same.

**One pose more, not in the table:** a brick taken out across the seam of such a
wall (one closed wall, unweighted, `splinewall/ovoid-probe` at `613f38050d`)
refuses `RingIslandUnread`. Clear of the seam the same brick builds.

## 2026-12-26: driven again on main at `9c4e2be5cbd`

Partners as above and more, by `topo::subtract`, on the bulged and the
straight sixteen-sided wall, at 1e-6, 1e-9 and 1.37e-12, and a rounded
square at the two larger ε. Each wall is parted on its own seam (`u` 0 and
0.5) and off it (0.05 and 0.95). The last cannot be made at 1.37e-12: the
test body's own edge is refused there (`StatedImage`), so that ε has walls
parted on the seam. Volumes are held to an independent integral over
chords; none is wrong. The three ε refuse alike but for the poses named.

**Builds:** a half space tilted 1.2 rad about y or an oblique axis; a ball
of radius 1.5; an upright half space at x = 0.6, and 1e-3 off the seam (the
bulged wall's does not mesh to 0.02: `CertificateExceeded`); a rod parallel
to the axis through the straight and the square wall.

| Partner | Refusal | Cause |
| --- | --- | --- |
| level; tilted 0.3 rad; a slab; a brick across the seam | `UnpairedLooseEnds` | the ring round the wall is listed open: `work/splinewall/a-section-ring-that-crosses-a-closed-walls-seam-is-read-as-open.md` |
| a brick or a rod into a face, a brick through the wall or at a cap's corner, a ball wholly inside the solid | `Escalated`, `LeverArm(Seam)`, `WedgeRead::Arm`, an invalid margin | the cut is made; then `describe_edges` re-describes a parting line that the cut left whole, and `must_carry_over_edge` has no reading of a spline (#10966) |
| a ball of radius 0.3 at the seam, a rod across it, a half space tilted 1.2 rad about x | `PadsMeet { stop: Work }` | a closed loop that crosses the seam is listed as two arcs with shared ends there, and `cells::apart` refines to part arcs that touch |
| a small ball inside one face | `FallbackExtentUnsupported` | `work/germ/interior-loop-cut-in.md` |
| an upright half space through the seam | `PadsMeet { stop: Work }`, pads about 3e-3 | the wall's two side rows are one line, listed twice |
| the same, 20ε off | `SplineRegionRead::Carrier`, `EntersRead::Enters` | not traced; near the band |

The second line's cause is cured where the wall is smooth across the parting
line: off the chart's seam by
`an-edge-between-two-faces-of-one-spline-wall-refuses-when-an-op-re-reads-it`,
and on it by `a-pocket-in-a-spline-wall-parted-on-its-own-seam-refuses`.

Where the operation leaves no whole parting line (`a ∩ b`, `b − a`), the
second line's poses build.

Single poses, each its own row: `a-ball-or-rod-centred-on-a-spline-walls-parting-line-refuses-its-sector-side`,
`a-steep-planes-section-of-a-closed-spline-wall-lists-a-branch-of-no-length`,
`a-steep-planes-section-of-a-closed-spline-wall-loses-a-branch`,
`a-tilted-planes-section-arc-is-in-band-on-a-straight-spline-wall-at-1e-9`,
`a-ball-at-a-square-spline-walls-seam-reads-no-bound-on-its-sector-side`, and
TESSLANE's `a-bulged-spline-wall-cut-beside-its-seam-exceeds-its-mesh-certificate`.

## 2026-12-26: a section over the seam is joined

The level half space and the half space tilted 0.3 rad about `x` or `y` no
longer stop at the join: the section's two ends on the seam are joined
(`SectionJoint`, `crates/geom-brep/README.md`, C3). On the straight barrel cut
at 0.2 and 0.7 both now refuse `LeverArm(Seam)`, for the stretch of the
wall's parting generator that every such result keeps
(`a-brick-edge-on-a-closed-spline-walls-seam-or-beside-it-refuses`,
its third row). The rows are `a_level_cut_goes_once_round_the_wall` and
`a_tilted_cut_goes_once_round_the_wall`
(`crates/sweep/tests/a_closed_spline_wall_cut_across_its_seam.rs`).

A ball of radius about 0.3 on the seam refuses
`CurvedPairUnsupported { site: InteriorLoopGuard }` at 1e-9, no longer
`PadsMeet`: its two arcs meet at their joints. That guard is
`work/germ/interior-loop-cut-in.md`'s.

## 2026-12-26 — a cut that goes once round the wall builds (SPLINEWALL)

A plane clear of the wall's rims, level or tilted, cuts such a solid by the
split and by every Boolean, and a slab does, on a wall of one face or of two,
bulging or straight, weighted or not
(`crates/sweep/tests/a_closed_spline_wall_cut_round.rs`): the section is
closed where it is made (`BranchEnd::Ring`). The tilts driven there are 0.2
to 0.29 of slope; the rest of the table was not driven again. What is still
listed open is
`work/sectarms/a-section-ring-of-several-arcs-or-through-a-crease-is-listed-open.md`.
