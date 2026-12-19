---
id: a-named-span-of-width-at-the-pair-binds-with-no-session-installed
kind: issue
title: A named span of width binds at Sym<Interval> with no symbolic session installed, so a document is still evaluated over a box of width with no expression read
status: closed
opened: 2026-12-13
priority: P1
cost: M
branch: boxfinish/named-span
pr: 9196
closed: 2026-12-13
---

(Filed 2026-12-13 by BOXFINISH's plain-box lane, PR 8496, on its
review.)

**The finding.** PR 8496 retired building a document over a parameter
box of width at plain `Interval`: `Interval`'s axis door refuses a span
of width (`crates/editor-core/src/analysis.rs`, `AxisScalar for
Interval`) and the driver's expression-off mode is gone. The evaluation
service keeps one way round it. `Sym<T>`'s named doors
(`AxisScalar for Sym<T>`, `axis_of` and `axis_of_in`, near
`crates/editor-core/src/analysis.rs:605`) bind a span of width whether
or not a symbolic session is installed, and with none installed a
`Sym<Interval>` run computes every value at `Interval`, answers no
decision from an expression and is asked no structural question
(`geom_core::Expression::proves_zero` answers `None` outside a
session). So `evaluate::<Sym<Interval>>` over a box of width with no
session decides what plain `Interval` over that box decided — the
state ERROR-DESIGN E1 and E6 say no leaf is certified in. Nothing stops
a caller. Two rows evaluate that way today, and three bind a span of
width at the pair with no session and evaluate nothing (found by a
temporary panic in those doors whenever one bound a span of width with
no session installed, over the whole `editor-core` suite with the slow
set, 2026-12-13):

- `m10_6_clearance_assertion_interval::a_gap_redefined_at_the_symbolic_scalar_is_its_own_verdict`
  (`crates/editor-core/tests/m10_6_clearance_assertion_interval.rs:1426`);
- `a_symbolic_nodes_key_is_its_expression_and_its_number::every_replay_of_one_document_has_one_key_per_node`
  (`crates/editor-core/tests/a_symbolic_nodes_key_is_its_expression_and_its_number.rs:176`),
  whose third replay is under no session;
- binding only: `m10_3_driver_interval::the_parameter_door_widens_exactly_the_declared_axes`
  (`var_env_over::<Sym<Interval>, _>`),
  `m10_3_r2_probes_interval::the_point_scalar_door_refuses_by_bits_not_by_value`
  (`axis_of` at `Sym<Interval>`) and
  `intent_literals_a_definitions::a_defined_variable_carries_its_inputs_enclosure`
  (`var_env_over::<Sym<Interval>, _>`);

and `the_rules_off_pair_decides_as_a_run_with_no_session::the_pair_with_its_rules_off_decides_what_a_run_with_no_session_decides`
uses it as its instrument (the run with no session is what it holds
the rules-off pair to), so it moves with them.

**Final state.** A named span of width at the pair has no spelling
with no session installed, or refuses at the axis door as `Interval`
now does (`ParamBoxError::AxisUnrepresentable`). The rows above move:
each evaluates or binds in a session, or is re-cut to a box of no
width, or (the instrument row) holds the rules-off pair to something
else. `a_symbolic_nodes_key_is_its_expression_and_its_number`'s
`half_width` (ε/64) is chosen for its replay under no session, which
from ε/4 no longer builds, and moves with it.

**Not built in PR 8496**, by the review's instruction.

- 2026-12-13 — `boxfinish/named-span`: built as the typed refusal (a
  session is ambient state with no handle, so the no-spelling state
  would need one threaded through `evaluate`). `Sym<T>`'s named doors
  answer `SpanRefusal::NeedsSession` over a span of width with no
  session (`ParamBoxError::AxisUnbound`); the five rows above run
  in a session or at a box of no width; the instrument row's
  reference moves to a box of no width
  (`a_zero_budget_is_the_rules_off_baseline::the_pairs_numeric_channel_decides_at_a_point_what_plain_interval_decides`,
  numeric-channel parity; deleted at first, restored on review). A value
  bound in a session and read after it is the filed
  `a-sym-value-bound-in-a-session-is-read-after-it-as-plain-interval`.

## Closed (2026-12-13, PR 9196)

At the pair, a span of width binds only inside a symbolic session.
Outside one, the named doors refuse with
`ParamBoxError::AxisUnbound { why: SpanRefusal::NeedsSession, .. }`.
A zero-width span binds anywhere, judged by bits (`[-0.0, 0.0]` has
width). The rows that bound a width with no session bind in one. The
numeric-channel parity row at zero width stands.

A single FULL review and its delta read (Opus 5.5) were taken. The last
fix (one `AxisUnbound` constructor; `span_has_width` private) was read
by the orchestrator at 2323b43a2f.

Filed from the review:
- `a-sym-value-bound-in-a-session-is-read-after-it-as-plain-interval`
  (P2, design). The session guards binding, not reading. The "no
  spelling" state, a session handle threaded through evaluate, closes
  it.
- `the-kernels-symbol-constructor-binds-a-span-of-width-with-no-session`
  (P3), with its facts corrected.
