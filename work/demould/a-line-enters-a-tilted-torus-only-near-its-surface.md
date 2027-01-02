---
id: a-line-enters-a-tilted-torus-only-near-its-surface
kind: issue
title: The point where an undercut's line enters a torus can be 0.28ε off the surface
status: open
opened: 2026-12-27
priority: P3
cost: E
parent: a-body-is-certified-to-release-along-a-pull-direction
---

`topo::Undercut::to` is on its face's surface to within ε on a torus, and
exactly on any other surface. `roots` (`crates/topo/src/release.rs`) takes
the roots that `roots_about` does not tell from
`geom_brep::curve_face::line_quadric::line_torus_roots`, which reads the
odd part of its quartic as zero within the band. Drawn lines near tangent to
a torus showed a point up to 0.28ε off it at `f64`, at sizes up to 1e3. No
answer turned on it: the point is read as inside its face within ε, and the
line's length is the root's.

That is so of a torus that leans well off the pull, and of one near the
pull too: there `roots_about` closes on the root, but it gives up on a line
near tangent, or one that is outside the tube where it crosses the middle
plane by no more than the tilt can make up.

## Owed

The root closed on the surface, as `roots_about` does, before the line is
read against the faces between its ends. The row is one that asks how far
`to` is from the torus.
