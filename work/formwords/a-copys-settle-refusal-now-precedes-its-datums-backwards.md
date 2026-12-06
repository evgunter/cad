---
id: a-copys-settle-refusal-now-precedes-its-datums-backwards
kind: issue
title: A copy reading a near-pole datum now refuses on its own settle before the datum's chart can refuse backwards
status: open
opened: 2026-12-01
priority: P4
cost: E
---


Found by review of the fix for
`a-datum-readers-reach-counts-the-datums-origin-twice`.

A copy now decides the datum charts its reads hold after
`solve_bundle`, because their reach needs the copy's solved motion
(`crates/editor-core/src/eval/wire.rs` `fold_with`: `solve_bundle` near
line 1086, then the passed charts' `carries` near line 1104). Before
that fix, the passed charts were decided first.

So a refusal from the copy's own settle (its slides' span or
independence, a read slide) now comes before a datum's `Backwards`. Such
a refusal names the copy's constraint where it used to name the datum's
orientation. Only a copy whose own settle refuses while reading a
near-pole datum is affected. No row reaches this case today.

One fix is to decide the pole verdicts first over a reach that needs no
motion (the fold arm, as before), then the conditioning over the motion.
Another is to accept the order, since both refusals are true.
