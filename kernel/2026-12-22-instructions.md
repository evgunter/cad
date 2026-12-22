# Kernel, instructions per iteration, 2026-12-22

`tools/scn/count.sh`, release, stable toolchain, one thread. Exact counts, so
a difference of 1% is a real one.

| row | `3cee88e` (Dec 20) | `206ab86` (Dec 21) | ratio |
|---|---|---|---|
| validate | 10,200,255 | 17,486,426 | 1.71 |
| extrude | 7,511,342 | 11,075,122 | 1.47 |
| union (two bricks) | 24,090,690 | 29,310,127 | 1.22 |
| revolve (washer) | 12,148,791 | 26,261,381 | 2.16 |

The nightly stopwatch agrees: on one CPU model (8573C), Dec 18 to Dec 22,
`validate` 911 to 1669 µs, `extrude` 788 to 1281 µs, `two_bricks` 2621 to 3549 µs.

## Where the increase is

`tools/cgdiff.py` on the two profiles. Of 159M instructions added to 20
iterations of `validate`, 158M are `geom_brep::contact::contact_over`, the
reader that decides an edge's contact class over the whole edge. PR 9514
(merge `cee484d9fd`, 2026-12-20) introduced it. Below it,
`geom_core::spline::derivative::row_product` is 100M inclusive, and allocation
(malloc and free) about 75M: each product of two short rows allocates about
ten vectors and recomputes its binomial weights in 128-bit integers with
divisions.

## Older costs the same profiles show (at `3cee88e`)

- `extrude`: 11% is `limb2_memo::Key`, a memo key rendered as text with
  `format!`, built on every call before the first reading that usually makes
  the memo unneeded.
- `validate`: about 37% is `ExtentBall::of_covered(..).lever()` of a cylinder
  rim, computed three times on the same edge in `props/curved.rs`
  (`cylinder_boundary`), about 318k instructions each time.
- `validate`: about 7% is `f64::powi` by repeated squaring. Not looked into.
