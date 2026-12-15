---
id: main-red-the-window-oracle-fuzzer-reads-recedes-contradicted-at-seven-of-32-seeds-at-eps-1e-12
kind: issue
title: Main red (slow set, fuzz, ε 1e-12 leg): curve_pair's window oracle contradicts an f64 Recedes on centre-held conics at 7 of 32 fixed seeds, so the 1e-12 legs go red at random
status: open
opened: 2026-12-13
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
