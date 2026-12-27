---
id: a-rounded-rim-that-crosses-its-cap-is-refused-as-a-file-that-misses-by-the-edges-length
kind: issue
title: A rounded loft whose rim crosses its cap by 1e-7 m is told that its statements miss each other by up to 0.26 m
status: open
opened: 2026-12-27
priority: P2
cost: M
---


Found by the survey of our own bodies, written to STEP with every real cut to 7
or 8 significant digits, stated at 1e-6 m and read at ε = 1e-9. The files are
good to what they state, and the refusal says that they are not.

## What it says

For `loft` 1 of seed 1 at 7 digits:

```
entity #15: the file's statements miss each other by at least 0.262225494378437 m
(step_import::Reading::EdgeOnDescription), past the band it is read at (its
declared coincidence distance ε_in = 1e-6 m). Recourse: re-export the file
```

The edge is a cap's rim. Its wall's end row has its three poles
−1.7e-7, +1.4e-7 and +4.8e-8 m off the cap's plane, so the file agrees with
itself to 2e-7 m.

## Why

The rounded rim crosses its cap. Along part of it the wall runs past the cap,
and along the rest the wall stops short. `spline_pair`
(`crates/step-import/src/build.rs`) takes the wall's row only where the cap
holds it at the run's band, and here it does not. It then asks for the section
of the plane and the wall, which exists only along the first part.
`on_description` holds the printed rim against that short piece, and the miss it
reports is how far the rim stands from that piece. This is read off the code and
the poles below; the section itself was not printed.

Measured on the rims' poles, each off its cap's plane:

| file | poles off the cap, m | said |
|---|---|---|
| `loft` 1, 7 digits | −1.7e-7, +1.4e-7, +4.8e-8 | a miss of 0.26 m |
| `loft` 15, 7 digits | −3.8e-9, +2.7e-9, +2.7e-9 | a miss of 0.010 m |
| `spline-sweep` 2, 8 digits | −3.0e-9, +4.3e-9, −2.2e-9 | a miss of 0.0099 m |
| `loft` 1, 8 digits | −4.9e-8, −3.7e-8, −2.8e-8 (all short) | the built body is refused |

## How many, and since when

33 of the survey's rounded files at ε = 1e-9 now say a miss of more than 0.1 mm,
and none did on `eb0950bb039`. None of them came back there either: they were
refused by the body's own check, by the edge's certificate or for a section not
built. So nothing that read is lost, and what changed is that the file is
blamed, by a number that is not the file's. None of it is seen at ε = 1e-6,
where the cap holds the row.

**Since PR 11760** (`e70c7683a1c`), on the five files tried there. Before it a
rational rim was taken as the wall's row at the file's band, ahead of the
section. That PR took the section first on purpose: it is what reads a wall that
runs past its cap along the whole rim (96 files of 96 in its measurement), so
going back is no cure. Main at `fda858234c6` still says it.

## Done when

A rim that crosses its cap within the file's band is either read, or refused as
one that the kernel does not build at this ε, with the distance that the file is
really off. Reading it is the better end: the two statements agree to what the
file states.
