---
id: the-placement-editor-evaluates-the-whole-document-from-nothing-on-the-ui-thread
kind: issue
title: Adding or removing a mate evaluates the whole document from nothing on the UI thread
status: open
opened: 2026-12-22
priority: P3
cost: E
---

Found by the sweep of `ux/certify-cone` for whole-document evaluations handed no earlier run.

`DocSession::drafted` (`crates/viewer/src/session.rs`) evaluates the committed document with `evaluate(doc, None, ..)`, on the thread that performs the operation. `SessionOp::AddMate` and `SessionOp::RemoveConstraint` reach it, so each costs a whole evaluation. The session holds the landed evaluation, which is usually of that very document. The reuse rules are `evaluate`'s own (`PriorRefusal`), so no caller has to decide what is still valid.

**Not measured.** The cost is read off the call site.

Done when the call takes the landed run as its prior, held by a count of the nodes evaluated (`EvalCounters::nodes_run`).

Re-banded P2 to P3 on 2026-12-24: the half that ran at every draft, `bundle_judged`, now takes the landed run, and what is left runs once per press.
