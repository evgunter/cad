---
id: a-walk-reading-past-is-a-sign-its-one-constructor-keeps-off-zero
kind: issue
title: The composite walk's Reading::Past holds a Sign its one constructor keeps off Zero, and the left/far parameters it feeds admit one
status: open
opened: 2026-12-06
priority: P4
cost: E
---


Found by PR 8365's review (BOXFINISH arc-turn), in the class sweep for
a `Sign` whose `Zero` its one constructor excludes, at a spelling that
sweep did not match: a `Sign` as a tuple-variant payload.

`geom_brep::curve_face::composite::walk::Reading::Past(Sign)`
(`crates/geom-brep/src/curve_face/composite/walk.rs`, enum `Reading`,
line 132) is built only as `Ok(s @ (Sign::Positive | Sign::Negative))
=> Reading::Past(s)` (line 209). Its payload flows into the `left: Sign`
and `far: Sign` parameters of `bisect_row`, `reach`, `within_the_band`,
`knot_crossing`, `near_end` and `past_the_end`, which therefore admit a
`Zero` no caller passes.

Row 0: a two-valued payload (`geom_core::NonzeroSign`) minted at that
one arm, with the parameters taking it, makes the `Zero` unwritable.
Local to `walk.rs`.
