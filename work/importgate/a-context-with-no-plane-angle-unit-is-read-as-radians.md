---
id: a-context-with-no-plane-angle-unit-is-read-as-radians
kind: issue
title: step-import: a file whose representation context states no plane-angle unit has its cones' half-angles read as radians, with no refusal and no record
status: closed
opened: 2026-12-25
closed: 2026-12-26
pr: 11366
priority: P3
cost: E
---


Found by inspection in a code-quality scan; not run.

## What

`resolve_units_and_uncertainty` (`crates/step-import/src/entities.rs`)
refuses a governing context without a length unit ("a representation
context without a length unit"). It has no such check for the plane
angle: where no context states one it ends in
`angle_scale.map_or_else(Scale::one, …)`, which is radians. Where one of
two governing contexts states degrees and the other states nothing, the
second one's angles are read in degrees.

One slot reads the scale: a `CONICAL_SURFACE`'s `semi_angle`, through
`Resolver::as_angle`. So a file in degrees that leaves the unit out has
its cones read at the wrong angle.

## How far it reaches

Mostly to a refusal in the wrong words. A `semi_angle` of 45 or 30 read
as radians is outside `(0, π/2)` and refuses as a bad half-angle, which
blames the cone and not the missing unit. Below 1.57 degrees it is a
valid half-angle and the cone is another cone; the vertices and rims the
file states on it should then refuse at adoption, unless they lie within
the file's band of it. So a wrong body is not shown here, only a reading
the file never stated and a refusal that points elsewhere.

## What would close it

Refuse typed at `Resolver::as_angle` where the file states no plane-angle
unit, naming the context, so a file that states no angle still imports.
A row on a cone file with the unit taken out of its context's list.

Not checked: whether a corpus file with a cone states no plane-angle
unit and imports today by this default.

- 2026-12-26 — Closed by PR 11366: a cone's half-angle refuses where its own context states no plane-angle unit, naming the context, and a file that states no angle still imports. No corpus file relied on the default: the suite's results did not move.
