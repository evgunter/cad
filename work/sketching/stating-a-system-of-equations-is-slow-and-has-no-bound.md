---
id: stating-a-system-of-equations-is-slow-and-has-no-bound
kind: issue
title: Stating a system of equations has no bound on its work, and a chain of a few hundred unknowns takes seconds to minutes
status: open
opened: 2026-12-26
priority: P2
cost: M
---

`geom_core::homotopy::System::new` eliminates what is linear before
anything is followed, and nothing caps that. A chain of equations
`x_i − x_(i−1) − 1 = 0`, hung from one square (release build, debug
assertions on):

| Unknowns | Time |
|---|---|
| 100 | 0.14 s |
| 300 | 9.5 s |
| 600 | 178 s |

Every pivot puts its unknown into each one solved in the same round
(`pivot` in `crates/geom-core/src/homotopy/form.rs`), and a chain makes
those many. `WORK` in `crates/geom-core/src/homotopy/way.rs` bounds only
the way that `System::solve` follows afterwards.

## Done when

The chain of 600 is stated in well under a second, and a system too large
to state refuses by name in a few seconds.
