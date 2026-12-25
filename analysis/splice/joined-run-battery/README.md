# The joined-run unit's batteries

The register for the counts that PR 10816 (C5: the face's boundary on the
run that joins a root to its end is the span's meeting) states. Not
built by the workspace.

**The rim and the seam.** Append `battery.rs` to
`crates/sweep/tests/a_block_edge_ending_at_a_cones_wall_beside_its_rim.rs`,
whose poses and volumes it uses, build `cargo test -p sweep --test all`,
and run the binary from `crates/sweep` with
`battery_ --nocapture --test-threads 1 > rim.log` and
`seambat --nocapture --test-threads 1 > seam.log`.

**The bars.** Put `bars.rs` in `crates/topo/src/boolean/`, add
`#[cfg(test)] #[path = "bars.rs"] mod bars;` to `reduce.rs` there, build
`cargo test -p topo --lib`, and run the binary from `crates/topo` with
`bars::bars --nocapture > bars.log`. It takes one function from
`planar_lane_rows.rs`, `state_as_cubics`, so main is read with the branch's
copy of that file. The variables are in its docs, and `CAD_TOLERANCE_EPS`
is the `ε`.

Then `python3 compare.py <main's log> <the branch's>`. Each takes under a
minute.

- **The rim battery** (`battery_*`, 1,280 operations): a block's edge ends
  half a zero band off a wall (a box's, a cylinder's, two cones'), with the
  wall's bottom rim between the end and the crossing, at it, or past it.
- **The seam battery** (`seambat_*`, 1,536 operations): the same edge high
  on a cylinder or a cone, the wall's own seam in the rim's place.
- **The bars** (`bars`, 5,000 operations a run): a triangular bar whose ridge
  starts in band of a wedge's top beside the wedge's corner, and heads over
  its sides. The second review's family.

A result is `right` within 3e-4 m³ of the volume that chords along the
edge give, and for a bar within 1e-5 m³ of the volume that clipping the two
convex bodies by half-spaces gives.

## The rim and the seam at ε 1e-9, against main `9b37f8498b`

`past the root` is branch `splice/past-the-root`, which reads the end's whole
stretch and not only the run to its root (measured at `13351fe46`, against
main `976e0cd05`, whose own counts are the same).

| | rim | rim, past the root | seam | seam, past the root |
|---|---|---|---|---|
| right on both | 320 | 320 | 252 | 194 |
| refused on main, right now | 22 | 28 | 23 | 12 |
| right on main, refused now | 0 | 0 | 1 | 59 |
| a wrong volume, on either | 0 | 0 | 0 | 0 |

**With no joined run read at all they are the same but for the one lost
operation, which then builds**: none of these bodies needs the split, and the
gains come from the old walk's refusal going. Nor does any of 688 operations on
prisms whose edge starts in band of a brick's face (the first review's
`zz_body_plane`, `zz_body_slow` and `zz_body_two`). Some of the bars do.

The rest refuse on both, some at another reading.

- The one lost is `s0.2 0.01/-0.3 -0.5 1 3 B-A`. The seam stands at the
  root, so the block's edge is split there, and the piece from the split back
  to its end is 50ε long with both its ends on the cone. That piece is read
  against the cone again, and the cone's pose refuses a line so short: the
  lead of its quadratic, levered at 50ε, is −4.0ε (`EdgeFacePose::ConeLead`).
  Main splits the edge at the same place in `A ∖ B`, by the seam's own reading of
  the block, and refuses there with the same margin. A plane reads such a piece
  as lying in it. On any other face that is the next unit's
  (`work/splice/a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface.md`).
- The 6 that the rim battery gives up against `past the root` have the rim
  past the crossing.

## The bars, against main `9b37f8498b`

| ε | `BARS_NEAR` | `BARS_SEED` | right on both | refused on main, right now | right on main, refused now |
|---|---|---|---|---|---|
| 1e-6 | 60 | 3 | 773 | 56 | 0 |
| 1e-6 | 15 | 99 | 107 | 41 | 0 |
| 1e-9 | 60 | 3 | 802 | 59 | 0 |
| 1e-9 | 60 | 7 | 760 | 68 | 0 |
| 1e-9 | 30 | 11 | 358 | 26 | 0 |
| 1e-9 | 15 | 99 | 120 | 44 | 0 |
| 1.37e-12 | 60 | 3 | 802 | 59 | 0 |
| 1.37e-12 | 15 | 99 | 120 | 44 | 0 |
| 1e-6, cubics | 60 | 3 | 566 | 30 | 0 |
| 1e-9, cubics | 60 | 3 | 583 | 33 | 0 |
| 1.37e-12, cubics | 60 | 3 | 576 | 40 | 0 |

No volume is wrong on either side. **Three of the 59 at ε 1e-9 need the split**:
with no joined run read they refuse in the band's gap
(`Coincidence(VertexOnFace)`), and the other 56 build all the same.

## Against main `7f737785e56`, with the runs that part from a side read all along

One set of bars at each `ε` (`60`, `3`) and the cubics at 1e-9 read as in the
table above, and so do the rim and the seam. `15`, `31` at 1.37e-12 reads 152
right on both, 24 gained and none lost. The second review's five
families of ridges (`rv3_bars.rs` on branch
`splice/review2-10816-confirm-rows`, `RV_SEED=5`), 1,000 poses each at 1e-9
and 1.37e-12 and 400 at 1e-6:

| ε | family | right on both | refused on main, right now | right on main, refused now | kernel fault, new |
|---|---|---|---|---|---|
| 1e-9 | a wedge's corner | 601 | 68 | 0 | 0 |
| 1e-9 | a thin wall | 603 | 244 | 0 | 0 |
| 1e-9 | a notch | 365 | 247 | 0 | 9 |
| 1e-9 | a slot inside the face | 483 | 384 | 0 | 0 |
| 1e-9 | two notches | 154 | 183 | 0 | 0 |
| 1e-6 | a wedge's corner | 247 | 13 | 0 | 0 |
| 1e-6 | a thin wall | 264 | 126 | 0 | 0 |
| 1e-6 | a notch | 87 | 76 | 0 | 0 |
| 1e-6 | a slot inside the face | 115 | 102 | 0 | 0 |
| 1e-6 | two notches | 28 | 36 | 0 | 0 |
| 1.37e-12 | a wedge's corner | 601 | 68 | 0 | 0 |
| 1.37e-12 | a thin wall | 603 | 244 | 0 | 0 |
| 1.37e-12 | a notch | 365 | 247 | 0 | 9 |
| 1.37e-12 | a slot inside the face | 483 | 384 | 0 | 0 |
| 1.37e-12 | two notches | 154 | 183 | 0 | 0 |

No volume is wrong. `kernel fault, new` counts the operations that end as
`ClassificationInvariant` and that main refused in other words:
`work/splitdoor/a-ridge-in-band-over-a-notchs-corner-refuses-as-a-kernel-fault.md`.
