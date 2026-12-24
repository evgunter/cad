---
id: canal
kind: program
title: CANAL — a fillet or chamfer along an edge where the band has no closed form
status: active
opened: 2026-12-23
group: kernel/sweep/blend
prefix: canal/
tag: (CANAL orchestrator)
paths: [crates/sweep/src/blend/*]
keep_out: [BAND holds the bands that have a closed form and every blend file - run scripts/work.py territory on your branch and announce the seam in the PR where the changes are coupled, the closed-form arms stay the first choice for every pair that has one]
---

**Edges where two cylinders cross cannot be filleted or chamfered.**
Every blend the kernel builds has a closed form: a plane, cylinder,
torus or sphere, whose spine is a line or a circle. Where a pipe tee's
two walls meet, or a cross-hole leaves a shaft, the spine is neither, so
the band has to be a certified approximating surface.
`docs/KERNEL-VERBS.md` calls this the canal-surface general blend
(frontier (f)) and parks it until it has a consumer. These rows are the
consumers, asked for at P0 in chat.

Charter and order: `work/canal/plan.md`; narrative in `work/canal/log.md`.
