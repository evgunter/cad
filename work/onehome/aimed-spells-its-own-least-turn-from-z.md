---
id: aimed-spells-its-own-least-turn-from-z
kind: issue
title: RigidMotion::aimed spells its own least turn from ±z (1 − a²/(1 + c)) beside LeastTurn and turned_between
status: open
opened: 2026-11-14
priority: P2
cost: M
---


Found by PR 6962's FULL review (ONEHOME least-turn-axis). PR 6962 gives the mate/snap least turn its home, `geom_core::LeastTurn`, beside its sibling `RigidMotion::turned_between` (the same turn as a quaternion matrix). A third spelling of a least turn sits beside them:

- `RigidMotion::aimed` (`crates/geom-core/src/linalg/rigid_motion.rs:1229`) is the shortest turn carrying `ẑ` onto `d = (a, b, c)`, rational in `d` with the one divisor `1 + c` (entries such as `1 − a²/(1 + c)`), or, where `c` reads negative, the turn from `−ẑ` after a half turn about `x̂` (divisor `1 − c`).
- It is read by the mate solver's pose frames (`crates/editor-core/src/mate/solve.rs:551`, `frame_of`) and the path sweep's start frame (`crates/sweep/src/skin.rs:1948`).

Over the reals `aimed(o, d)`'s linear part is `LeastTurn::between(ẑ, d)`'s where `c` is non-negative; the negative branch is a different turn (the half turn first), chosen so its divisor stays at least one.

**Owed.** Decide whether `aimed` reads `LeastTurn` (its non-negative branch, and the negative branch as `LeastTurn::between(−ẑ, d)` after the half turn), or says at the site why its closed form is its own. Either moves bits on its readers (the mate pose frames, the sweep's start frame); measure which first. Fork 270 (PR 6964), which decides whether `LeastTurn` and `turned_between` become one, is the place to settle it beside them.

## Read 2026-12-26 (nothing run)

Do the two siblings still exist to be read? Not as functions.
`geom_core::LeastTurn` in `linalg/rigid_motion.rs` is now a `decisions!` enum
of readings, not a turn, and a grep of `crates/` finds no `turned_between`.
`RigidMotion::aimed` still spells both branches (divisors `1 + c`, `1 − c`).
At a point scalar only its `x` column is used: `held::Axes::aimed` re-squares
it about `d` (`squared_about`) and drops the `y` it was handed; at an
enclosure all three columns are kept. Callers outside tests: `frame_of`
(`editor-core/src/mate/solve.rs`), `sweep/src/skin.rs`, and a third,
`sweep/src/blend/reach.rs`, whose comment says any frame along the axis
serves. The one least-turn
body is now `RigidMotion::least_turn` (and `least_turn_selected`, the same
body with no conditioning), which decides its pole and can refuse; `aimed`
decides nothing and refuses only a non-finite column. Next step: weigh "Owed"
against that door.
