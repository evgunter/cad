---
id: a-fitted-faces-volume-takes-minutes
kind: issue
title: The volume of a body with a fitted face takes 30 to 190 s at 1e-6, since a reading collapsed the fit's whole net at each node
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P0
cost: M
branch: canal/fitted-volume
---


Measured by the survey (`canal/survey-probes`, `canal-survey-report.md`), release, ε 1e-6: a revolved body whose cone
face is replaced by a fitted band. One reading of its mass properties
takes 30 s at 525 control points and 189 s at 1734. The same band as a
plain `Nurbs` takes 0.1 to 0.3 s. A finish, a move and a boolean each pay
it again, so every operation on a filleted tee would. Not profiled. Some
of it may be the certificate derived again
(`tier3-approx-regrid-per-face-cost`).

It is a P0 for standing in the way of the filleted tee, and it shows today
on a body with a fitted wall.

## What it was

Not the fitted face, nor its certificate: the fit's own net, stored as a
plain spline, cost the same 35 s. The plain spline that the survey set it
beside was another one, quintic with 37 × 2 control points, where the fit
is bicubic with 75 × 7. At each node of the exact flux rule and each
midpoint of the area rule, a reading collapsed every row of the net and
used four (`PatchGrid::channel`), so a face cost its spans times its rows.

Two changes cured it. Main's own (`PatchGrid::reads`, PR 10212) reads the
rows of the span alone, and took most of it: one reading of a bicubic
75 × 7 face went from about 30 s to 5 to 6 s. PR 10443 shares each `u`
collapse along `v` and reads each derivative bound once a span rectangle:
about 3 s. What is left is linear in the spans and filed
(`work/quad/a-fitted-faces-volume-is-its-area-pass-at-seconds-a-reading.md`).

## Done when

A fitted face costs what its fit costs as a plain spline, and what is left
is accounted for.
