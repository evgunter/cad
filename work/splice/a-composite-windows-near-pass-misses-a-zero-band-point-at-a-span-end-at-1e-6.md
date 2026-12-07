---
id: a-composite-windows-near-pass-misses-a-zero-band-point-at-a-span-end-at-1e-6
kind: issue
title: a random near pass of the composite curve-face window rows finds a point within the zero band in no window, at eps 1e-6, near the span's end
status: open
opened: 2026-12-07
---


## Finding

Found by EMBED's lane `embed/tier3-keeps-no-run` (2026-12-07), running
the geom-brep suite at the default ε on its head; the fuzzer is not on
that unit's ground, and the seed reproduces on the stacked base
(`embed/contact-depth` ⊕ `embed/near-run`, `59c98a4020`) with no part
of that unit's deletion in it.

`geom-brep curve_face::composite::window_rows::random_near_passes_answer_windows_that_hold_what_the_walk_did_not_read`
(`crates/geom-brep/src/curve_face/composite/window_rows.rs`, the
assertion at about line 555) is red at

    CAD_FUZZ_SEED=0xb9985ebd3df98bf7 CAD_FUZZ_EFFORT=1

with one wrong case:

    case 9 eps 1e-6 offset 4.3804112123546797e-7: t 0.9999866666666667 within the zero band is in no window ([], [])

A parameter 1.3e-5 short of the span's end, inside the zero band, is in
none of the windows the near pass answers (both lists empty). Red if a
window reading drops a near point at a span end; whether the window or
the row's "within the zero band" reading is wrong is the owner's to
decide. Pin the seed as a deterministic row beside the fix.
