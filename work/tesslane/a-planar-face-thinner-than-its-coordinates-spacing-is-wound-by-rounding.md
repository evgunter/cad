---
id: a-planar-face-thinner-than-its-coordinates-spacing-is-wound-by-rounding
kind: issue
title: A planar face thinner than its own coordinates' spacing has its frame accepted and its one triangle wound by rounding
status: open
opened: 2026-12-14
priority: P3
cost: M
---


Found by PR 8777's confirm review (its NOTE 2), probing the planar lane's flip at the chart level. Not a regression of that PR: the float sign on main made the same flip. Everything below is the reviewer's measurement; no body was built, so whether a finished body can carry such a face is not established.

## What happens

A planar face's frame is accepted against the band (`planar::chart_frame`), its boundary is projected into the frame, and the exact area of the projected polygon is read for its orientation (`crates/mesh/src/planar.rs:473`, `:554`). Where the face's width is near the spacing of its own stored coordinates (its reach from the origin × 2⁻⁵²), the projection rounds at the scale of the width, and the projected polygon's orientation can disagree with the normal the frame just decided from the same points. Then:

- where the projected area reads no sign, the lane refuses `BoundaryBoundsNoRegion`;
- where it reads clockwise, the lane returns `Ok` with the face's triangle flipped, wound against the frame's normal.

The band is absolute and the coordinates' spacing is relative, so past a reach of about ε·2⁵² (4.5e3 at ε 1e-12, 4.5e6 at ε 1e-9) the band bounds neither rounding.

## Witnesses (chart level: `chart_frame`, `frame.project`, `triangulate_chart` in a unit test)

At ε 1e-12 (`CAD_TOLERANCE_EPS=1e-12`, `Band::linear(Tol::witness())`), reach 1e6, intended width 2.6000676135111327e-12, outer walk `[0, 1, 2]`:

- p0 = (109515.82999559605, 682232.1555044173, -118189.89505511857)
- p1 = (643448.5826318488, 1408602.8372458243, 314593.4784342034)
- p2 = (456263.2937615273, 1153952.967543364, 162868.9768281737)

`chart_frame` returns `Ok`; the projection is `[[0.0, 0.0], [986929.8309759458, 0.0], [640933.5522426476, -2.1827872842550278e-11]]`; `of_polygon` reads `Clockwise`; `triangulate_chart` returns `Ok` with one triangle, flipped.

At the default ε 1e-9, reach 1e8, intended width 3.977473166754309e-9:

- p0 = (18409180.16878206, 56587228.806545384, 58492444.876291014)
- p1 = (-50141553.92487316, 124264406.09460494, 31648515.775998518)
- p2 = (-49329521.01241587, 123462721.0928801, 31966501.48712637)

projected `[[0.0, -0.0], [99656478.8476065, 0.0], [98475975.9422211, -1.1175870895385742e-8]]`, same outcome.

Rates over 20,000 random thin triangles a row (width 0.25 to 8.25 ε): at ε 1e-12 and reach 1e6, 18,303 frames accepted, 463 read clockwise, 1,544 read no sign; at ε 1e-9 and reach 1e8, 3,865 accepted, 20 clockwise, 78 no sign; at ε 1e-9 and reach up to 1e6, none accepted.

## Open

- Which sign is the true one for the stored points: no exact 3-D sum was run, so "the frame accepts noise" and "the projection undoes a real width" are both open.
- Whether a finished body can hold such a face. The session box is 1e3 (the delta review's claim 7), below both reaches at their ε, which would make it unreachable from a session; that was not checked against every door.
- If it is reachable, the answer is a refusal, not a triangle of either winding.
