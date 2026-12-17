---
id: a-torus-chords-turn-and-round-zero-read-the-same-pieces-twice
kind: issue
title: A projected torus edge's turn and its round-0 terms read the same pieces in two full-order passes
status: open
opened: 2026-11-29
priority: P4
cost: M
---


Found by the review of PR 7873, whose sweep left it (`quad/ball-cylinder-round-zero`).

On the cylinder and the sphere, a projected edge's round-0 chart terms are
read in the turn's first pass (`rotational.rs` `RoundZero`, `entry_turn`):
the turn's first reading uses the schedule's round-0 pieces, and the
composite rule integrates each integrand on its own, so one pass reads
both bit for bit. On the torus they are not. `entry_turn` reads `[u′, v′]`
by `framed_integrals` (`composite_each`), and round 0 reads
`torus_projected`'s terms by `primitive_each`, a running primitive, over
the same pieces at full order. So a torus face's chord pays about two
full-order jet passes where one would do. On the cylinder that pass was
about 0.026 s of a 498-span chord's entry.

## What closing it takes

One pass for both, bit-identical. Two ways:
- the turn read inside `primitive_each`, whose running `y` is the tube
  angle's own integral (the turn's `Δv`), with `u′` as another
  integrand;
- `primitive_each` handed the node and piece jets the turn's pass
  formed.

Either changes `taylor.rs`'s rule interfaces. Priced M for that. No
measured operation is blocked: no torus face is on the ball × cylinder op.
