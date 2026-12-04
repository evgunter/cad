---
id: main-red-a-true-rulings-escalation-window-is-missed-again-at-1e-12
kind: issue
title: Main red (eps 1e-12): geom-brep's a_true_ruling_keeps_the_closed_form_on_both_nappes no longer escalates pcurve_envelope in its re-pinned window
status: closed
opened: 2026-12-01
priority: P1
cost: E
closed: 2026-12-03
pr: 8085
---


Found by `vgeom/node-failure-site` (PR 7944, whose `.config/nextest.toml`
edit sent its gate to tier `all`) and reproduced on a clean main at
`38e0b80f64`:
`CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p geom-brep -E 'test(a_true_ruling_keeps_the_closed_form_on_both_nappes)'`.

It panics at `crates/geom-brep/src/pcurve_cache/ruling_reading_rows.rs:170`
with "σ 1, φ 1, over (0.5, 40.0): pinned to escalate pcurve_envelope in
(1.05e-12, 1.2e-12) at Interval at ε 1e-12: Ok(())". The read now decides
where the row pins an escalation. This is the window that
`main-red-a-true-rulings-pinned-escalation-window-is-missed-at-1e-12`
re-pinned (closed by PR 7558), and it has moved again. Not bisected; the
first suspects are the frame and rounding merges after PR 7558.

## Closed

Held and filed (PR 8085, GREEN U27). **What moved it again:** PR 7631 (`onehome/mints-g3`, `56610d06aa`). That was bisected on hosted CI, first-parent, from the 11-30 nightly's `aafd028109` (green) to the 12-01 nightly's `05056a4a5b` (red), and 7631's parent `d140bf195a` passes. The move is toward correct: the long span's `Interval` certificate now certifies, where the frame-cost pin wanted an escalation. Nothing was re-pinned. The row is `test_utils::pinned_red::row` at 1e-12 on that panic. Retiring or narrowing the frame-cost pin is `work/onehome/a-true-rulings-long-span-certifies-at-interval-where-its-frame-cost-pin-wants-an-escalation.md` (P2).
