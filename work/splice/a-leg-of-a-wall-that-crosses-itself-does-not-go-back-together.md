---
id: a-leg-of-a-wall-that-crosses-itself-does-not-go-back-together
kind: issue
title: Two parts of one leg refuse to unite where the wall they are cut from crosses itself elsewhere
status: open
priority: P2
opened: 2026-12-29
---

The glue door asks whether a spline surface passes through no point twice
(`crates/topo/src/one_sheet.rs`), and it asks it of the whole net, whatever part of it the
two faces hold (`glue::keep_to_one_sheet`). So two faces that lie together on a part that
crosses nothing refuse where the net crosses itself somewhere else
(`PairRefusalSite::OneSheetUnshown(ComesNear)`).

Seen on `crates/step-import/tests/fixtures/crossed_legs/near.step` and `far.step`, each one
leg of a bar whose legs lean into each other. Each was cut in half through its middle and
the halves united, on main at `cd1be3b16e` and with the gate, release, 1e-9:

| file, axis cut | main | with the gate |
|---|---|---|
| `near.step`, x | 0.1072228116, the leg's own volume | refuses |
| `near.step`, y | 0.1072228116, the leg's own volume | refuses |
| `far.step`, y | 0.2203203721, the leg's own volume | refuses |

No other union of a spline wall was seen to go: PR 12212 has the comparison.

**A cure to weigh**: ask it of the chart rectangle that holds both faces. The proof cuts
rectangles already (`Asked::domain`), and a seam then closes only where the rectangle
spans the axis. What is owed is a certified range of a face in its chart, padded by how
far its edges may stand off the surface.
