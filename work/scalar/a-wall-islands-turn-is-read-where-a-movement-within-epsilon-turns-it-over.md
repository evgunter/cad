---
id: a-wall-islands-turn-is-read-where-a-movement-within-epsilon-turns-it-over
kind: issue
title: A wall island's turn is read where a movement within ε turns it over, at one fuzz draw
status: open
opened: 2026-12-25
priority: P1
cost: E
---

`topo`'s `loop_winding::wall_rows::no_movement_within_eps_turns_over_an_island_that_is_read`
fails at one drawn seed, on main `e9f793988f` too:

```
CAD_FUZZ_SEED=0xed2edf4013183b6f CAD_FUZZ_EFFORT=1
```

At ε = 1e-9 the island has two corners `1.5e-8` m apart, edges that swing
`1.07e-7` m and `0.96e-7` m to one side of them, and a radius of `3.4e-8`.
`island.read` answers its turn, and one of the six drawn movements within ε
turns its points over. The row's claim is that no such movement exists where a
turn is read, so either the reader answers past what it proves or the drawn
movement is not one within ε. I have not looked into which.

It came up as a random seed in one of four runs of topo's fast suite, on PR 10798.
Any PR's run can draw it.
