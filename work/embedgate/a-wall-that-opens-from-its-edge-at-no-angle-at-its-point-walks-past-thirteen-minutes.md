---
id: a-wall-that-opens-from-its-edge-at-no-angle-at-its-point-walks-past-thirteen-minutes
kind: issue
title: A crease that closes to nothing at a collapsed point is classed a crease by tier 3, and the question walks past thirteen minutes on it
status: open
opened: 2026-12-23
---

## Finding

The body: the wedge under `z = x·y` over the triangle `(0,0)`, `(1,0)`, `(1,1)`, its floor in `z = 0` and its roof one spline face ruled between the two edges that leave the origin, `S(t, r) = t·(1, r, 0) + t²·r·ẑ`. Written as a STEP file by hand (`crates/step-import/tests/hand_written_solid`, a `Carrier::Ruled` of degree 2).

The roof and the floor share the edge along `x`, and open from it at the angle `atan(x)`: a crease everywhere but at the origin, where the angle is zero. Tier 3 classes the edge a crease and says nothing of its end.

- The embedding question refuses to read the pair one order down (`leaves_past_collapse` in `crates/topo/src/injective.rs`: the roof's mixed partial at the origin runs in the floor's plane and is not small there), as it must: no first-order sine parts the two at the origin. `a_cell_at_a_collapsed_side_is_read_grown_to_the_shared_edge` pins that.
- Then it walks. At the default ε one import had not answered after 13 minutes (`--profile` of the test build, opt 1), when it was stopped.
- Read without that care, the question certified the body, and tier 3′ refused it in 0.8 s, between the wedge's two edges in the plane `y = x`, which are tangent at the origin (`UnrecordedContact`, `EdgeEdgeCross`).

So nothing is certified wrongly, and no body that builds is lost. What it costs is time.

## Fix

Either tier 3 reads a crease's angle at an end where a face's chart collapses, and refuses or keeps a fact of an end that closes, or the question refuses at once there, naming the vertex, under the rule that an early refusal loses no certificate a deeper walk would make (`[ev]` PR 9735).
