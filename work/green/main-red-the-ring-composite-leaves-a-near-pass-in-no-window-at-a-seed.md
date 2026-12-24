---
id: main-red-the-ring-composite-leaves-a-near-pass-in-no-window-at-a-seed
kind: issue
title: Main red at a fuzz seed: the ring composite answers no window for a parameter within the zero band
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P2
cost: E
---

`geom-brep curve_face::composite::window_rows::random_near_passes_answer_windows_that_hold_what_the_walk_did_not_read`
(`crates/geom-brep/src/curve_face/composite/window_rows.rs:555`) fails
with `CAD_FUZZ_SEED=0x309e851f1e2bd8bc CAD_FUZZ_EFFORT=1`:

    case 1 eps 1e-6 offset -4.856620779805354e-8: t 0.9999933333333333 within the zero band is in no window ([], [])

Reproduced on a clean main (`2bb9fd29fc`) at ε = 1e-12 by the probe
https://github.com/evgunter/cad/actions/runs/51338360866, with the same
message as the pull request's run. First
seen on PR 10065 (run 51325867389).

The composite answers no crossing and no window, and the row's own
reading finds a parameter near the span's end (`t = 0.99999`) within the
zero band of the surface: a near pass that nothing reports. Whether the
walk drops the span's last piece or the row reads past what the walk
promises there is not looked into.

## 2026-12-23: a second seed (SCALAR, PR 10129's run)

On a clean main (`b377fe3537b`) at ε = 1e-12, `CAD_FUZZ_SEED=0x1181cd9585cc6986 CAD_FUZZ_EFFORT=1`:

    case 8 eps 1e-6 offset 4.0463462730826546e-7: t 0.9999833333333333 within the zero band is in no window ([], [])

The parameter is near the span's end again, and the offset is on the other side.

## Closed (2026-12-24, tracker clean-up): merged into `a-near-pass-at-a-spans-end-answers-no-window-at-one-seed`

The same fuzz row fails the same way: a sample within the zero band near a span's end lies in no window. The seed is carried there.
