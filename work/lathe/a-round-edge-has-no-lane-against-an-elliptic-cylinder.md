---
id: a-round-edge-has-no-lane-against-an-elliptic-cylinder
kind: issue
title: A circle's or an ellipse's edge has no lane against an elliptic cylinder's face, so a plate with a hole cuts no leaned post
status: open
opened: 2026-12-24
priority: P1
cost: M
refs: [a-boolean-cuts-no-elliptic-cylinder-wall]
---

Cut from `a-boolean-cuts-no-elliptic-cylinder-wall` on 2026-12-24.

`geom_brep::curve_face::route` (`crates/geom-brep/src/curve_face.rs`) has no
lane for a circle or an ellipse against an elliptic cylinder's face
(`Door::EllipticCylinder`). Once the Boolean takes the wall, a body with a
round edge near it refuses there: a plate that has a hole, wherever the
hole's rim comes within reach of a leaned post, or two leaned posts by their
rims.

Pulled back through the stretch of the section (`geom_brep::RoundWall`) the
wall is round, and the meeting is the round wall's own lane's
(`Door::ConicQuadric`, a trigonometric polynomial of degree two). Two things
are missing. `RoundWall::curve` maps a curve of the wall alone, and an edge
beside it is any conic: its image is the conic on the mapped semi-diameters,
whose principal axes are read back as `Surface::swept_from_conic` reads a
shadow's. And a margin read on the image is a length on the stretched wall,
which may be longer than the wall's own by the ratio of the semi-axes, so it
is mapped back before it is decided.

## Done when

A plate with a round hole beside, touching and across a leaned post is
united with it and cut by it, against closed forms, at ratios of the
semi-axes from 1 to 100; and every root of a dense family of conics against
the wall is found, against a sampled oracle.
