---
id: a-runs-end-rule-reads-its-roots-height-before-its-end-so-a-root-decided-nowhere-escalates
kind: unit
title: The end rule reads a root's own height, zero by construction, before the end that decides the run, so over a box a tube's finish escalates on a reading its answer never uses
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
branch: boxfinish/a-tubes-end-run-over-a-box
refs: [delete-the-box-scalar-sweep-leaf-switch, an-indeterminate-torus-margin-builds-forms-of-a-thousand-terms-and-proves-nothing]
---


Found by the deletion of the box-scalar leaf switch
(`delete-the-box-scalar-sweep-leaf-switch`): `tube_arc` and
`hollow_tube_elbow` with one variable boxed at ± ε/16 certify in one leaf
on main, and escalate at the tube's own node once the finish runs there.

## Which reading (measured)

Check 10's aimed ray asks whether its root on a torus wall lies in the
face (`side_reader::aimed_ray`, `solid_contain::root_held`,
`torus_region`'s `contains`). The walk poses each edge circle of the face
against the plane of its leg (`OnSurface::meet`, `co_surface`,
`curve_face::cross`), a **circle against a plane**; no torus distance is
read. The end rule then reads the arc of the edge's carrier from the
crossing to each end of the edge
(`carrier_distance::run_within_reading`), and that reads its two ends in
ascending order of parameter.

One of the two is the crossing itself. Its height above the plane is zero
by construction, and it is read by evaluating the circle at the root's
enclosure: 2.4e-8 to 4.2e-8 rad wide at ± ε/16, a height of
`±1.07e-9` to `±1.46e-9` m, in the band's gap. The other is the edge's
end, 0.7 to 2.5 m off the plane, and it alone decides the run `Off`.

Every run of both bodies has that shape: 64 of 64 on the solid tube, 128
of 128 on the hollow one. Where the crossing's parameter is the lesser,
its undecided height is on the log before the end answers; where it is
the greater, the end answers first and the height is never read. So the
same geometry escalates or not by the direction its edge's parameter
runs, which `[intrinsic.contingent]` rules out.

| boxed, half-width | scalar | escalations, all `curve_face_end_run_at` |
|---|---|---|
| tube radius, ε/16 | `Sym<Interval>` | 18 |
| tube radius, ε to 1e-6 | `Sym<Interval>` | 32 |
| tube radius, 1e-5 | `Sym<Interval>` | 0 |
| major radius, ε to 1e-6 | `Sym<Interval>` | 32 |
| any one, ε/16 | `Interval` | 32 (48 on the hollow tube) |

`f64` escalates nothing.

## Reproduced on main

`sweep::tube_along_arc` (R 2, r 0.5, one radian) and `topo::take`, no
document and no deletion: 18 escalations at ± ε/16 and 32 at ± 1e-6 at
`Sym<Interval>`; 32 at ± ε/16 at `Interval`, in 0.13 s.

At ± 1e-4 on either radius (and ± 3e-5 on the tube's) the door itself
refuses at `pcurve_torus_chart_incident`, on main as on the deletion, so
that width never reaches a finish. It is
`a-torus-reader-takes-the-distance-from-the-axis-less-the-major-radius-inside-its-root`'s
ground, and not this row's.

## Prototype (measured, not landed)

The run's end read before its root, so that an end decided off answers
and the root is never asked:

- the tube door's finish logs no escalation at `Sym<Interval>`: the tube's
  radius at ± ε/16, ± 1e-6 and ± 1e-5, the major radius and the window's
  end at ± 1e-6, all four at ± ε/16, and the hollow tube's wall at ± ε/16;
- on the deletion, `tube_arc` (`#v3`, `#all4`) and `hollow_tube_elbow`
  (`#all5`, `#v0`) certify in one leaf at ± ε/16;
- a pin of radius 0.5 ± 1e-4 turned an eighth of a turn about x beside a
  cube (`boxfinish/a-turned-pins-census-over-a-real-box` found it) goes
  from 80 of these escalations to none: each of its runs too has its end
  decided off, 0.29 m from the plane.

No run measured here has its end on the plane, where the root's own
height would still be read.
