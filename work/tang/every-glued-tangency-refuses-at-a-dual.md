---
id: every-glued-tangency-refuses-at-a-dual
kind: issue
title: A union glued along a tangency builds at f64 and Interval and refuses at a dual, which has no lane to certify the contact
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by PR 10471, whose cone × sphere glue lets `corpus::cone_on_sphere`'s
union build.

A tangency between two faces is glued only once its witness is certified
along the whole contact. That reading goes through the scalar's spline
lane, and a dual has none, so `span_witness`
(`crates/topo/src/boolean/contact_verify.rs`) answers
`Uncertified::NoLane` and the boolean refuses `TangencyUnsupported`. It
does so for every pair of kinds. Measured on 2026-12-24 at `Dual64`, two
unions that build at `f64`:
- `boss_tangent_by_value`, a plane tangent to a cylinder along a line;
- `cone_on_sphere`, a cone tangent to a sphere along a circle.

So a document with such a union has no sensitivities past it, and it cannot
join the corpus registry, whose documents are green in every lane.

**Done when** a dual builds both, on its base's certificate or a lane of
its own. `coincidence_door::a_cone_typed_tangent_to_a_sphere_unions_along_its_rim`
pins the refusal and goes red then. `cone_on_sphere` then meets the
registry's bar at every scalar. Its two rows of the lanes' records are
slow: alone on a 4-core container that was also running other tests,
`the_lanes_record_alike_at_the_nominal_interval` took 843 s and the
zero-width replay 1,629 s. The first also lists a difference to record,
`topo::RimWedgeRead::Radius` at `f64` against
`geom_brep::TangentRead::DriftCoaxial` in the box lane.
