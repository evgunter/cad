---
id: the-rectangle-lanes-area-passes-are-not-in-the-work-they-spend
kind: issue
title: the rectangle lanes' area passes and set-up are not counted in the work a face's call spends
status: closed
closed: 2026-12-26
branch: quad/area-refines
opened: 2026-12-15
priority: P3
cost: E
---


(Found by `sectarms/image-area-cost`, which charges the trimmed lane's
area pass to a call's entry.)

## What

A face lane's call spends what its rounds cost (`Run::stop`,
`crates/geom-brep/src/props/quad/run.rs`), and that is the face's share of
a question's reading (`topo::props::SignCertificate::at_round_zero`). The
rectangle lanes run an area pass on every entry beside their rounds:
`nurbs_patch_face_rounds` (`props/quad/patch.rs`, the
`area_midpoint_taylor` call) and `rational_patch_face`
(`props/quad/rational.rs`, the same rule over `MeasureCells` blocks), at
`AREA_CELLS_PER_SPAN` (`props/quad/area.rs`) cells a span each way, with
their refined nets and hull blocks. None of it is counted:
`patch::composite_round_cost` and `rational::round_cost` count the
rounds' cells only. The trimmed lane's area pass is charged since
`sectarms/image-area-cost` (`Run::charge_entry`, `w_trimmed_area`).

## Measured

`work/quad/the-rectangle-lanes-re-derive-their-area-pass-on-every-window-entry.md`:
on the conic quarter torus's 9 × 9-span walls the area pass took 0.47 s
an entry against round 0's 0.25 s, so the reading counts about a third
of what the face spent.

## Owed

Charge each rectangle lane's area pass (and its set-up, if that is the
same kind of cost) to its entry at a measured weight, as the trimmed
lane's is; or say why the reading may leave it out.

(2026-12-24) Banded P3: the budget under-counts what a rectangle face spends, by about two thirds on the walls measured.

## Closed (2026-12-26, `quad/area-refines`)

A rectangle face's area is charged to the call that reads it, by the same
prices as a trimmed face's (`crates/geom-brep/src/props/quad/area_blocks.rs`, `w_area_cell`, `w_area_hull`), and the
quotient statements that its bounds are read off with it (`W_STATEMENT`). The
set-up of the flux (the refined nets and their hull blocks) stays out of the
price, as every lane's does; that it is paid again on each entry is
`work/perf/quadrature-setup-is-re-derived-per-round-window.md`.
