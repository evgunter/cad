---
id: a-sign-or-a-refusal-is-spelled-five-ways
kind: issue
title: A decided sign, or a refusal where it reads zero, is spelled by hand in five places
status: open
opened: 2026-12-25
priority: P3
cost: E
---

## What

"Decide this quantity's sign; zero, or undecided, refuses" is written by hand
in `told` and `crossing_turn` and `crossing_side`
(`crates/geom-brep/src/pair_section/cones.rs`), and in `turn_of_bulge` and
`axis_sign` (`crates/profile/src/seg.rs`), each with its own way to hand on the
zero. `geom_core::k_stats::decide_nonzero_reported` is close to it and is asked
at a band. One door for the sign alone would say it once.
