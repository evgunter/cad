---
id: a-wedge-whose-ridge-touches-a-shafts-wall-refuses-the-pierce
kind: issue
title: topo: cutting a shaft to a wedge whose ridge just touches the wall refuses CurvedPierceUnsupported
status: open
opened: 2026-12-24
---


A cylinder of radius 1 m, 20 m tall, against a triangular prism lying
across it. The prism's ridge is a straight edge at `x = 1`, square to the
shaft's axis, so it touches the shaft's wall at one point, and the prism
opens back through the shaft: the shaft's end cut to a wedge by two
planes. `topo::intersect` and `topo::subtract` both refuse
`CurvedPierceUnsupported { operand: B, trim: None }`, at every opening
tried (60°, 100°, 118°, 122°, 130°, 150°) and with the rim's vertex at
azimuth 0 and 1 rad.

With the ridge 0.05 m inside or outside the wall both operations build at
every one of those openings and azimuths, and the results pass tier 3.

The ridge's end is off the wall and its inside touches it, so the arm of
`boolean::reduce::curved_face_arm` that refuses is a tangency inside the
edge, with no crossing. It is no corner reading: the refusal comes before
any vertex on the wall is made. Two such cuts at more than 60° to the
axis leave ellipses tangent at that point, which
`geom_brep::claim::edge` refuses too (`Unread::Wall`), so a body built
past this refusal meets that one next.

Beside it: `curved-pierce-frontier-tells-one-story-for-several-decisions`
(what the refusal says).
