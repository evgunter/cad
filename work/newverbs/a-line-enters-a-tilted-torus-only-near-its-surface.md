---
id: a-line-enters-a-tilted-torus-only-near-its-surface
kind: issue
title: The point where an undercut's line enters a tilted torus is up to a tenth of ε off the surface
status: open
opened: 2026-12-27
priority: P3
cost: E
parent: a-body-is-certified-to-release-along-a-pull-direction
---

`topo::Undercut::to` is on its face's surface to within ε on a torus, and
exactly on any other surface. `roots` (`crates/topo/src/release.rs`) takes
a torus that leans well off the pull from
`geom_brep::curve_face::line_quadric::line_torus_roots`, which reads the
odd part of its quartic as zero within the band. Drawn solids at
ε = 0.002 showed a point about 0.1ε off a tilted torus. No answer turned on
it: the point is read as inside its face within ε, and the line's length is
the root's.

A torus whose axis is near the pull is not concerned: `roots_about` closes
on the root there.

## Owed

The root closed on the surface, as `roots_about` does, before the line is
read against the faces between its ends. The row is one that asks how far
`to` is from the torus.
