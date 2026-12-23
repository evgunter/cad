---
id: a-spheres-corner-of-two-shared-circle-arcs-one-conic-cannot-confirm-is-read-by-no-run
kind: issue
title: A sphere's corner of two shared circle arcs at a straight angle that one_conic does not confirm (at Interval, bracketed frames) was read by no run, and is read as one off the poles since shared_run
status: closed
closed: 2026-12-23
pr: 9827
branch: embed/section-run-through-junction
opened: 2026-12-08
priority: P3
cost: M
refs: [a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run]
---

## Finding

By inspection, from `embedchart/periodic-both-shared` (PR 8747). Its sweep
listed this case as unsearched, and review B asked for it to be scheduled.

`reading_in`'s both-shared arm reads two shared conic arcs at a straight
angle as one run on a chart with no periodic axis, and on a cylinder
(`ruled_run`, a cylinder's and since PR 8806 a cone's). A sphere's chart has a periodic azimuth and collapses at
its poles, so it gets neither:

- Two arcs of one circle confirmed one conic are `Reading::Conic`, which is
  unaffected.
- Where `one_conic` does not confirm them, the corner has no reading at any
  depth and the face is `Structural` there. At `Interval` this happens
  whenever the lifted frames are brackets (`one_conic`'s lifted arm reads
  `one_value`), as on the cylinder's wall-and-cap witness. It also happens
  for two different circles tangent at the vertex.
- The partner, which reads the corner, is then stuck against it
  (`unsigned_against`).

PR 8747's row `two_shared_conic_arcs_on_a_spheres_chart_are_given_no_run`
pins the typing: two tangent circles on the unit sphere, their projected
rows read by the sphere.

**No measured body is known to refuse here.** First step: build a sphere
cut so two shared circle arcs meet off its poles (a ball split through a
seam circle at a tilt), and measure it at `Interval` through the census
door.

What a fix needs is the `apart` premise on a sphere's chart, away from the
poles (`chart_regular`): a circle's projected row moves `u` monotonely over
less than a turn only where the circle does not wind round the axis. The
cylinder's argument (each conic meets each ruling once) does not carry
over as it stands.

## 2026-12-22: read since `embed/section-run-through-junction`

The run through a straight angle of two shared edges is now read on any
chart where each edge reaches under a turn (`shared_run`, which replaced
`ruled_run`), off a sphere's poles. That settles this row's corner at the
presentation: two circles tangent at the vertex are read as one run, at
point enclosures and at fine brackets
(`presentation_rows::sphere_run_rows`, which replaces the row that pinned
the typing). `apart`'s premise is asked of each edge's own row, so "a
circle that does not wind round the axis" need not be argued by kind.

**Closed on that.** No body was ever known to reach this corner with two
circles, and none was built: the first step above (a ball split through a
seam circle at a tilt, at `Interval`, through the census door) is not
done, and nothing is known to refuse there. Bodies that do reach a
sphere's corner of two shared edges, by section splines, are the slow rows
of `sweep::all germ_sphere_torus_placements`.
