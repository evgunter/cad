---
id: three-kinds-of-edge-keep-a-splines-fitted-slope-with-no-error
kind: issue
title: Three kinds of edge keep a spline's fitted slope as their direction with no error charged
status: open
opened: 2026-12-28
priority: P2
cost: M
---

Found by reading PR 11070 (EMBEDGATE, 2026-12-28). It reads a spline edge's
direction off its two faces, with an error, and its docs name the kinds that
cannot say one. There the spline's own slope stands, and no error goes with it.
A spline's certificate bounds where it lies and says nothing of its slope. Main
reads every spline edge so.

| The edge | What the slope decides | Known |
|---|---|---|
| Both its sides are on one surface (`ground::edge_direction`, `f == g`) | Where one smooth sheet is divided in two | By reading, harmless to first order: the two parts have one tangent plane, whatever the line between them. No body was built. |
| Its two faces are described as tangent along it, or their join is left open (`ground::kind_is_silent`) | Where two sheets that share a tangent plane there meet | By reading, the same to first order. To second order the two sheets bend apart by where the line runs, and that was not worked out. No body was built. |
| It ends at a cone's apex, between two faces of one cone | Where round the cone's axis it leaves | The half of the cone was wrong too, and is mended (EMBEDGATE, PRs 12063 and 12099). What is left is [a row of its own](../embedgate/a-spline-seams-slope-says-where-round-the-axis-it-leaves-an-apex.md); no wrong answer is known. |

A spline face beside the edge is a fourth kind, and is PR 11499's.

## Done when

The first two have a body or an argument each, and the second's argument covers
the bend. The third is done when its own row is.
