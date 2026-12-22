---
id: a-near-parts-length-does-not-say-which-part-of-the-band-it-lies-in
kind: issue
title: NearPart::length is a bound from above that stops refining once inside the band, so a refusal cannot tell a Zero no tie states from a part in band
status: open
opened: 2026-12-20
priority: P3
cost: E
---


Found by designer B of the census-and-question fork (`[ev]` PR 9621,
2026-12-20; `round-1/B.md` on
`analysis/design-fork/one-number-read-by-the-census-and-the-question`).

`NearPart::length` (`clearance.rs`) is "a distance from above of the
stranger's least, not the least itself", and the part ask stops
refining once that bound is inside the band. On the L body of
`near_run_bodies/rows.rs` (ε 1e-9) it reads about 1e-8, where the part
stands about 1e-11 over the other face.

So the refusal cannot say which part of the band its part lies in. It
cannot tell a meeting no tie states (decided within ε: the op owes a
record or a shared key) from a part merely in the band (the model's
lever: lengthen the arm, or open the angle). `[verdicts]` lets a
reading ask which part of the band a length lies in, and
`[topology.census]` draws the same line for the census.

Fix: where the refusal is raised, refine the bound until it decides
against ε as well as the band, and let the refusal's words say which.
Cheap to reverse; no design question (B's report says so).
(EMBED orchestrator)
