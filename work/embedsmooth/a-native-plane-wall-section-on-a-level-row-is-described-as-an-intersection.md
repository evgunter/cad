---
id: a-native-plane-wall-section-on-a-level-row-is-described-as-an-intersection
kind: issue
title: A native plane × spline-wall section that is the wall's own iso is described as an Intersection (moved faces) or marched (booleans), so its row is minted General as the import's was
status: closed
opened: 2026-12-10
priority: P2
cost: M
branch: embedsmooth/native-iso
pr: 9132
closed: 2026-12-13
refs: [an-imported-plane-wall-section-on-a-level-row-is-cut-into-a-general-intersection]
---

## Finding

Found by lane `embedsmooth/iso-mint` (2026-12-10), reading the code
while it stated the import's level-row sections as the wall's iso
(`step-import` `build.rs` `level_iso`, over
`topo::plane_wall_level_row`). Read from the code, not run on a body.

The import's fix states a plane × spline-wall section as
`Description::Iso` where the shared section answers with the wall's
own row (`topo/src/offset_derive.rs` `level_row`, through
`plane_wall_section`). The native paths that build the same section
keep no such fact:

- **A moved face** (`topo/src/replace_face.rs`, the derived edge
  after `crate::offset_derive::section_of`, ~line 3787): the section
  answers a bare `Curve3`, `level_row`'s row included, and the edge
  is restated `EdgeDescriptionSpec::Intersection { pair, selector:
  Witness(new_mid) }` (the `EdgeDescription::Intersection` arm,
  ~line 3341). The mint then derives a row for an `Intersection`
  over the whole row: it reaches `IsoLine` only where the fixed or
  measured schedule's probe and the seam class take it, which they
  do for a whole row, so the loss bites once that edge is split or
  cut to part of the row (the case the import had).
- **A boolean** (`geom-brep/src/pair_section/spline_implicit.rs`,
  `Pivot::reading` → `ImplicitSection::of`): the plane × spline pair
  has no level-row arm at all; a plane holding a wall's interior iso
  is marched, and the edge is an `Intersection` over a marched
  carrier, whose row is `General`.

So a native body whose spline face is cut by a plane along an iso
carries a curve where the import now carries a coordinate line
(Ev's 2026-10-16 ruling: the selector follows whether the curve is
known in advance, and a native body and its imported copy carry the
same one). The gate's reflex-corner reading (`corner_cut`) needs the
iso, as the C-prism showed.

## What is needed

The section's answer carries the row it built (`LevelRow`: the fixed
axis, its value, the wall's row), and the native callers state an
edge on it as `Description::Iso` with the whole row as its carrier,
as the import does; the boolean's plane × spline lane asks the same
level-row question before it marches. Measure on a native witness
first (a box minus a C-shaped plane cut through a spline top, or
the C-prism's top built natively).


## A third site (lane `embedsmooth/iso-mint`, 2026-12-10)

`crates/topo/src/replace_face.rs`, `plan_edge`'s neighbour-`Chart` arm:
where a moved plane meets an unmoved spline wall along a stated
level-row iso (an `IsoLine` image), the edge is restated as the pair's
`Intersection` (selector `Witness` at the moved carrier's middle), as an
`Intersection` edge beside the plane already is. Before, the arm
re-asked must-carry, whose lever arm is poisoned on a spline wall
(`geom-brep/src/curvature_arm.rs`, `uniform_radius`), so an inward cap
offset on an imported body escalated `dihedral_arm`
(`placed_m7_8_instance`). The moved rim is a level row again where the
wall holds the move, so this site loses the iso the same way the two
above do.

## Against the selector ruling (2026-12-10, PR 8898 review)

With PR 8898 the same plane × spline-wall section carries two
selectors: an imported body states it as the wall's iso (`Chart`, an
`IsoLine`), its native twin as an `Intersection` with a `Witness`
selector. Ev's selector ruling of 2026-10-16 (a curve known in advance
has a structural selector, and a native body and its import carry the
same one) is what this row's fix restores; until it lands the two paths
disagree for the same section. Both reviewers of PR 8898 named it; the
code is unchanged there by decision, and whether P2 is this row's band
is a question for the orchestrator.

## 2026-12-13: the two offset sites state the iso; the boolean is split off

Lane `embedsmooth/native-iso`, on main `0a692459ed`.

**Measured on a native witness first.** A loft of three `arc_section`s
scaled 1.0, 0.9, 0.8 at `z = 0, 1, 2` (v-degree 2: every wall's rows
level in `z`, the bulged wall's rows rational arcs), top cap moved
inward 0.25 by `replace_face_offset`. On main the four moved rims are
`Intersection`s with a `Witness` selector over the derived rows
(`derive_edge`, the first site). Whole, the mint reaches `IsoLine` for
them, as this row predicted, and the body finishes. Split at its middle,
the bulged rim's two halves mint `IsoLine`s off their cut carriers and
the body refuses at finish: `VolumeUncomputable` ("a NURBS-face side's
pieces lie on different chart lines … a stepped trim") and
`JoinUndecidedAtRest` at the split vertex (`dihedral_arm`). The native
loft's own cap rims are `Chart`s in the cap plane, so the third site
(an `IsoLine` on the wall beside a moved plane) is reached by imported
bodies (`placed_m7_8_instance`) and by a cap moved twice, not by a
fresh loft.

**Built.** `offset_derive`'s plane × wall section answers `WallSection`:
its carrier and, where `level_row` built it, the wall's iso on the
carrier's parameter (`IsoLine`, rate 1 or −1 as `running_as` ran it).
`section_of` carries it (`Sectioned`), and `replace_face`'s
`derive_edge` states the edge as `Chart` on the wall with that image,
on the whole row, as `level_iso` does. `plan_edge` no longer takes the
transport shortcut for a wall's `IsoLine` beside a moved plane: it
derives, so the third site states the iso at the plane's new level too,
and the neighbour-`Chart` arm's restatement is gone. With it the
witness's moved rims are the walls' isos, the split leaves two isos on
one line, and the body finishes. `level_row`'s band concession is
unchanged.

**Split off.** The boolean's plane × spline lane (the second site) is
`a-boolean-plane-cut-along-a-walls-level-row-is-marched-and-its-image-misses`
(P2): the tapered loft minus a brick at `z = 1.3` refuses on main at
the march's image (`ImageMiss`, 1.5e-4). A non-level wall's boundary
row a moved plane holds is
`the-offset-doors-other-plane-wall-rows-are-stated-as-sections`
(P3), and the import's straight level rows, which still take the line
rung, are EXCH's
`an-imported-straight-level-row-is-a-line-section-where-a-native-move-states-the-walls-iso`
(P2). That disagreement is this change's: on main both paths stated a
straight level row as a `Witness` `Intersection`; the ruling reads the
row as known in advance, so the native side is right and the importer
owes the iso.
