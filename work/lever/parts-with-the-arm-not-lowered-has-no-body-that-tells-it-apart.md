---
id: parts-with-the-arm-not-lowered-has-no-body-that-tells-it-apart
kind: issue
title: second_order::parts read at the ray's own arm, the bounds' not folded in, changes no verdict of any body found
status: open
opened: 2026-12-11
priority: P3
cost: M
---


Filed by PR 8333's second fix pass (minor 3). `second_order::parts` (`crates/topo/src/link/second_order.rs`) lowers its arm to each sheet bound's reach (`arm = arm.min(q.arm())`); the mutant that keeps the ray's own arm passes topo's rows. `rest::first_order` calls `parts` once for each bound `r` it reads against another sector `t`, after reading `r`'s side of `t`'s plane Zero at `r`'s own extent; the parting `parts` charges between `r` and a bound `q` of `t` is `n_t·(û_r − û_q)·l = n_t·û_r·l`, that same side reading, so at `r`'s arm it cannot be decided off zero where `first_order` reached `parts`. Not covered by that argument: two short bounds `q₁`, `q₂` of different units on the ray of a long `r`, whose parting `first_order` reads only at their own short extents. Two fixtures tried in the second fix pass (two wedge pairs along `±x` of reaches 1e3 and 2, the short pair turned by `φ` = 2e-10 and 5e-11 about `y`; and the short pair's two faces on rays `φ` apart) read the same verdict with and without the mutant (each refuses before or without reaching that parting). Wanted: a body that reaches it, or the argument closed.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
