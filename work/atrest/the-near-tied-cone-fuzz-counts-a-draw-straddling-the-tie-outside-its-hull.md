---
id: the-near-tied-cone-fuzz-counts-a-draw-straddling-the-tie-outside-its-hull
kind: issue
title: The near-tied cone fuzz counts a draw that straddles its tie outside the hull, at seed 0x5eed1224
status: open
opened: 2026-12-25
priority: P2
cost: M
---


## What

`topo link::cone_oracle::three_pieces_near_tied_read_their_differences_derivative`
(`crates/topo/src/link/cone_oracle.rs:925`, slow set, a fuzz) fails at
`CAD_FUZZ_SEED=0x5eed1224` at ε 1e-9, 1e-6 and 1.37e-12 (SECTARMS's lane, 2026-12-24,
on main `851888cd61`; again locally on main `9553aac6b8` at 1e-9):

    off 1e-7: n 240 refused 0 dual_refused 0 rough 170 interior 174 wrong 0 … hull 1 …
    off 1e-7 turn 5 interior true smooth false v -3.000000236383931e-1:
      dual -1.5772741589065395e-1, central -1.3942841325942368e-2
      (fwd 1.2292193463103729e-1 bwd -1.5080761728292202e-1)

One draw of 240, turn 5 at `off 1e-7`, is counted outside its hull (`:973`). Its
one-sided differences, `0.123` and `-0.151`, straddle the tie, so the draw stands
on a kink: the dual takes one side (`-0.158`) and the central difference sits
between the two.

It is not a steady red. With a random seed the row passes: the 12-24 and 12-25
nightlies at every ε, and a hosted probe on main (run 51760252144). It is not
new with SCALAR's PR 10940, the last change to the file: at that merge's first
parent `d91aac83bb` the seed fails the same way. GREEN holds it here and does not
pin it, since a pin on a fuzz would only hold at this seed.

## Why

Not traced. Either the hull check should allow a draw whose one-sided
differences straddle a tie (the derivative there is one-sided, and either side
is a reading), or the dual should not leave the hull the two sides span.

## Fix

Replay the seed, decide which of the two is wrong, and fix the count or the
derivative.

## Reproduce

    CAD_FUZZ_SEED=0x5eed1224 cargo test -p topo --lib -- --exact \
      link::cone_oracle::three_pieces_near_tied_read_their_differences_derivative
