---
id: a-twisted-lofts-shell-spends-the-pair-budget-on-two-of-its-cavitys-walls
kind: issue
title: A twisted loft's shell is refused: two walls of its cavity spend the pair budget
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## Finding

`encl_curved_loft_shell::shelling_the_curved_loft_builds_or_refuses_at_a_walls_fit`
(`crates/sweep/tests/encl_curved_loft_shell.rs`, a slow row that came from
main) shells a square loft twisted by 0.05. Main builds it and holds its
volume. On the gate, at the default ε, the shell refuses

`CavityUncertified { refusal: Budget { stop: Pairs { max_cell_pairs: 65536 }, a: FaceKey(4v1), b: FaceKey(5v1) } }`

The two faces are two of the loft's four walls, both splines. It is the pair
budget, and not the decision budget, after about 25 minutes beside other runs.

The pair named is the first of those left on the level that did not fit, so it
may not be the one that spent the most
(`work/embedgate/a-budget-spent-before-the-walk-names-the-first-pair-not-the-one-that-spent-it.md`).

## What is owed

Which pair spends the budget and where its cells stop, and the pair read.
