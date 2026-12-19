---
id: main-red-the-window-oracle-fuzzer-reads-recedes-contradicted-at-seven-of-32-seeds-at-eps-1e-12
kind: issue
title: Main red (slow set, fuzz, ε 1e-12 leg): curve_pair's window oracle contradicts an f64 Recedes on centre-held conics at 7 of 32 fixed seeds, so the 1e-12 legs go red at random
status: closed
opened: 2026-12-13
closed: 2026-12-17
pr: 9524
priority: P1
cost: M
refs: [main-red-the-window-oracle-fuzzer-is-red-at-random-seeds-at-every-eps-since-7131]
---


## Finding

From CONIC's review of PR 9157 (`conic/three-doors`), delta read at
`25c48fa606`, filed by the CONIC orchestrator. The reds are main's.

`geom-brep curve_pair::pose::window::oracle::each_window_reading_holds_on_a_dense_distance`
(the slow set's window-oracle fuzzer) was run at 32 fixed seeds on main
parent `3f4a1d915d` and on the PR head:

- **7 of 32 seeds are red on main**, all on the ε = 1e-12 leg and none
  at the default ε. Each is an `f64` `Recedes` contradicted by the dense
  distance, which is a wrong answer, not a refusal.
- The head reds the same 7 seeds with the same draws and the same text.
  Three of them were re-run on main in a separate target directory,
  with the same result.
- Every conic drawn in a red reading is centre-held. Circles and
  ellipses of 68 to 800 m appear, with centres 50 to 730 m out.

Red seeds and draws:
- `0x7e480d85753c24d8` (28)
- `0x8fbd8293ee15d987` (30)
- `0x07a98f9a09176d41` (5, three readings)
- `0xf4b64c49cc3b7770` (16)
- `0x391f23e391179275` (53)
- `0x3dacc4b93ae01457` (5, 31, 52)
- `0xfe80e90576b45ebf` (32, three readings)

Reproduce:

    CAD_TOLERANCE_EPS=1e-12 CAD_FUZZ_SEED=<seed> CAD_FUZZ_EFFORT=1 \
      cargo nextest run -p geom-brep --lib \
      -E 'test(=curve_pair::pose::window::oracle::each_window_reading_holds_on_a_dense_distance)'

The full draws, the 32 seeds and the exit of each seed are on branch
`conic/review-9157` at `5e99140ac3`, under `analysis/conic/review-9157/`:
`fuzz-red-draws-main-3f4a1d915d.txt`, `seeds.txt` and
`fuzz-seeds-results.txt`.

## Relation to the closed row

`main-red-the-window-oracle-fuzzer-is-red-at-random-seeds-at-every-eps-since-7131`
closed with PR 8085 on 2026-12-03. These reds are at ε 1e-12 only, on
centre-held conics far from the origin. That points at a far-centre
reading in the window lane rather than 7131's squaring, but this is
unconfirmed.

## Settles when

Each of the seven seeds reads green on main at ε 1e-12, or its draw is
pinned as a typed refusal with the cause named. A sweep of fresh seeds
at ε 1e-12 then shows no `Recedes` contradicted.

## Closed (GREEN, lane C, `green/lily-and-window-oracle`, PR 9524, 2026-12-17): left enabled, under Ev's 20% rule

Measured on main `5e043ae29`, locally, the test run alone at fresh random seeds (`CAD_FUZZ_EFFORT=1`): red at 15 of 200 seeds with `CAD_TOLERANCE_EPS=1e-12` and 9 of 100 at the default ε, about 8%. Every red is the shape below, an `f64` `Recedes` contradicted at the sweep's needle band. On hosted CI, the seven nightly runs of 12-11 to 12-16 read the row green on the 1e-12 leg every time and red once at the default ε (12-15, seed `0xd4ec372cfe800e10`, the same shape); one hosted probe at 1e-12 on this branch read it green. Ev's rule (`work/green/plan.md`) leaves a fuzzer enabled under about 20%, so no seed is fixed and nothing is ignored.

**The "ε 1e-12" above is the sweep's needle band, not the tolerance row.** The sweep sets its own two bands (zero 1e-9 and 1e-12) and runs both at every `CAD_TOLERANCE_EPS`; its failure text names the band. Each of the seven seeds is red on main with the same count of contradictions at the default ε as at `CAD_TOLERANCE_EPS=1e-12`. So the row is red at every eps row at the same rate, not on the 1e-12 leg alone.

Not split into a pinned row of its own: the shape (an `f64` `Recedes` on a centre-held conic hundreds of metres out, at the needle band) is already pinned by `a_window_reading_the_dense_distance_contradicts_is_pinned_red`, and carving it out of the random sweep would narrow what the oracle checks, which the closed row before this one left to CPAIR. The cause stays on CPAIR's `work/cpair/a-window-reading-at-f64-is-contradicted-by-the-dense-distance-since-7131s-squaring.md`, where the rate and the seven seeds are added.
