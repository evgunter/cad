# The joined-run unit's batteries

The register for the counts that `splice/joined-run-boundary` (C5: the
face's boundary on an end's stretch is the span's meeting) states. Not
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

## At ε 1e-9, main `976e0cd05` against the branch at `13351fe46`

| | rim | seam |
|---|---|---|
| right on both | 320 | 194 |
| refused on main, right now | 28 | 12 |
| right on main, refused now | 0 | 59 |
| a wrong volume, on either | 0 | 0 |

The rest refuse on both, some at another reading. The first run of the
rim battery on main lost 4 of its 1,280 lines to interleaved output.

The 59 are all `B ∖ A`, the seam past the crossing or at it:
`work/splice/a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface.md`.
