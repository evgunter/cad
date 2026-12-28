---
id: a-spline-sheet-caps-no-arm-of-a-side-read-beside-a-line
kind: issue
title: A spline face of the other operand puts no cap on how far out a side beside a line is read
status: open
opened: 2026-12-28
priority: P2
cost: E
---

A side beside a line is read no farther out than the faces there bend (`boolean::join`, `within_the_bends`), since a
wall and a copy of it moved by `d` turn from each other by `d/R`. A spline face of the other operand puts no cap on it:
its bend is at a chart point, and the reading has the faces near the point and no chart point of theirs. The face asked
about caps it where it is no spline, and a spline one reads no side at all.

So what is left is a flat or gently bent face beside a tightly bent spline wall. No document is known. A lofted cylinder
met with its copy, moved or not, refuses `ShellWitnessExhausted` before this is asked, and did before PR 11872.

`geom_brep::chart_curvature_arm` reads the arm where the chart point is at hand
(`spline_held_normal` has it).

**Done when** the spline sheet's bend caps the reading.
