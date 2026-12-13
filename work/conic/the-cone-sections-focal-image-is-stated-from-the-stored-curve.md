---
id: the-cone-sections-focal-image-is-stated-from-the-stored-curve
kind: unit
title: the cone section's focal image (its slant channel and the envelope lemma's v0 arm) is stated from the stored curve, not the derived centre
status: dispatched
opened: 2026-12-13
priority: P1
cost: M
branch: conic/chart-focal
parent: the-cone-sections-chart-image-and-its-kin-are-stated-from-the-conics-centre
---


Cut by the CONIC orchestrator on 2026-12-13 from `the-cone-sections-chart-image-and-its-kin-are-stated-from-the-conics-centre`, whose PR (9152) states the plane image from the stored curve and leaves the cone's `FocalSection` image as it was, so its review could start on a frozen head. Measured by that lane: on near-parabolic `plane_cone_section` arcs that lie on the cone to ≤1.22e-16 m, the focal image refuses on check 3 from a = 4.2e4 at ε 1e-12 and from 4.2e7 at ε 1e-9: false refusals, traced to its centre-form slant channel and the v0 arm of its envelope lemma. Restating them changes the public `FocalImage` (about 20 struct literals in topo tests) and the lemma. Also narrows `work/pcert/the-cone-sections-image-is-built-from-its-derived-centre.md`.

Settles when the focal image is stated from the stored curve and those arcs certify (or refuse for a reason traced to something else, named) at every size to the edge certificate's limit at both ε, each judged against a 60-digit oracle.
