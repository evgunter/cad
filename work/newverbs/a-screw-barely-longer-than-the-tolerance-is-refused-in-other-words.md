---
id: a-screw-barely-longer-than-the-tolerance-is-refused-in-other-words
kind: issue
title: A screw barely longer than the tolerance is refused in words that leave its length
status: open
opened: 2026-12-27
priority: P3
cost: E
---

At ε = 1e-9, a screw written with a length of 3e-9 m is refused with
"move the geometry", and one of 1e-8 m with two edges that stay too near
each other. Neither names the length, which is what has to change. A
length of zero or less does: it refuses as `ScrewSweepError::NoLength`
(`crates/sweep/src/screw.rs`).

`screw_sweep` tests the rise's sign alone, so a rise that the tolerance
can tell from zero and that is still no room between two caps goes on to
the body's own checks, which speak of the cells that they meet. A number
of turns that is as small reads the same way.

## Done when

A screw whose caps stand too near each other for a body refuses by its
length, or by its turns where it was written by them, whatever the
tolerance.
