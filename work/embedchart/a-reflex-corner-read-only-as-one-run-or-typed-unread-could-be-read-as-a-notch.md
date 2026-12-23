---
id: a-reflex-corner-read-only-as-one-run-or-typed-unread-could-be-read-as-a-notch
kind: issue
title: A reflex corner off the torus wedge is read only as one run or typed unread: the two-piece notch reads only a torus wedge of two wall images
status: open
opened: 2026-12-07
priority: P2
cost: H
---


## Finding

Filed by `embedchart/sharp-notch-two-piece` from its §5 sweep. That
unit reads a reflex corner as a notch (`injective.rs`'s `present_notch`,
`notch_apart`), but only on a torus's wedge of two wall images
(`Reading::Wedge`, `walls_run`). The sweep looked for the shape "a
reflex corner whose only reading is one run, or which is typed
unread": every one-run reader and every `Leaves::Reflex` refusal in
`crates/topo/src/injective.rs`. The notch could read each of these
hits, and none is in that unit's scope:

- `graph_read`, the curved-other-edge arm: on a chart with no periodic
  axis (`runs_through`) or at a vertex the pair shares alone, a reflex
  corner of two curves is read as one run (`curve_onward`). On a
  periodic chart that is not a torus wedge, a corner decided
  `Leaves::Reflex` is typed `Structural` (the `!runs_on` arm).
- `graph_read`, the straight-other-edge arm: a reflex corner of a curve
  and a line is one run (`line_onward`), and `Structural` where the run
  is no graph.
- `present_corner`: `run_from_line` reads a line corner (`Reflex::OneRun`,
  `Reading::PlaneLine`) as one run by its curve.
- `leaves_graph`: `present_wall`'s reading with no run types a decided
  reflex corner `Structural`.
- `reading_in`: at a vertex the pair shares alone, `alone_run`. That one
  is no notch, since the shared cell is the vertex alone; it is filed as
  `a-torus-corner-of-two-wall-images-at-a-vertex-alone-reads-no-run`.

**Blind spot.** The pattern finds reflex corners only where a reader
names them. A reflex corner refused earlier, by `reading` returning
`None` or by `beside_curve`, is not listed here. The second pass, every
`Structural(Stuck::at(` in `present_corner`'s readings, found no reflex
refusal beyond the ones above.

None of these is known to leave a census ask unread: no body row or
census row has been traced to one. Each is a candidate for the
notch's two-piece reading, under the same argument
(`present_notch`'s docs): a continuation that is one graph across the
first piece's rectangle, and a quadrant read over that rectangle.

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

Shape only, not re-measured: a sweep of reader sites. The row traces no census ask to any of them.

## On a cylinder, read (2026-12-23, `embedgate/cylinder-notch`)

EMBEDGATE's reflex-corner lane traced the first body to this row: the tee of
two unit rods whose branch has its seams at the nodes. Its through rod's wall
turns round 270° at each node between two section arcs, one shared with the
branch's wall. `present_notch` now reads a cylinder's corner of two conics'
arcs at a decided angle (`injective::is_notch`), and the tee's walls certify
(`sweep`'s `a_tees_walls_are_parted_at_its_nodes`).

Still open, all on `probes/reflex-corners-at-the-gate/` of
`origin/embedgate/reflex-measure`:
- a cone: a 262° corner of two section ellipses, one shared
  (`mesh`'s `a_cone_face_met_on_its_axis_meshes_at_every_delta`), and corners
  of 281° and 296° of a shared ruling and an unshared ellipse (`sweep`'s
  `two_cones_through_one_apex_build_across_the_pose_families`);
- a plane's corner of a shared section ellipse and an unshared line, in the
  same `mesh` test, which `graph_read`'s straight-edge arm reads as one run;
- a cylinder's corner with an edge that is no conic, or a straight one.
