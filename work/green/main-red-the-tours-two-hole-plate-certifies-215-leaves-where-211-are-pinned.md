---
id: main-red-the-tours-two-hole-plate-certifies-215-leaves-where-211-are-pinned
kind: issue
title: main red: the tour's two-hole plate study certifies 215 of its 512 leaves where 211 are pinned, which fails the demos job
status: open
opened: 2026-12-24
priority: P2
cost: E
---

`demo-tour`'s `eps_regression::certified_cells_run_green_at_default_eps`
fails on main: `demos/tour/src/tolerance.rs` pins the first drive at
`(211, 301)` certified and refused leaves at 512, and it reads `(215, 297)`.
More leaves certify, 95.6683% of the mass where the header quotes 94.9%. The
`demos (tour + wild)` job fails with it, so `gate ok` does too on any PR that
selects that job.

It is main's. Two PRs read the same counts: PR 10186
(`sectarms/side-end-one-ladder`, CI run 51544054766) and PR 10404
(`lathe/oblique-lines`, CI run 51550605872). PR 10404 changes only
`Extrusion::Vector`'s arm of the extrude and its texts, and the plate is
extruded by a depth.

Not bisected. The job passed on PR 10186's head of 05:34 UTC on 2026-12-24
(run 51518910388) and failed on its head of 08:18, which had merged main in
between. PR 10346, merged at 07:08, is a suspect: it certifies more boxes, by
asking whether a line lies on a plane at the line's two ends.

## Owed

The new counts with their cause, and the header's own numbers measured again
with them (the leaf counts, 94.9% of the mass, the masses held, violated and
unresolved, and the hull's padding at 211 leaves), which only a run of the
cell gives.
