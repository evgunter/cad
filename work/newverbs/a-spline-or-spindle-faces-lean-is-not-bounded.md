---
id: a-spline-or-spindle-faces-lean-is-not-bounded
kind: issue
title: FaceLean refuses a spline or a spindle face, whose normal nothing bounds over the face
status: open
opened: 2026-12-23
priority: P1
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
the other kinds' is. DR6's two claims need the same bound
(`a-body-is-certified-to-release-along-a-pull-direction.md`): without it
no body with such a face is shown to release, and no such face to have a
draft. `docs/DRAFT-DESIGN.md` discloses it.
