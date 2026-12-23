---
id: a-spline-or-spindle-faces-lean-is-not-bounded
kind: issue
title: FaceLean refuses a spline or a spindle face, whose normal nothing bounds over the face
status: open
opened: 2026-12-23
priority: P2
cost: M
---

`topo::query::face_lean` (`crates/topo/src/lean.rs`, `face_lean`) reads
the normal of a plane, a cylinder, a cone, a sphere and a torus over a
whole face. A spindle, a spline and an approximated face answer
`LeanUnread::Kind`, so `GeomPred::FaceLean` refuses a selection that
reaches one. A lofted wall is a spline whatever its sections, so a
drafted boss built as a loft is out of its reach. The way round is to ask
the surface kind first, which leaves such faces out rather than answering
for them.

## Owed

A bound on the sine of the normal against a direction over the face, for
each of the two families, with its displacement read to second order as
the other kinds' is. DR6's moldability checker needs the same bound
(`a-body-is-certified-to-release-along-a-pull-direction.md`), so the two
want one home.

## Found on the way

A cone's sine is loose where the face holds the apex: it is then the
greatest over every ruling of the nappe rather than over the face's own.
A partial cone face that reaches its apex can read undecided, and refuse,
where its own rulings all lean one way.
