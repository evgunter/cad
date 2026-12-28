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

## One wall for each run, at any angle

A NURBS wall goes round the turn as every other revolved wall does: one wall
for each run, closed on one seam at a full turn, and the seam ends at the pole
where the profile meets the axis. The net is written with no joint that needs
a cut. Both designers came to this
(`analysis/design-fork/how-a-nurbs-wall-goes-round`), and it applies what Ev
has ruled: one band and one wrap edge (PR 6014), and one wall for a lofted arc
however wide (PR 10406).

- **One function writes a circular arc of any angle as such a row**, and the
  loft's sections call it too
  (`work/lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections.md`
  owes them the same).
- **Which net**, today's means: the quartic in equal spans, **four for a full
  turn**, C¹ at its knots and across the seam. Each span is a quadratic arc
  raised by the factor `1 + 2(1 − c)·t(1 − t)`, `c` the cosine of half the
  span's angle. Its least weight is 0.943. Of the seven measured on
  `splinewall/ovoid-probe` (`613f38050d`) it alone rests in memory, meets its
  volume target and cuts across its seam. Its knots must be dyadic: with three
  spans a cut through the axis refuses
  (`a-rational-wall-whose-knots-round-a-lap-on-has-no-volume-across-its-seam`).
  The cubic is faster in a cut (17 s for 27, 29 for 42) and refuses at rest in
  memory with no image of its rims, untraced. The quintics' volumes run out of
  budget. No face depends on the net.
- **A full turn with a pole refuses at rest today**
  (`a-closed-collapsed-side-has-no-turn-or-side-reading`). Until that lands the
  door refuses it typed and names the row. It never cuts the wall into quarters
  instead, since an author's selections would then break when it became one.

## Rows and ground

- What an egg needs past this door is what
  `the-egg-and-the-elliptic-prism-meet-the-bar` waits on.
- Crosses LATHE (`revolve/*`), NURBS. Announce on LATHE's and SPLICE's
  logs.
- Review: **dual**. Difficulty **H**.
