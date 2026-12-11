---
id: the-revolve-axis-is-not-drawn
kind: issue
title: a revolve's axis is only numbers in Properties: it is not drawn and cannot be picked
status: open
opened: 2026-12-10
priority: P2
cost: M
---

## Finding

`Revolve` on a profile writes `origin x`, `origin y`, `axis heading`
and `revolve angle` rows; the viewport draws the resulting solid and
no axis, and there is no gesture for choosing the axis (an edge of the
profile, a datum axis, a straight edge of a body). To revolve about a
profile edge the author works out its coordinates and heading in
`pi rad` by hand.

## Fix

Draw the axis while the revolve is selected, and offer the profile's
straight segments, datum axes and the world axes as picks for it.
