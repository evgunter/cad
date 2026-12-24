---
id: a-family-slots-member-fault-repeats-the-nodes-failure-words-in-properties
kind: issue
title: A slot's note in Properties says the node's failure words a second time, beside its status
status: open
opened: 2026-12-05
priority: P3
cost: M
---


Found by the GRAPH unit `graph-status-in-properties`'s sweep for every
surface that draws a node's failure words (GUI-DESIGN G4: "a failure is
said in words once, in its node's status"), and widened to the class
in its review (PR 8412).

**The class.** A slot row in the Properties pane says why its value
does not read (`crate::props::SlotFault`, drawn under the row by
`pane::properties`' `slot_notes` / `reading_faults`), and a family
slot says its members' refusals (`props::MemberValues::refusals`).
Where the same refusal is what the evaluation records against the node,
the node's status section at the top of the same pane
(`pane::status::status_ui`) says it too, so one failure is put into
words twice in one pane. The census
`node_badges::a_failures_words_have_one_drawer` cannot see this: the
words reach the slot as an already-spoken `String`, computed from the
document by `props`, not read off the run.

Every arm, with its disposition (none verified against a live
document):

- `SlotFault::Eval(EvalError)` — **a duplicate**. The node fails as
  `NodeErrorKind::Expr` ("the expression at slot X failed to evaluate:
  {source}"), and the slot note says "X: {source}", so the
  `EvalError`'s words appear twice.
- `SlotFault::Members { said }` — **a duplicate**.
  `MemberFault::slot_fault` builds `said` as
  `spoken_by(&MemberFault::node_error(), doc)`: the kernel's words for
  the refusal the evaluation records (`NodeErrorKind::TwoBinders`, or a
  member count's `MemberCountFault::node_error`).
- `props::MemberValues::refusals` — **probably a duplicate**. Each line
  is `refused at k = …: {error}` for a member whose slot refused, and a
  family whose member refused fails as `NodeErrorKind::MemberRefused {
  source, .. }` carrying that member's refusal; whether the words agree
  byte for byte is unchecked.
- `SlotFault::NoExpression` — **not a duplicate**: the words are this
  crate's own sentence about a broken `Node::slots`/`Node::expr`
  postcondition, not the kernel's refusal.
- `SlotFault::Unresolved(LowerFault)` — **not a duplicate**: a name
  typed into a draft, read before it commits; a committed node never
  carries it, so there is no status to repeat.

This is a design question about what a slot note is for once the
status says the failure, not a one-arm fix: a half-fix of one arm is
worse than the class standing. Candidate answers: the slot note points
at the status ("see its status") while the node carries the same
refusal, or the note says what is wrong with THIS slot in words of its
own and the status the node's whole refusal.

Unverified sketch of a red row: set the startup extrude's distance to
an expression that fails to evaluate, select the extrude, and count the
frame's painted lines containing the `EvalError`'s source text
(`app::properties_pane_tests`' `Driven`, as in
`a_failure_is_said_once_in_the_whole_frame_and_the_failed_badge_leads_to_it`);
expected 2 today, 1 once fixed.
