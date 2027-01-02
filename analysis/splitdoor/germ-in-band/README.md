# Germs in band beside a short edge: the batteries

The register for the counts of the unit `splitdoor/germ-in-band`. Not built
by the workspace. Put `prisms.rs` and `bars.rs` in
`crates/topo/src/boolean/`, as `#[cfg(test)]` modules at the end of
`reduce.rs` there, build `cargo test -p topo --lib`, and run the binary from
`crates/topo` with `prisms --nocapture` or `bars --nocapture`.
`CAD_TOLERANCE_EPS` is the ε. `compare.py <before> <after>` counts what
moved between two logs.

- **`prisms.rs`** (1,440 operations): a triangular prism whose edge starts a
  quarter, a half or 0.9 of a zero band off a brick's face, at sines of 1e-1
  to 1e-3, with the brick's side at 0.3 to 1.5 of the way back from the
  crossing; up or down, the prism's body on either side of the edge, the
  brick on either side of its side. The first review's family of PR 10816,
  whose own file was not kept, is rebuilt from its row's words: the half-band
  poses with the prism's body above the edge are 240 operations, and 20 of
  them refuse as that row says.
- **`bars.rs`**: the second review's families, from branch
  `splice/review2-10816-confirm-rows` (`rv3_bars.rs` there). `RV_FAM` 1 to 5,
  `RV_SEED`, `RV_N` poses, and `RV_ONLY` a list of poses. A pose whose bodies
  cannot be built prints `PANIC` for all four operations.

- **`review_battery.rs`**: the review's own shapes, prisms and pyramids with
  one ridge, a reflex one or two close together, over ten outlines. It stands
  alone: put it in `crates/topo/examples/`, build it with
  `--features test-support`, and give it `N` poses a family, `SEED`, `FAMS`,
  or `ONLY` a list of poses. An operation that refuses early at a reading of
  no interest here ends its pose, so it counts operations asked.

A result is `right` within four zero bands, read as a volume (4e-9 m³ at
ε 1e-9), of the volume that clipping by half-planes or half-spaces gives. The
common part can be as small as 1e-8 m³. A common part under the bar is not told
from an empty one, and there the other three volumes are the check.

Against main `b5d6abb9d5f`. `fault` is a `ClassificationInvariant` of the three
that the unit is about, and `gate` is a body that is built and that the finish
refuses, since it reads in band whether the body crosses itself at a point
(`work/censusread/a-ridge-in-band-over-a-corner-leaves-a-union-whose-touch-of-itself-the-gate-reads-in-band.md`).

| battery | ε | operations | fault on main | of them right now | gate now | another refusal now | refused otherwise on main, right now | right on main, refused now |
|---|---|---|---|---|---|---|---|---|
| prisms | 1e-6 | 1,440 | 64 | 64 | 0 | 0 | 0 | 0 |
| prisms | 1e-9 | 1,440 | 64 | 64 | 0 | 0 | 0 | 0 |
| prisms | 1.37e-12 | 1,440 | 64 | 64 | 0 | 0 | 0 | 0 |
| the ridge row's five poses | 1e-6 | 20 | 12 | 12 | 0 | 0 | 0 | 0 |
| the ridge row's five poses | 1e-9 | 20 | 20 | 19 | 1 | 0 | 0 | 0 |
| the ridge row's five poses | 1.37e-12 | 20 | 20 | 19 | 1 | 0 | 0 | 0 |
| bars: a wedge's corner | 1e-9 | 4,000 | 14 | 14 | 0 | 0 | 29 | 0 |
| bars: a thin wall | 1e-9 | 3,932 | 0 | 0 | 0 | 0 | 0 | 0 |
| bars: a notch | 1e-9 | 3,904 | 44 | 43 | 1 | 0 | 27 | 0 |
| bars: a slot | 1e-9 | 3,928 | 0 | 0 | 0 | 0 | 0 | 0 |
| bars: two notches | 1e-9 | 3,776 | 28 | 24 | 0 | 4 | 27 | 0 |
| the review's, `N=200 SEED=1` | 1e-9 | 34,315 | 570 | 509 | 48 | 13 | 276 | 0 |
| the review's, `N=80 SEED=2` | 1e-6 | 13,606 | 225 | 206 | 19 | 0 | 116 | 0 |
| the review's, `N=80 SEED=3` | 1.37e-12 | 9,013 | 127 | 117 | 10 | 0 | 89 | 0 |

Of the review's 13 at 1e-9, 10 refuse, and 3 were not asked, since the battery leaves a pose once its union refuses early.

No operation that main builds is lost, and no volume is wrong on either side.
