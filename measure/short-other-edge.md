# EMBEDCORNER short-other-edge — measurement (never merged)

Tree: `origin/main` at `92d53f252`, plus `converging-walls-measure`'s
`MEASUREMENT ONLY` harness (`TMP_GATE` census door at the at-rest doors,
`departure`'s exit note, the walls `beside_curve`'s last arm saw), ported
(`a915824f6`, `57537106e`, `364644555`). After: the lane branch merged in
(`64ce0ce0c`), plus `TMP_PC` (`present_plane_corner`'s exits and
`leaves_line`'s rises). Debug builds, `f64` asks. Records under
`measure/short-other-edge/` (`*.refusals`: the `TMPGATE` and `TMPREFUSE`
lines; `Embedded` asks dropped for the window cut).

| witness | before | after |
|---|---|---|
| `band_turn_overrun_fillet::a_fillet_turn_…` | 10 E 2 R, plane `2v1` × cyl `9v1`, cyl `Local` at the last arm, cell holding `13v1` + `14v1` | 10 E 2 R, that pair read; refusal moved to the distance walk's `Budget(Depth)` on `2v1` × `12v1` |
| `mesh winding_rows::a_band_narrower_…` | 14 E 3 R, plane `5v3` × cyl `6v3`, cell holding `5v3` + `8v1` | 14 E 3 R, that pair read; refusal moved to cyl `6v3` × cyl `7v1` across the shared ruling `7v1` between two corners |
| `band_turn_overrun_fillet_model::the_model_…` | 67 E 4 R, plane `2v1` `Local` | same; the cell now reaches `present_plane_corner` and refuses at `leaves_line` (rises 6.2e-15 … 4.4e-17 at depth 17–24, band 1e-9) |
| `reach_split_gate_window::a_cut_clear_…` | 621 E 69 R (47 min) | 621 E 69 R (47 min); plane `3v1` × torus `4v1` (3 asks) read, its solid now refusing at plane `3v1` × plane `8v3` across the short line `13v1` between corners `3v1`, `9v1` (2 asks); every other exit the same |
| `split_section_rings::a_plane_through_a_seam_corner_…` | 19 asks in 15 min, then cut off; its refusals `split:unparted` | not run |

## Tour walk (`demos/tour`, `embed_walk`, release)

Before: main at `3a83e0811` (the lane's merge parent). After: the lane at
`b667d58cb`. `walk-before.txt` / `walk-after.txt`. 82 of 85 hold both
times; `bench`, `bench60`, `bench90` `Crosses (1v1, 8v1)` both times. No
verdict moved. Four bodies certify with fewer splits: `tiltedcut_above`
569 → 541, `tiltedcut_below` 106 → 78, `cutaway_above` 1144 → 1079,
`cutaway_below` 2272 → 2173.

## Fix pass (head `a4e399dbd`, main merged)

`walk-fix.txt`: 82 of 85, no verdict moved; `cutaway_above` 1099, `cutaway_below` 2196 splits. `walk-ball.txt`: the same head with the plane corner on the reach ball's `Local` alone, byte-identical to `walk-fix.txt`.
