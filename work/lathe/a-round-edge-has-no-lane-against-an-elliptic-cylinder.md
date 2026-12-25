---
id: a-round-edge-has-no-lane-against-an-elliptic-cylinder
kind: issue
title: A circle's or an ellipse's edge that stands clear of an elliptic cylinder's wall is not read as clear, so a leaned post combines with no round base
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P1
cost: M
refs: [a-boolean-cuts-no-elliptic-cylinder-wall, a-round-edge-that-meets-an-elliptic-cylinder-has-no-roots, a-round-wall-clear-of-an-elliptic-one-refuses-at-the-gate]
---

Cut from `a-boolean-cuts-no-elliptic-cylinder-wall` on 2026-12-24.

`geom_brep::curve_face::route` (`crates/geom-brep/src/curve_face.rs`) had no
lane for a circle or an ellipse against an elliptic cylinder's face. A body
with a round edge within reach of a leaned post refused there, though the edge
met no part of it: a post on a round base, a plate that has a hole round the
post or beside it.

This row is the edge that stands clear. The edge that meets the wall is
`a-round-edge-that-meets-an-elliptic-cylinder-has-no-roots`.

**What reads it** (`crates/geom-brep/src/curve_face/conic_elliptic.rs`).
Along a conic the wall's form and the square of its gradient are
trigonometric polynomials of degree two, so over a piece of the edge the least
of the one and the greatest of the other are closed-form, and the two bound
the distance from below in metres. The piece is halved until that is past the
band, or it is named in the refusal. A span that lies on the wall is read by
the within-band reader.

## Done when

A circle's or an ellipse's span is read as clear of the wall wherever it
stands past the band's escalation, against a sampled oracle, at ratios of the
semi-axes from 1 to 100; and a leaned post is united with a round base, a
round plate and a holed plate, and cut by them, against closed forms.
