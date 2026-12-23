---
id: a-runs-end-rule-reads-its-roots-height-before-its-end-so-a-root-decided-nowhere-escalates
kind: unit
title: The end rule reads a root's own height, zero by construction, before the end that decides the run, so over a box a tube's finish escalates on a reading its answer never uses
status: closed
opened: 2026-12-23
priority: P1
cost: M
branch: boxfinish/a-tubes-end-run-over-a-box
refs: [delete-the-box-scalar-sweep-leaf-switch, an-indeterminate-torus-margin-builds-forms-of-a-thousand-terms-and-proves-nothing]
closed: 2026-12-23
pr: 9953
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

## The same cause on a pin

A pin of radius `0.5 ± 1e-4` and height 2, turned an eighth of a turn
about x beside a unit cube whose edge crosses it (found and first traced
by `boxfinish/a-turned-pins-census-over-a-real-box`): main certifies its
drive in one leaf, and with the deletion the leaf refuses on 80 of these
readings. There too every run has its end decided off, and the escalating
reading is the root's.

## Why nothing escalated at ± 1e-5

At ± 1e-6 the aimed ray's walk sets some of its paths aside and answers on
another. At ± 3e-6 and ± 1e-5 every path is set aside, on
`bool_torus_region_component`
(`a-torus-meridian-edges-own-circle-is-read-as-a-distance-that-is-zero-so-a-tubes-finish-spends-fifteen-seconds-on-it`),
so the ray reads nothing, every ray after it likewise, and the side reader
takes its last attempt, the body's volume (measured with
`k_stats::door_watch`: the side is answered by attempt 0 at ± 1e-6 and by
attempt 4, past the body's four faces, at ± 1e-5). An abandoned attempt leaves
nothing on the record (`geom_core::k_stats::read_in_turn`), its undecided
readings included, and the answer does not rest on them. Nothing passed in
silence. With the crossing's side read off the axis the ray answers at
every width the door builds.

## Closed (2026-12-23)

`carrier_distance::run_within_reading` asks whether an end of the run is
decided off the surface as one question (`curve_face_end_run_off`,
through the reader door), the end before the root, and the caller says
which is which (`carrier_distance::Run`). Where one end answers, nothing
the other read is on the record; where neither does, the question
escalates once. At a point scalar no answer changes: a run was off where
either end was decided off, and is. Over a box one kind does. The ends
are read as they are held, where before they were ordered first, by their
least and greatest; where one end's enclosure holds the other's, those
are neither end. There about 3 runs in 30,000 random ones, all refused
before, read as not joined, each with its escalation on the record, so no
leaf certifies on one.

On a merge with the deletion, `tube_arc` (`#v3`, `#all4`) and
`hollow_tube_elbow` (`#all5`, `#v0`, `#v3`, `#v4`) certify in one leaf at
± ε/16. The pin above reads none of these undecided; its leaf still
refuses, on `curve_pair_pose_one_curve`, which is that lane's.

What is left: a run whose end lies on the surface still reads its root's
height
(`a-conics-root-is-read-back-against-its-plane-where-the-runs-end-lies-on-it`).
