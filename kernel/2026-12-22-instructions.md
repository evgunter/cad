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

## After the day's fixes, each alone on `f80a820d87` (the day's main)

| row | main | PR 9822, products | PR 9823, rim levers | PR 9824, memo key |
|---|---|---|---|---|
| validate | 16,977,000 | 13,283,820 (-21.8%) | 14,147,711 (-16.7%) | 16,978,026 (0) |
| extrude | 10,996,600 | 8,848,168 (-19.5%) | unchanged | 10,135,905 (-7.8%) |
| union (two bricks) | 27,675,800 | 24,456,637 (-11.6%) | unchanged | 26,820,676 (-3.1%) |
| revolve (washer) | 25,722,000 | 18,320,599 (-28.8%) | 22,894,284 (-11.0%) | 25,731,995 (0) |

The first column is rounded: each lane counted its own before, and they agree
to 0.01%. PR 9822's reviewer counted it again on another build: -22.4%,
-20.1%, -11.6%, -29.1%.

## All three together

Built from the three branches merged, each on `main` at `9dbac155d5`; the
"main" column is `f80a820d87`, a few hours older.

| row | Dec 20 (`3cee88e`) | main, Dec 22 | with all three | against main | against Dec 20 |
|---|---|---|---|---|---|
| validate | 10,200,255 | 16,977,586 | 10,757,779 | -36.6% | +5.5% |
| extrude | 7,511,342 | 10,996,559 | 8,074,631 | -26.6% | +7.5% |
| union (two bricks) | 24,090,690 | 27,676,188 | 23,715,262 | -14.3% | -1.6% |
| revolve (washer) | 12,148,791 | 25,721,692 | 15,800,732 | -38.6% | +30.1% |

What is left of the rise is the whole-edge contact reader itself, which does
more than the station reading it replaced. It runs twice on every edge
(`certify::edge_contact`, then the wedge fold): 34% of `validate` and 40% of
`revolve`, half of it the second reading. Filed as EMBEDSMOOTH's
`an-edges-contact-is-read-twice-at-each-check`.

## Main with all three, 2026-12-23 03:35Z

PRs 9822 and 9823 are on main (`8b51c74bbb`, `d205d3d5e3`). Counted on PR
9824's head `ca57d73b7d`, which is that main with the third on top.

| row | three together, on `9dbac155d5` | this head | change |
|---|---|---|---|
| validate | 10,757,779 | 10,982,722 | +2.1% |
| extrude | 8,074,631 | 8,174,078 | +1.2% |
| union (two bricks) | 23,715,262 | 23,964,180 | +1.0% |
| revolve (washer) | 15,800,732 | 16,277,472 | +3.0% |

The rise is from what else reached main in between, not from the three. Not
traced: small, and spread over all four rows. Trace it first next time if it
grows. Compare the next day's main with the "this head" column.
