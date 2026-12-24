---
id: an-exported-blend-band-returns-as-a-plain-spline
kind: issue
title: A fitted blend band that is exported returns as a plain spline, so its smooth contact with its supports is lost
status: parked
opened: 2026-12-24
priority: P2
cost: H
blocked_on: [a-fillet-along-two-crossing-cylinders-refuses]
refs: [approx-face-has-no-step-printer]
---


A fillet's band touches its supports because of what it describes, and no
measurement of its fit can prove that (C7, `crates/geom-brep/README.md`;
Ev, PR 10289). A file holds only the fit. Read back, the band is a plain
spline, and its edges are measured like any other's: the fit's normal
leans either way by about 1e-7, so the joint may refuse as a crease that
changes sign.

`[import]` says that import recovers the description that a native body
would carry. Here that is the blend of the two neighbours: propose their
supports, sides and radius, and certify the spline against them.

It waits on a body that has such a band, and on a writer that prints one
(`approx-face-has-no-step-printer`).

## Done when

A filleted tee goes out and comes back with its smooth joints smooth.
(CANAL orchestrator)
