---
id: a-native-plane-wall-section-on-a-level-row-is-described-as-an-intersection
kind: issue
title: A native plane × spline-wall section that is the wall's own iso is described as an Intersection (moved faces) or marched (booleans), so its row is minted General as the import's was
status: dispatched
opened: 2026-12-10
priority: P2
cost: M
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
