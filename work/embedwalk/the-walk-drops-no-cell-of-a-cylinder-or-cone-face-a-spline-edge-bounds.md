---
id: the-walk-drops-no-cell-of-a-cylinder-or-cone-face-a-spline-edge-bounds
kind: issue
title: The embedding walk drops no cell of a cylinder or cone face a spline edge bounds: the ruled region admits lines, circles and ellipses only
status: closed
opened: 2026-11-25
closed: 2026-12-23
priority: P2
cost: M
refs: [the-census-reads-no-ruling-inside-a-chorded-cylinder-face]
---


Filed by `embedwalk/share-nothing-region` (the fix of
`share-nothing-face-pairs-are-halved-over-their-carriers-crossing-off-the-faces`),
from its §5 sweep. Not measured on a body.

## What

The embedding walk (`crates/topo/src/clearance.rs`, `RegionMemo::ask`
and `RegionMemo::station`) drops a cell of an analytic face through
`cell_region::cell_region_lifted`, whose witness is the face door
`contain::curved_face_placement_reading`. That door now hands the
certifying scalar's spline reader (`props::certified_spline_face_crossings`) to a
sphere's and a torus's region, so a cell off a sphere or torus face a
spline section edge bounds is dropped.

A cylinder or cone face is read by `ruled_region::ruled_face_region`,
whose roster is `[Line, Circle, Ellipse]` and which takes no reader. A
cylinder or cone face that a spline section bounds (every skew or
off-axis quadric pair: a cylinder against a sphere off its axis, two
skew cylinders) therefore has no region, `ruled_face_containment`
answers `Trim(None)`, and every cell of the face is `Undecided`. Where
two such faces of one solid share no cell, the walk halves them over
their carriers' crossing exactly as the parent row measured on the
sphere and the torus.

## Owed

The ruled region reading spline edges through `Legs::splines`, as the
sphere's and the torus's do: a roster widening, the reader handed in
through `ruled_face_containment`, a `SPLINE` `ArcRows` value for its
boundary pre-pass, and an end row. A ruling leg's plane holds the axis
and a parallel leg's is normal to it, so a spline is read across either
(`on_surface::direction` already reads `Nurbs` edge over leg for both).
Then a body whose cylinder and cone faces a spline bounds measured
through the walk.

## Measured on two bodies (EMBEDCHART, `embedchart/fold-back`, 2026-12-03)

Once a cone cavity's cap and cone read across their hyperbola (a spline edge), each whole hollow refuses first at `Budget { stop: Depth { max_cell_depth: 40 } }` between an outer meridian cap (a plane, `1v1`) and the cavity's cone (`9v1`, bounded by the two hyperbolas): a pair that shares no cell, a shell thickness apart. It fits this row's shape (the cone face has no region, so the pair is halved to the depth floor); not traced to the walk's cells.
- `sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges`: 12 asks Embedded, 4 refuse so;
- `shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows`: 2 / 3.

Pinned by `crates/sweep/tests/a_cone_cavitys_cap_holds_across_its_hyperbola.rs::the_hollows_refuse_whole_at_the_depth_budget_by_an_outer_plane_and_the_cavitys_cone`. Records on `embedchart/fold-back-measure` (`measure/embedchart-fold-back/`).

## 2026-12-10 — under the per-cell depth floor (EMBEDCONE, PR 8930)

Evidence only; the status is EMBEDWALK's. With the walk's depth floor
read per cell on area (`clearance::below_floor`), both hollows' outer
plane `2v1` against the cavity's cone `9v1` now spends the pair budget
(`Budget(Pairs)`) instead of reaching the depth floor (hosted probe
48693466918). The pin is renamed
`the_hollows_refuse_whole_at_the_pair_budget_by_an_outer_plane_and_the_cavitys_cone`.

## 2026-12-20: the hollows are this row's, and a cylinder's window no longer is

From `embed/share-nothing-parts` (main `faae27bf1b`, gate `test` env,
`f64`, ε = 1e-9).

- `a_cone_cavitys_cap_holds_across_its_hyperbola::the_hollows_refuse_whole_at_the_pair_budget_by_an_outer_plane_and_the_cavitys_cone`:
  the outer planes `1v1` and `2v1` against the cavity's cone `9v1`
  share nothing. Asked alone, each pair spends the pair budget in
  88–92 s, while near-run's part reading clears every part of both
  faces in 9–26 ms. Both are valid bodies.
- A face whose loop holds curved harmonic images now has its side read
  (`bounded_side_loops`, `crates/topo/src/cover.rs`), so a cylinder
  face on its loop's bounded side takes its loop's span. The cone's
  window is still its whole turn (it does not ask that reading), and
  the hollows still refuse at the pair budget (92.6 s, measured under
  the branch's first form of the rule; the cone and plane faces they
  refuse on read neither form).

## Resolution (EMBEDGATE, 2026-12-23)

A cylinder face's region already read a spline edge on main. A cone
face's does now (`ruled_region::ruled_face_region`), where each spline
edge is decided to lie whole on one nappe (`one_nappe`: its cover past
the apex's level by more than the band, on one side). A spline that
crosses the level, ends at the apex or comes within the band of it leaves
the face with no region, as every spline did before. Nothing else about
the walk is new: each crossing was already held to its leg's own nappe.

- **The hollows hold.** `a_cone_cavitys_cap_holds_across_its_hyperbola`'s
  wedge and frustum are `Embedded` whole, where each spent the pair
  budget: `the_hollows_hold_whole` replaces the pin.
- **The cone and ball's lens** (`germ_sphere_no_crossings`,
  `a_ball_against_a_cone_face_is_the_section_passs`): its cone face is a
  disc inside one spline, and no point was ever placed on it, so the
  search for a point of it clear of the ball read 4,096 stations and
  refused. It now ends after 14. The body still refuses at the lever a
  face with one closed edge has
  (`a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run`).

Still with no region: a cone face whose spline edge meets the apex, which
`sectcone/apex-arc-chart` builds. No row asks one the embedding question.
