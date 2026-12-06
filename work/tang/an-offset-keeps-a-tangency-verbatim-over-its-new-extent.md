---
id: an-offset-keeps-a-tangency-verbatim-over-its-new-extent
kind: issue
title: An offset restates a TangentIntersection edge verbatim over its changed extent; only OnPair and Chart edges are asked the must-carry rule again
status: open
opened: 2026-11-29
priority: P2
cost: M
---



## Finding

Filed by TANG's edge-join lane (`tang/edge-join-pair-loci`), from its
sweep for doors that restate a smooth pair over a changed span.

`topo::offset_restate::restate` (`crates/topo/src/offset_restate.rs`,
about line 80) re-asks the must-carry rule for an `OnPair` edge
(`re_ask`) and for a chart image beside the moving face, but keeps a
`TangentIntersection` verbatim, re-witnessed at the carrier's middle,
whatever the offset did to the edge's extent or its surfaces. The rule
reads the stations over the span, the drift bound over the step and the
wedge at the faces' reach (`geom_brep::must_carry_over_edge`,
`WalkSpan::along`), so a tangency stretched or moved by an offset can
read under-determined or in band where the piece it was read
determinate. It then stores a `TangentIntersection` the rule no longer
demands, and the refusal a band reading owes is never raised at the
door. `split_edge` (`Body::tangent_piece`, `crates/topo/src/split.rs`)
and the join (`edge_join::joined_spec`, since this lane) ask both smooth
pair arms again; the offset asks one.

A sibling to check: `replace_face`'s rigid-shift plan
(`crates/topo/src/replace_face.rs`, the `EdgeDescription::TangentIntersection`
arm near line 3268, `shell`'s ground) carries the tangency and its
witness verbatim.

What would show it: an offset that lengthens a tangent seam whose
`κ_rel` varies along it (a cone against a tangent plane), read before
and after with `geom_brep::reask_pair` over the new span. The shoulder
row (`sweep` `wedge_end_doors::an_offset_cap_re_asks_the_shoulder_pair_over_its_new_length`)
cannot: its `κ_rel` is constant, so the rule reads the tangency at every
length.
