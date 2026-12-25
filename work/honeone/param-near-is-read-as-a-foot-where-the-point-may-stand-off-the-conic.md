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
