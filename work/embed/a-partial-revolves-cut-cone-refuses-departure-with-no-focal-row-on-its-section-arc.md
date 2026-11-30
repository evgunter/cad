---
id: a-partial-revolves-cut-cone-refuses-departure-with-no-focal-row-on-its-section-arc
kind: issue
title: A partial revolve's frustum cut by a tilted plane refuses Departure after about 35,000 splits: its section arc on the cone is no focal row, so nothing of the cone's readings is reached
status: open
opened: 2026-11-30
priority: P1
cost: M
---



## Finding

From `embed/cone-image` (2026-11-30), measured on the landing branch at
`c4b7aaf991` with that unit merged; not traced.

**The bodies.** The profile `(0,0) (0.7,0) (0.31,0.9) (0,0.9)` revolved
about `y` by `Revolution::Partial(θ)`, θ = 1.2, 2.5, 4.0 and 5.5, then
split by `topo::splitting::split` with the plane through `(0, q, 0)`
whose normal is `y` tilted `phi` toward azimuth `psi`: `(q, phi, psi)`
= `(0.43, 0.3, 0.7)` both sides, `(0.43, 0.3, 0.0)` above,
`(0.86, 0.3, 0.7)` below. Sixteen bodies; all build, each with one cone
face and 5 or 6 faces.

**What they read.** All sixteen refuse
`Uncertified { Departure }` across an edge at `f64`, after about 35,000
splits each (e.g. θ = 1.2, the first cut: pair `1v1`/`7v3` across
`Edge(8v1)`, 24,427 cells discharged, 35,018 splits, 50 certified).
They are valid bodies.

**As far as it is known.** Nothing of a cone's section readings is
reached: a counter at the focal extent (`row_of`), at the line's corner
and at the focal form read 0 on every one, where a full revolve's cut
cone reads the extent once per face. So the section arc's row on a
partial revolve's cone is not a `FocalSection` image
(`geom_brep::Pcurve`); which image it is, and which pair and exit
refuse, were not printed.

**Band P1**: an everyday body (a wedge of a frustum, cut) the
certificate refuses; and if the arc is minted as another image kind on
a partial revolve than on a full one, that is one logic spelled twice.

## What a fix needs

The trace first: the section arc's pcurve kind and carrier on the cone
face, the refusing pair's two presentations and their exits. If the arc
is a `Projected` or fitted image, either the mint gives it the focal
row a full revolve's gets, or the row
`curved-presentation-reads-plane-and-cylinder-images-only` takes it.
