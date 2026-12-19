---
id: a-zero-band-sample-just-past-the-span-start-lies-in-no-composite-window
kind: issue
title: A zero-band sample just past the span start lies in no composite window (seed 0x25648eae9dcc6d3e)
status: open
opened: 2026-12-19
---


`geom-brep` `curve_face::composite::window_rows::random_near_passes_answer_windows_that_hold_what_the_walk_did_not_read`
(`crates/geom-brep/src/curve_face/composite/window_rows.rs:464`) fails its W2 clause on one drawn
case. This happens at origin/main 0f447bee6 with this replay:

```
CAD_FUZZ_SEED=0x25648eae9dcc6d3e CAD_FUZZ_EFFORT=1
1 wrong: case 2 eps 1e-6 offset 3.81556648315577e-7:
  t 0.000010000000000014705 within the zero band is in no window ([], [])
```

The row draws its own ε (`[1e-6, 1e-9]`, line 469), so the session's `CAD_TOLERANCE_EPS` does not
matter; the seed alone reproduces it. The sample is one oracle step past the span's start, inside
the plane's zero band, and the pass returned neither a window nor a found meeting. W2 also accepts a sample within the band of an end. This sample sits `1.47e-17` past `Kε = 1e-5`
from the start, so that clause misses it by a hair: the row's end allowance and the pass's
reading of the start's neighbourhood disagree at the band edge. Which side should move has not been read.

Found while running PR 9599's local suite at ε = 1e-6. It isn't touched by that PR: none of
`curve_face` is in its diff, and the same seed fails at main.
