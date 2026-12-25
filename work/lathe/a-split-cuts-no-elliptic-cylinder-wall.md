---
id: a-split-cuts-no-elliptic-cylinder-wall
kind: issue
title: A split by a plane refuses to cut an elliptic cylinder's wall
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P1
cost: M
refs: [a-boolean-cuts-no-elliptic-cylinder-wall]
---

First of the pieces that `a-boolean-cuts-no-elliptic-cylinder-wall` was cut
into on 2026-12-24. The notes below were read off `d998c4f18f` by
`lathe/oblique-arcs`, with nothing run: take each as where to look.

## What is there

The plane's section with the wall is `geom_brep::plane_elliptic_section`
(`crates/geom-brep/src/elliptic_wall.rs:167`): an ellipse, a circle, two
rulings, a tangent ruling or nothing. A straight edge and a plane's conic each
have their crossing (`geom_brep::curve_face::route`). The cut's image, area
and volume are closed forms. `geom_brep::bends_into_material`
(`enters.rs:858`) and the finish's half-space reading
(`splitting/finish.rs:3204`, `ruled`) name the kind already.

## The arms, in the order that a split meets them

Under `crates/topo/src`:

1. `splitting/classify.rs:106`, `armed`: the gate. **Open it last.**
2. `sector_face.rs:413` on: the wall's normal at a vertex. The last arm
   answers `Unsupported`, so a cut through any vertex of the wall refuses.
   The normal is `geom_brep::implicit_gradient`, as the cone's arm takes it;
   **the way from the axis, which the cylinder's arm takes, is not the normal
   here**.
3. `sector_face.rs:66`, `SectorCarrier`: a variant of its own, so that each
   match over it is asked. `splitting/neighborhood.rs:118` is one.
4. `chord_join.rs:2941`, `wall_section`, and `:3206`,
   `bool_planar_chord_spec`: both refuse `SectionUnarmed`.
5. `chord_join.rs:1279`, `section_reach`: `_ => Unmeasured`. The wall needs
   the axial reach that the cylinder's arm measures.
6. `chord_join.rs:1943`, `plane_wall_case`: past the cone it takes any wall
   for a round cylinder. The section is `plane_elliptic_section`'s, with
   `Ellipse` and `Circle` as `Conic`, `ParallelLines` as `Straight`,
   `TangentLine` as `Tangent`.
7. The ring lane, for a loop that lies in the wall and meets no seam:
   `chart_island_winding` (`chord_join.rs:4119`) through `wall_chart`
   (`:4052`), and `Carrier::of` (`ring_path.rs:913`) through `Quadric::of`
   (`:189`), which `LoopSide` (`:5648`) reads too.

## Traps

- **`SectionConic::square` is `false` for both conics.** It says that a circle
  was stood in for a plane that read square to the axis, and so lies off that
  plane within the band. `plane_elliptic_section` seats its ellipse and its
  circle on the plane's own normal, so both lie in it. What its `Circle` is
  off by is in the plane: half the difference of the semi-axes.
- **The ring lane does not carry over by swapping the radius.** Its paths run
  along a ruling and round a parallel, as arcs of a circle (`ruled_paths`,
  `ring_path.rs:472`), and a parallel here is an ellipse. Run it on the round
  image: the wall, the loop's edges and the references all mapped by
  `geom_brep::RoundWall` (`point`, `curve`). `RoundWall::curve` takes curves
  of the wall alone. The side of a loop is the image's own, but a margin read
  there is a length on the stretched wall, at most the ratio of the semi-axes
  too long, and has to be brought back before it is decided.
- `chart_island_winding` decides `2·R·A/P`, with `P` an upper bound on the
  boundary's length: here the least semi-axis over `A` and the greatest in
  `P`. In its closing term the section's height is
  `k − (a·nᵤ·cos u + b·nᵥ·sin u)/nₐ`, one semi-axis for each, and not one
  radius for both.
- **Item 7 may not be this unit's.** An extruded wall has a seam or two, which
  a winding cut meets, so no split of one was seen to need the ring lane; a
  wall with a hole in it does, and only a Boolean makes one. If that holds,
  leave the lane refusing `RingIslandUnread` with a row that pins it, and let
  `a-boolean-cuts-no-elliptic-cylinder-wall` take it.
- A wall leaned by less than about `ε/2r` is stored circular
  (`Surface::swept_from_circle`), so a row meant for the kind asserts it.
- Build with `CARGO_BUILD_JOBS=2` and `RUST_MIN_STACK=8388608` on a 16 GB
  box: `topo`'s tests are killed for memory with more, and debug rows of
  `editor-core` overflow the stack without the second.

## The shear twin

**Build it first.** With `l = (vₓ, v_y)/v_z` the vector's lean, the map
`(x, y, z) → (x − lₓz, y − l_yz, z)` takes the post extruded along `v` to the
upright one of the same height, and keeps every volume. A plane `n·p = d`
becomes `n′·p = d` with `n′ = (nₓ, n_y, n_z + n·l)`, its sides kept; divide
both by `|n′|`. So a leaned post cut by a plane is the upright post cut by the
sheared one, which the round lanes build today.

It belongs in `crates/sweep/src/test_support/shear.rs`, beside `lens.rs` and
`cut_trace.rs`, behind the `test-support` feature: `sweep` holds the extrusion
that both twins come from, and `step-import`'s tests take that feature too. A
fixture of it is a profile, a vector and a list of planes; it hands back both
bodies and both sets of planes, and a body of planes (a box, a wedge) as the
intersection of its half-spaces, which the next units need.

What it does not keep: **area, angles and distances**. So it is no oracle for
a wall's area (`an_arc_extrudes_along_any_lean`'s `walls_area` integrates
that), nor for whether a plane near the wall reads tangent or in band, whose
distance the shear changes. It keeps tangency itself. And it is no oracle for a
round hole, which it makes elliptic.

## Done when

An elliptic post and a leaned obround split by a square, a leaning, an axial
and a tangent plane, and by one in the band, each hold their closed forms,
and the two halves sum to the whole; through a vertex of the wall and between
two; at ε 1e-6, 1e-9 and 1.37e-12, both signs, and at `Interval`. The PR body
lists each opened arm by name with what it answers or refuses, and gives a
cut's cost beside its round twin's in counts of work
(`geom_core::k_stats::Bracket` records the decisions a cut takes and the
candidates it examines).

## Closed

A split cuts the wall (`crates/sweep/tests/a_plane_splits_a_leaned_wall.rs`,
against the shear twin in `crates/sweep/src/test_support/shear.rs`). Beside
the arms listed above, one more was quiet: `vertex_section::read_kind`
answered `false` for the kind, so a rim vertex near a grazing plane would have
been taken as on it by its offset alone. Two of the list are not the split's:
`bool_planar_chord_spec` is a Boolean's lane, and the ring lane is asked only
of a wall that has a hole in it. Both refuse typed and are
`a-boolean-cuts-no-elliptic-cylinder-wall`'s; the second is pinned by
`a_cut_beside_a_hole_in_an_oval_wall_refuses_as_not_read`. (Since
2026-12-25 that row holds the cut to its volumes, as
`a_cut_across_or_beside_a_hole_in_an_oval_wall_holds_its_volumes`.)
