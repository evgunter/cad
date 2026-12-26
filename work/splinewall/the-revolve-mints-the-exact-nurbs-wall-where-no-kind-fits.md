---
id: the-revolve-mints-the-exact-nurbs-wall-where-no-kind-fits
kind: unit
title: The revolve mints the exact rational NURBS wall of revolution where no kind fits: an ellipse arc off its axis or tilted, and a spline meridian
status: parked
opened: 2026-11-22
priority: P1
cost: H
parent: an-ovoid-cannot-be-authored
blocked_on: [profile-validation-reads-an-ellipse-arcs-pairs-on-the-planar-reader]
design: true
---



Part 3's revolve door (`an-ovoid-cannot-be-authored`, Ev PR 7289). The
ruled sentence is `docs/DESIGN.md` `[surfaces]`: "a wall swept from a
profile segment with no kind of its own is the exact rational `Nurbs`
surface, never an `Approx`". For the revolve that is an ellipse arc off
its axis or not aligned with it (a quartic of revolution), and a spline
meridian.

## What is true when it is done

- `sweep::revolve` mints, where OVOID's
  `the-revolve-mints-a-spheroid-from-an-ellipse-arc-centred-on-its-axis`
  refuses naming this unit, the exact rational NURBS wall of
  revolution of the meridian, built once over a rational planar curve
  so a spline meridian reuses it when
  `a-profile-segment-is-a-rational-spline-and-the-nurbs-legs-lower-to-it`
  lands.
- A meridian end on the axis builds its pole row as exactly one point,
  every control point the stored pole bit for bit (`[surfaces]`, PR
  7287: "a constructor that decides such a side collapsed at its band
  builds it exactly one point"). This unit relies on that sentence; the
  readers' half is CHARTTAIL's.
- Full and partial revolves of an off-axis ellipse arc build and are at
  rest at every lane scalar.

## The open question (why `design: true`)

Into how many walls a turn is cut, and on what net. Every other full revolve
mints one wall for each run of the profile, closed on a seam. The one full
turn that works at every stage today is four quarter walls, and
`[topology.conventions]` cuts a wall where its net is not C¹. What each
construction does is in
`measure-what-an-exact-nurbs-wall-of-revolution-does-today`, "Result".
Weighed by two designers (`analysis/design-fork/how-a-nurbs-wall-goes-round`),
and the answer goes to Ev.

## Rows and ground

- What an egg needs past this door is what
  `the-egg-and-the-elliptic-prism-meet-the-bar` waits on.
- Crosses LATHE (`revolve/*`), NURBS. Announce on LATHE's and SPLICE's
  logs.
- Review: **dual**. Difficulty **H**.
