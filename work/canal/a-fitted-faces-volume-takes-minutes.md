---
id: a-fitted-faces-volume-takes-minutes
kind: issue
title: The volume of a body with a fitted face takes 30 to 190 s at 1e-6, against 0.3 s for the same face as a plain spline
status: dispatched
opened: 2026-12-24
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

## Done when

A fitted face costs what its fit costs as a plain spline, and what is left
is accounted for.
