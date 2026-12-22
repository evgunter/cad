---
id: at-the-pair-a-profile-lane-replay-refuses-with-no-escalation-where-a-run-with-no-session-escalates
kind: issue
title: At the pair a profile's lane replay refuses at step 1 with no escalation and no structure refusal, where the same run with no session escalates path_junction_turn at step 2
status: open
opened: 2026-12-12
priority: P2
cost: M
---


(Filed 2026-12-12, measured on PR 8496 at its head `1e485c72ea`.)

**Measured.** Two documents evaluated over their whole analysed box at
`Sym<Interval>`: the filleted bracket
(`crates/editor-core/tests/m10_7_r2_probes_interval.rs:58`, `bracket(1e3, tol)`)
and the segment boss
(`crates/editor-core/tests/m10_10_r1_probes_interval.rs:73`,
`segment_boss(1e3, tol)`), at the default ε. The profile node of each
refuses in both runs, with a different finding:

- **No session installed** (every value computed at `Interval`, no
  decision answered by an expression, the structural question answering
  nothing):
  `ProfileLaneReplay { loop_: 0, member: [], step: 2, structure: None }`,
  its log holding one escalation,
  `Indeterminate { margin: MarginDiag(Invalid), terminal_sliver: false, band: Band { zero: 1e-9, escalate: 1e-8 }, predicate: Some("path_junction_turn") }`.
- **In a session**, at the pair with every symbolic rule off (a zero
  budget, `SymRules::none()`, `SymRetry::none()`), and the same at the
  shipped dials:
  `ProfileLaneReplay { loop_: 0, member: [], step: 1, structure: None }`,
  its log EMPTY, the node's receipt counting one numeric decision.

With the structural question made to answer nothing under a zero budget
(the three-line patch of
`analysis/boxfinish/plain-box-differential/instrument.patch` to
`geom_core::sym::question::asked`), the session run gives the first
finding again, and plain `Interval` over the same box (its axis door
re-opened for the measurement) gives the first finding too. So the
second finding follows from an answer of the structural question
(`crates/geom-core/src/sym/question.rs:74`); which ask, and what the
replay then refuses on, is not measured.

**Why it is filed.** The second finding has no cause on it: no
escalation, and no structure refusal (`lane_replay_refusal`,
`crates/editor-core/src/eval/wire.rs:2170`, mints `structure: None` for
every refusal that is not a path's structure refusal). The drive reads
such a leaf through its error-enum arm's fallback
(`crates/editor-core/src/drive.rs`, `classify_replay`, the `_` arm:
`Unsettled::Failed`) where the first finding is read off the escalation
log as an indeterminate decision naming its predicate. On these two
documents a drive at the rules-off dials serializes the same with and
without the question (sixteen leaves), so no drive text moved; what
moved is what a reader of the leaf is told. ERROR-DESIGN E12 says the
question chooses "between two spellings of one real value"; here its
answer changes which step refuses and whether the refusal carries a
cue.

**First thing to read**: the transition or path error the replay
raises at step 1 in a session (`profile::ReplayErrorKind`), and whether
a closed spelling of a director is what turns the step-2 indeterminacy
into it.
