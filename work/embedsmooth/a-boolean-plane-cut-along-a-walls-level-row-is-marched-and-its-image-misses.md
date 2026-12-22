---
id: a-boolean-plane-cut-along-a-walls-level-row-is-marched-and-its-image-misses
kind: issue
title: A boolean's plane × spline-wall cut along the wall's own level row is marched, not stated as the iso; a tapered loft cut across its rows refuses at the march's image (ImageMiss 1.5e-4)
status: open
opened: 2026-12-13
priority: P2
cost: H
refs: [a-native-plane-wall-section-on-a-level-row-is-described-as-an-intersection]
---


## Finding

Measured by lane `embedsmooth/native-iso` (2026-12-13) on main
`0a692459ed`, split off the row
`a-native-plane-wall-section-on-a-level-row-is-described-as-an-intersection`,
whose two offset sites it fixed.

**Witness.** A loft of three `arc_section`s (a square with a
quarter-circle bulge on `+x`, `sweep`'s test corpus) scaled 1.0, 0.9
and 0.8 at `z = 0, 1, 2`, v-degree 2, so every wall's control rows are
level in `z` and the bulged wall's rows are rational arcs. Subtract a
brick `[-3, 3]² × [1.3, 3]` (`topo::subtract`). The plane `z = 1.3`
cuts each wall along the wall's own row at `z = 1.3`, a curve known in
advance (`docs/DESIGN.md` [edges]). Result on main:

```
Err(Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted,
  error: PlaneNurbs(Limb { limb: ImageMiss,
  margin: MarginDiag(Value(0.00014819361069079857, ..)) }) }))))
```

The boolean cannot cut the loft at all: the plane × spline lane
(`geom-brep` `pair_section/spline_implicit.rs`, `section` →
`Pivot::reading` → `ImplicitSection::of`) marches the row, the edge is
described `Intersection` over the marched carrier, and the carrier's
chart image misses the wall by 1.5e-4 at certification.

## What is needed

The lane asks the level-row question before it marches, as the offset
door's section does (`topo` `offset_derive::level_row`, answered there
as `WallSection`'s iso): where every control row of the wall is level
in the plane's normal at the band, the component is the wall's row at
the plane's root, extracted exactly, and the boolean's
`describe_edges` states the edge as the wall's iso (`Chart` on the
wall, an `IsoLine` image) on the whole row, as the import
(`step-import` `level_iso`) and the offset door now do. `level_row`
lives in `topo`; the boolean's section is `geom-brep`'s, so the row's
reading moves down a crate or the boolean's describer asks it.
Keep `level_row`'s band concession as `level_iso`'s doc states it.
Pin with the witness above (red on main) and a C-shaped cut through a
spline top (the C-prism's top built natively), whose reflex corners
`corner_cut` reads only on isos.

## The split door shares the path

`crates/topo/src/splitting/finish.rs:2587` (a split's section edge,
read transverse) mints through the same `pcurves::seam_intersection`
as the boolean, so a split by a plane along a wall's level row is the
same statement and wants the same level-row question; not witnessed
separately. `boolean/slit.rs:3171` restates a floor × wall edge from a
line's chord or a kept arc, not a spline row, and is out of this class.

## A transverse cut refuses the same way (2026-12-14)

Measured by lane `scalar/a-stretched-line-keeps-its-general-image` on
main `a5b01a29e3`, through the public doors. The loft is the
offset square prism (`sweep`'s `m8_4_intersection_iso.rs` `prism`:
a 2 × 2 square lofted through `z = 0, 1, 2`, the middle section offset
`+0.5` in `x`, v-degree 2), so the `x = ±1` walls bow. The cutter is a
slab extruded 3 up from a `[-3, 3]²` sketch on
`SketchPlane::from_frame` of the rotation by `tilt` about `+y` through
`(0, 0, 1)`; `topo::subtract(prism, slab)`:

```
tilt 0.3: Err(Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted,
  error: PlaneNurbs(Limb { limb: ImageMiss,
  margin: MarginDiag(Value(4.2972741896074496e-5, ..)) }) }))))
tilt 0.1: the same, margin 4.758583989961089e-6
```

The same lane and refusal as the witness above, but **not its class**:
the tilted plane crosses the bowed walls along no row, so the level-row
question would not take this cut, and the march's own image is what
misses. With the middle section unoffset (every wall planar) the same
cut builds, and its straight cuts across the flat spline walls come out
as `Nurbs` carriers with `General` rows, not lines.
