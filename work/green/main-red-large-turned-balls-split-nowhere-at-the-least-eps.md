---
id: main-red-large-turned-balls-split-nowhere-at-the-least-eps
kind: issue
title: main red: at the least ε no large turned ball splits a pair, and the row asks that one does
status: open
opened: 2026-12-27
priority: P1
cost: E
---

`sweep::all self_intersection_proves_injectivity::large_turned_balls_are_read_at_their_own_radius` fails at ε 1.37e-12
(`crates/sweep/tests/self_intersection_proves_injectivity.rs:796`): "0 splits", where the row asks that one of its
three balls splits a pair at the least ε. All three hold, and the row passes at the default ε.

Met by hosted run 52175075542 (at 15d58786e0d) and met again locally with that branch's one source change,
`crates/geom-brep/src/shared_run.rs`, put back to main's: so it is main's. What moved it has not been looked for. The
row says itself that a ball splits by its rows' rounding, so three balls that no longer round apart red it with nothing
wrong in the reading.

**Closes when** the row finds a split at the least ε again, or asks for the radius in a way that rounding does not move.
