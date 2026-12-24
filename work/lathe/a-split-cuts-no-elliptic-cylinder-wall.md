---
id: a-split-cuts-no-elliptic-cylinder-wall
kind: issue
title: A split by a plane refuses to cut an elliptic cylinder's wall
status: open
opened: 2026-12-24
priority: P1
cost: M
refs: [a-boolean-cuts-no-elliptic-cylinder-wall]
---

First of the pieces that `a-boolean-cuts-no-elliptic-cylinder-wall` was cut
into on 2026-12-24.

`splitting/classify.rs`'s `armed` refuses an elliptic cylinder's face that
the plane reaches. The plane's section with the wall is a carried section
value (`PairPose::PlaneElliptic`,
`crates/geom-brep/src/pair_section/conic_pairs.rs`), and the finish's
half-space reading (`splitting/finish.rs`, `ruled`) already takes the kind.
What the split shares with the Boolean, and what answers for a round
cylinder alone today, is in `chord_join.rs`:

- `section_reach`, the face's axial range that the section's pose is levered
  by, as a cylinder's;
- `wall_chart`, the ring lane's frame and radius. Its area `−∮v du` is read
  on the chart, which the elliptic wall shares with its round image
  (`geom_brep::RoundWall`).

**The oracle to build first is the shear twin**, in the shared test
support: a shear along the sketch plane keeps volume and keeps planes plane,
and takes a post extruded along a leaning vector to the upright one. So a
leaned post cut by a plane or a box is the upright post cut by the sheared
one, which the round lanes build today.

## Done when

An elliptic post and a leaned obround split by a square, a leaning, an axial
and a tangent plane, and by one in the band, each hold their closed forms,
and the two halves sum to the whole. The PR body lists each opened arm by
name with what it answers or refuses, and gives a cut's cost beside its round
twin's, in counts of work.
