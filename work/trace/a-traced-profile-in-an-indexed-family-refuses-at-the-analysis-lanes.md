---
id: a-traced-profile-in-an-indexed-family-refuses-at-the-analysis-lanes
kind: issue
title: A profile drawn on a frame inside an indexed family member refuses Undrawn at every lane but f64
status: open
opened: 2026-10-29
priority: P2
cost: M
---


Found by INTENT stage 6 PR C (`work/intent/a-sketch-continues-tangent-to-a-surfaces-trace.md`).

At a lane other than f64, a profile drawn on a frame resolves its
first pass against traces read off the nominal document's f64
evaluation (`LaneEnv::nominal_results`, `crates/editor-core/src/eval/wire.rs`).
An indexed family's member is evaluated with `nominal_results: None`
(`crates/editor-core/src/eval/members.rs:227`). The nominal results hold
the family, not the member, so no trace of the member can be read off
them. A traced profile inside a member therefore resolves
`TraceStepFault::Undrawn` (`crates/editor-core/src/trace.rs:327`) at the
Dual, Interval and symbolic lanes. At f64 it builds.

No scene writes such a family today; C's scenes are all outside one.

**Done when** a member's first pass reads the traces off the member's
own nominal evaluation. One way is for the member pass to evaluate the
member at the nominal bindings once, as `evaluate_at_descent` does for
the whole document. A test then draws a traced boss inside an indexed
family and evaluates it at the Interval lane.

## Read 2026-12-26 (nothing run)

Does the gap still stand, now that the code it cites has moved? Yes.
`LaneEnv` holds no nominal results any more. They are passed to `eval_node`
as `beside`, and the refusal is now made in one place: the `eval_family`
closure in `crates/editor-core/src/eval/mod.rs` calls `eval_node` with
`(op_env, None)`, under a comment that says a member reading a trace
"resolves at the nominal lane alone". `None` leaves `traces.faces` empty, and
`crates/editor-core/src/trace.rs` turns that into `TraceStepFault::Undrawn`.
Two of the parts a repair needs are already there. `eval_family`
(`eval/members.rs`) binds each member's index into the nominal environment
too, and passes it on as the member's `LaneEnv::nominal`. The whole document's
nominal evaluation (`nominal_ev`) is built wherever `doc_reads_a_trace` holds
at such a lane, so it holds this family, member by member.
What is missing is a `Results` over that evaluation seen from one member, as
the lane's own results are by `overlay.at(&bound)`. So a second evaluation
of the member is likely not needed: `Overlay` (`eval/members.rs`) is generic
over the scalar, so one over the nominal results can be built the same way and
its view at the member handed to the closure in place of `None`.
