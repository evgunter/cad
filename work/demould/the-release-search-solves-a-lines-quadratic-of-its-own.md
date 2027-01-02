---
id: the-release-search-solves-a-lines-quadratic-of-its-own
kind: issue
title: release.rs solves a line's crossings of a quadric beside geom_brep's line_quadric door
status: open
opened: 2026-12-26
priority: P1
cost: M
---

`along`, `roots` and `misses` (`crates/topo/src/release.rs`) write the
equation of a plane, a cylinder, a cone and a sphere along a line, and
solve it, beside `geom_brep::curve_face::line_quadric`, whose torus door
the same `roots` calls.

That module has no door that answers what they ask. `line_quadric_roots`
takes any surface, and is built for tests alone. The three that ship,
`line_wall_roots`, `line_sphere_roots` and `line_cone_roots`, each read a
stated run of the line, decide a pose first, and refuse a line that grazes
or passes an apex within K·ε. The search asks about the whole line, wants
the roots wherever they are certain, however near a graze, and tries many
lines of which most show nothing, so each would leave its rungs' decisions
on the record for a line that was only tried.

## Owed

One home for the equation. The three quadratics there (`wall_quadratic`,
`sphere_quadratic`, `line_cone_quadratic`) give a `Centred` that both
readings could solve from. They are private to `curve_face` and centred on
a run, so opening them means a constructor for the whole line.
