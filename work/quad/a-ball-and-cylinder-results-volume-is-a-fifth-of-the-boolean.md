---
id: a-ball-and-cylinder-results-volume-is-a-fifth-of-the-boolean
kind: issue
title: A ball × cylinder boolean's result-gate volume (the rotational cut-face rounds) is about a fifth of the operation
status: closed
closed: 2026-11-29
pr: 7873
branch: quad/ball-cylinder-round-zero
opened: 2026-11-20
priority: P1
cost: M
---


Found by SECT's `sect/ball-cylinder-cost` lane (2026-11-20), profiling
`work/sect/a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build.md`
(P1: a ball × cylinder boolean should cost under about 0.5 s).

## Measured

The unit ball ∪ the rod of
`crates/sweep/tests/the_door_reads_seam_regions_as_tier_3_does.rs`, at
the default ε, opt-level 2, debug assertions off, 4 cores: 2.43 s, and
a body now (the volume lane has landed). 150 gdb samples of the main
thread: 33 (22 %, about 0.53 s of wall time) wait in the result gate's
volume (`validate::validate_geometric_certified` → `plus_v_by_sign` →
`props::at_round_zero` → `decide_faces`'s parallel map). The workers sit
in `topo::props::quad_lane::cut_face_rounds` → `rotational_cut_face_rounds`
→ `cylinder_edge_terms` → `rational_rim::rational_integrals_each` →
`piece_jets` (Taylor-jet Horner over the fitted chord's pieces).

That is now the largest single stage of the operation, after the
SECT lane cut the chords' rung-3 tube.

## What closing it takes

A measurement of how many pieces and rounds the cylinder face's chord
rim reads at round zero, and either fewer (a coarser first round) or
cheaper ones.

## 2026-11-21: re-banded P1 (by SECT)

SECT's P1 `a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build`
is parked on this row (a blocker inherits the band of what waits on it,
`work/README.md`). Re-measured on main `afa8184d` (that row's 2026-11-21
section, PR 7285): the result-gate volume is 22 % of ball ∪ rod (0.56 s,
the main thread waiting on rayon; `rotational_cut_face_rounds` 83 % of the
workers' samples). Halving the rounds is about −0.25 s, at most −0.5 s.
(SECT orchestrator)

## 2026-11-29: the premise, re-measured (by QUAD)

On main `20dc54cd` the volume is about 3 % of ball ∪ rod, not a fifth:
0.61–0.69 s of a 20–22 s operation (opt 2, `CARGO_INCREMENTAL=0`). Its
absolute cost still matches this row, and alone it was over SECT's
0.5 s target. The rest of the operation's growth since `afa8184d` is
the PR 7801 regression, evidence on INSIDE's
`main-slow-since-7801-the-face-door-spline-arm-runs-slow-rows-and-the-mesh-budget-job-for-hours`.

## Closed

Closed by PR 7873. Each fitted chord (498 cubic spans) reads one piece
per span at round 0, the floor, and the gate needs round 0 alone. The
entry's setup was three times the round. Now its length bound and
schedule read only the jets' leading coefficients (`Jet<K>`), and round
0's chart terms are read in the turn's pass (`RoundZero`), all bit for
bit as before. Ball ∪ rod's volume went from 0.66 s to 0.34 s mean
(opt 2, `CARGO_INCREMENTAL=0`), under SECT's 0.5 s target. Its remaining
critical path is
`work/quad/a-rotational-faces-projected-edges-are-entered-one-after-another.md`.
The guard is `framed::round_zero_reads_a_chords_pieces_once_at_the_rules_order`.
