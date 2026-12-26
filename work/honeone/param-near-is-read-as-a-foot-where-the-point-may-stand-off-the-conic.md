---
id: param-near-is-read-as-a-foot-where-the-point-may-stand-off-the-conic
kind: issue
title: param_near is read for a point's parameter at many sites, and on an ellipse it is the foot only where the point is on the curve
status: open
opened: 2026-12-25
priority: P3
cost: M
refs: [point-to-carrier-distance-is-spelled-seven-times]
---


Cut from `point-to-carrier-distance-is-spelled-seven-times` at its re-read on 2026-12-25.

`Curve3::param_near` answers an ellipse's unit-coordinate angle, which is the foot of a point only where the point is on the ellipse. PR 5154 fixed one site that took it for a foot (`offset_derive`'s `nearest`). The other sites owe a check that their point is on the carrier. Files that call it on 2026-12-25: in topo `reduce`, `ring_path`, `chord_join`, `offset_axial`, `shell`, `replace_face`, `offset_derive`, `census`, `fate`, `sectors`, `overlap`, `spline_known`; in sweep `blend/surgery`; in editor-core `emit_topo`; in step-import `build`; in geom-brep `edge_wedge`, `spiric_plane`, `on_surface`. `curve_pair/walk.rs` and `part_distance.rs` read it as a seed only. No site is known to answer wrongly.

## Read 2026-12-26 (nothing run)

`Curve3::param_near`'s doc (`crates/geom/src/curves.rs`) states the contract:
off the carrier it answers about the radial projection, and the caller owes
the point on the carrier. Sites read against it:
- Cannot matter: `fate.rs` after `edge_is_line`, and `census.rs` under
  `geo.line_edge(e)`, are lines only. `offset_derive.rs` `passes_nearest`
  uses it as the seed of `Curve3::foot`. `spline_known.rs` `stretches` drops
  a point that is not `within` the band of `carrier.eval(t)`.
- Asks nothing itself: `reduce.rs` `point_param` (its doc says `p` must lie
  on the carrier), `overlap.rs` `half_plane`, `shell.rs` `place_within`,
  `blend/surgery.rs`'s seam split. Their callers were not traced.
- Reads worst against the contract: `shell.rs` `strictly_inside`, whose doc
  says where the corner *projects* onto the stretch. It is right on a line
  or a circle; whether a band's seam can be an ellipse was not traced.
Callers of two, read after:
- `point_param` has two in `reduce.rs`. `split_other_at_point` reads a
  circle through `Curve3::on_carrier` and refuses a point off it, but sends
  every other carrier, an ellipse included, straight to `point_param` with
  no reading of its own. The other caller asks after `FaceContainment::OnEdge`,
  so its point is on the edge within the band, and only there.
- `half_plane` in `overlap.rs` is also asked at a point read on the edge
  (`edge_corners`), within the band and no nearer.
So the first place a point off an ellipse would go unread is
`split_other_at_point`. The other three's callers are still to read.
