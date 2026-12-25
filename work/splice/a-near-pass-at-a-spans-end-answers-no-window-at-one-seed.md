---
id: a-near-pass-at-a-spans-end-answers-no-window-at-one-seed
kind: issue
title: The ring composite's window fuzz fails at four seeds: a near pass within the zero band near a span's end is in no window
status: open
opened: 2026-12-23
priority: P2
cost: E
---


Found by SECT's `sect/projected-certificate-cost` lane (2026-12-23) in an
ε 1e-12 run. The row draws its own seed and its bands are its own, so the
ε has no part in it. It fails alike on main at `78c52f2e5`:

```
CAD_FUZZ_SEED=0x869513d806ea5a88 CAD_FUZZ_EFFORT=1 \
  cargo nextest run -p geom-brep --lib \
  -E 'test(random_near_passes_answer_windows)'

case 7 eps 1e-6 offset 6.989791589932182e-8: t 0.00001333333333334079
within the zero band is in no window ([], [])
```

The row is
`random_near_passes_answer_windows_that_hold_what_the_walk_did_not_read`
(`crates/geom-brep/src/curve_face/composite/window_rows.rs`), its W2: a
sample within the zero band of the plane lies in a window, or beside a
found meeting or an end. Here the carrier comes within the band just
inside the span's start, and the walk answers no meeting and no window.

Not known: whether the walk is owed a window there, or the row's own
allowance for an end (`at_end`, twice the band's outer edge in metres) is
too narrow for a carrier that leaves the start this slowly. What closing
it takes: decide that at this seed, then the fix and the seed as a fixed
case.

## Merged from `main-red-the-ring-composite-leaves-a-near-pass-in-no-window-at-a-seed` (2026-12-24, tracker clean-up)

A second seed, `CAD_FUZZ_SEED=0x309e851f1e2bd8bc CAD_FUZZ_EFFORT=1`, on the same row, here near the span's end and not its start:

    case 1 eps 1e-6 offset -4.856620779805354e-8: t 0.9999933333333333 within the zero band is in no window ([], [])

Reproduced on main `2bb9fd29fc` at ε = 1e-12 (https://github.com/evgunter/cad/actions/runs/51338360866); first seen on PR 10065. Fix both seeds as cases.

## A third seed (SCALAR, 2026-12-23, PR 10129's run)

On main `b377fe3537b` at ε = 1e-12, `CAD_FUZZ_SEED=0x1181cd9585cc6986 CAD_FUZZ_EFFORT=1`, near the span's end again, with the offset on the other side:

    case 8 eps 1e-6 offset 4.0463462730826546e-7: t 0.9999833333333333 within the zero band is in no window ([], [])

## A fourth seed (2026-12-24)

Found by SECT's `sect/span-speeds-held` lane, and alike without its change,
at `e69555605f`: `CAD_FUZZ_SEED=0xa94e5ce42496213a CAD_FUZZ_EFFORT=1`, near
the span's end:

    case 0 eps 1e-6 offset 2.3623483615178387e-7: t 0.9992166666666666 within the zero band is in no window ([], [])
