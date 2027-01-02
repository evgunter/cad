---
id: solve-normal-misses-householder-qr-by-8e-6-on-an-ill-conditioned-draw
kind: issue
title: solve_normal misses Householder QR by 8e-6 relative on an ill-conditioned fuzz draw
status: open
opened: 2026-12-29
priority: P2
cost: E
---


## What

`geom::all curves_review_m5_pr4_adversarial::f3_solve_normal_matches_householder_qr`
(`crates/geom/tests/curves/review_m5_pr4_adversarial.rs`) draws random
least-squares systems (4 to 14 rows, 2 to 6 columns, entries in [−2, 2]) and asks
`geom_core::linalg::lsq::solve_normal` to agree with a Householder QR to 1e-6
relative. The 12-29 nightly (main `ea04d42367`) drew a system it misses:

> solve_normal vs QR mismatch: -19719.467263091792 vs -19719.307876379098 (rel 8.08e-6)

It replays red on main `f398916ed7e` at the default ε and at 1.37e-12:

    CAD_FUZZ_SEED=0x24604932f6ca901f CAD_FUZZ_EFFORT=1 cargo test -p geom --test all -- --exact curves_review_m5_pr4_adversarial::f3_solve_normal_matches_householder_qr

and passes there without the seed. A solution near 2e4 from entries of order 1
means a nearly rank-deficient draw; the normal equations square its condition
number, so a fixed 1e-6 gap cannot hold on every draw. Held here as a fuzz seed,
from `work/green/main-red-fifty-six-new-nightly-rows-and-the-teapot-at-ea04d42367.md`.

## What would close it

Either the row bounds the gap by the draw's condition number (and `solve_normal`
refuses past a bound it states), or the drawn systems are kept well conditioned,
said in the row.
