# EMBEDCORNER short-shared-edge — measurement (never merged)

Tree: `origin/main` at `765a1e2da`, plus `short-other-edge-measure`'s
`MEASUREMENT ONLY` harness ported (`a5547fcb3`: `TMP_GATE` census door
at the at-rest doors, departure's exit note, the walls `beside_curve`'s
last arm saw). After: the lane at `c681b2cda` merged in, plus `TMP_SSE`
(the far-end reading's exits). Debug builds, `f64` asks. Records under
`measure/short-shared-edge/` (`*.refusals`: the `TMPGATE` and
`TMPREFUSE` lines; `Embedded` asks dropped for the window cut).

| witness | before | after |
|---|---|---|
| `mesh winding_rows::a_band_narrower_…` | 14 E 3 R, cyl `6v3` × cyl `7v1` across the ruling `7v1`, depth 40 | 17 E 0 R |
| `sweep reach_split_gate_window::a_cut_clear_…` | 621 E 69 R (118 min) | 626 E 64 R |

Window cut, ask by ask (same order both runs; 20 asks move):
- to `Embedded`, 5 asks: two `Uncertified` at plane `3v1` × plane `8v3`
  (the row's third shape) and three `Budget(Depth)` at plane `3v1` ×
  `7v1`;
- to torus `4v1` × cylinder (`5v1`, `7v1`, `8v3`, `9v1`, `10v3`) across
  the parallel `7v1`, 15 asks: seven `Uncertified` at plane `1v1`/`2v1`
  × cylinder (the row's first two shapes) and eight `Budget(Depth)` at
  plane `1v1`/`2v1` × cylinder. Their exit is the cylinder `Local` at a
  corner of two coordinate lines, the parallel and a short ruling, an
  ellipse at the ruling's far end (filed:
  `a-coordinate-line-corner-of-two-lines-whose-other-is-short-is-read-by-no-corner-reading`).
- every other exit the same.

## Tour walk (`demos/tour`, `embed_walk`, release)

Before: main at `765a1e2da`. After: the lane at `593d502e6`. 82 of 85
hold both times; `bench`, `bench60`, `bench90` `Crosses (1v1, 8v1)`
both times. No verdict moved. Seven bodies certify with fewer splits:
`chute` 206 → 68, `lily_bud_a/b/c` 470/435/412 → 460/422/403,
`tiltedcut_above` 529 → 502, `tiltedcut_below` 77 → 66,
`cutaway_above` 1094 → 1084, `cutaway_below` 2178 → 2154.

## Mutants

`mutants.log`: each mutant applied alone, `topo --lib` `injective::`
rows run (the second block re-runs M2L and M5L after the ruling row's
parallel case was added).

## Frozen head (`a76bfb7b5`, main `50f8bebdc0` with wall-strict merged)

Merged in as `429768447`. Before and after are on that one tree; the
before is taken with `TMP_NO_FAR`, which makes `far_corner` return
`None`. Records under `measure/short-shared-edge/frozen/`.

| witness | before (`TMP_NO_FAR`) | after |
|---|---|---|
| winding `a_band_narrower_…` | 14 E 3 R | 17 E 0 R |
| window `a_cut_clear_…` | 621 E 69 R | 626 E 64 R, the same 20 asks moving as above |

`frozen/mutants.log`: the mutant table re-run on the frozen head, with
`wall_past`'s far bound (MA), non-strict (MS), and the line corner's
walls over the cell alone (MB).

## Fix pass (head `b99f90b55`, production code as at `acaf013ea`)

Merged in as `96a123227`. The line corner now walks `O`/`O′` and reads
its walls over hull(`R`, cell). Before and after are on one tree, the
before taken with `TMP_NO_FAR`. Records under
`measure/short-shared-edge/fix/`.

| witness | before (`TMP_NO_FAR`) | after |
|---|---|---|
| winding `a_band_narrower_…` | 14 E 3 R | 17 E 0 R |
| window `a_cut_clear_…` | 621 E 69 R | 626 E 64 R, the same 20 asks moving as on the frozen head |

The `frozen/` window runs (head `a76bfb7b5`) are the pre-fix record.

Tour walk (release, `TMP_NO_FAR` for before): 82 of 85 hold both
times; `bench`, `bench60`, `bench90` `Crosses (1v1, 8v1)` both times.
No verdict moved. The same seven bodies certify with fewer splits
(`chute` 190 → 52).

`fix/mutants.log`: the mutant table on the fix-pass head, with ML (the
line corner's edges walked over `R` alone) and MR (its walls over `R`
alone; that log has it green, and the row added after it reds it).
