---
id: a-run-starting-at-a-join-narrows-a-ulp-short-of-it-and-its-curved-t-takes-a-sliver-of-the-lap-before
kind: issue
title: A run whose columns start at a closed row's join narrows one ulp short of it, so its graph's t reaches a one-ulp sliver of the lap before
status: open
opened: 2026-12-20
priority: P3
cost: E
refs: [net2-rate-box-over-a-one-ulp-stretch-is-wider-than-over-its-superset]
---


## Finding (PR 9647's review, traced 2026-12-20)

In `crates/topo/src/injective.rs`, `narrowed` halves a run's parameters
(`Pieces::params` of its first and last members) toward the columns'
ends. A reviewer of PR 9647 put a run `[62, 63, 0@1]` (the last two
pieces of a lap and the first a lap on) over columns starting at the
join's `u`, on the sphere/torus ring's span. `narrowed` returned
`ta = s₁ − 1 ulp`. `ChartCurve::reduced((ta, tb))` then reads a one-ulp
part of the lap before beside the next lap, and its rate is `[−16, 48]`,
undecided. With the run `[63, 0@1]`, `ta = s₁` exactly and the rate is
`[6, 6]`.

`(ta, tb)` becomes `Graph::t`, and through it `Curved::t` and
`Params::t`. No reader takes a rate over it for a spline row today:
- `face_side_of` reads positions (`sliced`);
- `Curved::psi` is `None` for a `Form::Row`;
- `tied_curve` places by positions (`Image::place`);
- the other rate sites in the file read their own parameters (a wall's,
  a tangent at an edge's end, `join_smooth`).

So no verdict rests on it (P3). It becomes one the day a reader takes a
row's rate over a `Curved`'s `t`. What would close it: a run whose
columns start at a join narrows to the join exactly, or `Curved::t`
carries its laps as a member does (`Lap`).
