---
id: a-parameter-symbol-can-be-bound-at-two-values-in-one-run
kind: issue
title: Sym::param binds a symbol at whatever value each call is handed, so one symbol can carry two numbers in one run
status: open
opened: 2026-12-10
priority: P3
cost: E
---


`Sym::param` (`crates/geom-core/src/sym.rs`) binds its symbol at whatever value each call is handed, so two calls at two values put one symbol at two numbers in one run. The struct's own doc comment admits this. Under EX2 (PR 8855) a parameter is an input leaf, so its binding should be one per session.

Fix: inside a session, record a symbol's first binding and fail loudly on a different second one. `param_over` checks this in debug builds inside a node scope alone, against the brackets that scope recorded: at a session's root, and across two scopes, a second bracket passes. Both designers of fork 8855 agreed on the fix. They differed only on whether it rides with the valuation unit, and it was put here as a separate row.

## 2026-12-23: what a second bracket does today (READREACH, `readreach/early-forms`, PR 9976)

`Session::bracket` is the one writer of a session's brackets. Where it is handed a new or moved one it forgets everything read over the brackets, so no form or reading of the old box is served over the new. A VALUE made before the move is still served:

- **Measured** (a throwaway row in `sym::tests`): `m = select(-x, y, z) - y` with `y` over `[0, 1]` and `z` over `[0, 2]`, made over `x` in `[-1, 9]`, reads `[-1, 2]`. After `param_over(x, [1, 2])` its `sign_within` answers a proven Zero, whether or not `m` was asked before. At `x = -1`, a member of the box `m` was made over, it is `z - y`. The identity test builds its forms over the brackets of now, and nothing says which box `m` speaks for.
- **A deferring session's `Pending::Zero`** has the same shape (read, not measured): it holds the enclosure read when the decision was taken, and is discharged over the brackets of later.
- **Where a bracket moves today**: tests alone. Three editor-core rows (`m10_6_clearance_assertion_interval`) evaluate one document over two boxes in one session.

**What would retire** if a session's brackets could not move, with the refusal in `Session::bracket`: the read door's `Memo::moved` and `bare` and the rule for a zero across a move, the forgetting in `Session::bracket`, and the rows that move a bracket (`sym::read`'s, `sym::point`'s, `sym::tests`' and `sym::bracket_rows`), with the three editor-core rows opening a session for each box. A first bracket after a bare `param`, or of a parameter minted outside the session, is a second binding too, and the refusal has to say so.
