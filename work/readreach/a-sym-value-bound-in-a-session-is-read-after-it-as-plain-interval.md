---
id: a-sym-value-bound-in-a-session-is-read-after-it-as-plain-interval
kind: issue
title: A Sym value bound inside a symbolic session and read after the session ends decides as plain Interval: the axis door guards binding, not reading
status: open
opened: 2026-12-13
priority: P2
cost: M
design: true
---

(Filed 2026-12-13 by BOXFINISH's named-span unit, PR 9196, on its
review's ruling: MINOR-1 and MINOR-2 as one row.)

**The finding, demonstrated by the review's probe.** PR 9196 makes
`Sym<T>`'s named axis doors refuse a span of width with no symbolic
session installed (`SpanRefusal::NeedsSession`,
`crates/editor-core/src/analysis.rs`, `named_span`). That guards the
BINDING only. A value bound by `AxisScalar::axis_of` inside
`fixture::in_session` and read after the session has ended decides as
plain `Interval`: for `x` so bound over `[-1, 1]`, `(x − x).sign_within`
is `Ok(Zero)` inside the session and `Indeterminate` on `[-2, 2]` after
it. The expression is still on the value; nothing reads it, because
the symbolic tier answers only while a session is installed.

No shipped path reads outside the session it bound in (the review
found none: every shipped `param_box` site evaluates and reads inside
one), hence P2. The suite's own idiom spelled the escape: two rows bound
an environment in a session and read it after
(`m10_3_driver_interval::the_parameter_door_widens_exactly_the_declared_axes`,
`intent_literals_a_definitions::a_defined_variable_carries_its_inputs_enclosure`);
PR 9196 moves their reads inside.

**What closes it** is the state PR 9196 deferred: a session that is a
value a caller holds, threaded through `evaluate` (an `EvalOptions`
field or a parameter), so that a `Sym` over a span of width is minted
against a session handle and read only where that handle is live. Then
the door's refusal and this escape are one: no spelling for either.
Today a session is ambient (`geom_core::sym`'s private thread-local,
entered only through `with_session` and its siblings). A design
question, so `design: true`; no item is scheduled for it.

- 2026-12-20 — moved from BOXFINISH to READREACH by the track split (BOXFINISH log, 2026-12-20).
