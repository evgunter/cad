# The joined-run unit's batteries

The register for the counts that PR 10816 (C5: the face's boundary on the
run that joins a root to its end is the span's meeting) states. Not
built by the workspace. To run, append `battery.rs` to
`crates/sweep/tests/a_block_edge_ending_at_a_cones_wall_beside_its_rim.rs`,
whose poses and volumes it uses, build `cargo test -p sweep --test all`,
and run the binary from `crates/sweep` with
`battery_ --nocapture --test-threads 1 > rim.log` and
`seambat --nocapture --test-threads 1 > seam.log`. Then
`python3 compare.py <main's log> <the branch's>`. Each takes under a
minute.

- **The rim battery** (`battery_*`, 1,280 operations): a block's edge ends
  half a zero band off a wall (a box's, a cylinder's, two cones'), with the
  wall's bottom rim between the end and the crossing, at it, or past it.
- **The seam battery** (`seambat_*`, 1,536 operations): the same edge high
  on a cylinder or a cone, the wall's own seam in the rim's place.

A result is `right` within 3e-4 m³ of the volume that chords along the
edge give.

## At ε 1e-9, against main `976e0cd05`

`past the root` is branch `splice/past-the-root`, which reads the end's whole
stretch and not only the run to its root (measured at `13351fe46`).

| | rim | rim, past the root | seam | seam, past the root |
|---|---|---|---|---|
| right on both | 320 | 320 | 252 | 194 |
| refused on main, right now | 22 | 28 | 23 | 12 |
| right on main, refused now | 0 | 0 | 1 | 59 |
| a wrong volume, on either | 0 | 0 | 0 | 0 |

The first column of each battery was measured again at the review's fix pass, with
the same counts. **With no joined run read at all they are the same but for the
one lost operation, which then builds**: none of these bodies needs the split,
and the gains come from the old walk's refusal going. Nor does any of 688
operations on prisms whose edge starts in band of a brick's face (the
review's `zz_body_plane`, `zz_body_slow` and `zz_body_two`).

The rest refuse on both, some at another reading. The run of the rim
battery on main lost 4 of its 1,280 lines to interleaved output.

- The one lost is `s0.2 0.01/-0.3 -0.5 1 3 B-A`: the seam stands at the
  crossing itself, within the band, so it is on the run. Main refuses
  the pose's other three operations at the same decision, with the margin
  the same to four figures.
- The 6 that the rim battery gives up against `past the root` have the rim
  past the crossing.
