---
id: a-dual-build-of-a-traced-profile-runs-a-whole-nominal-build-inside-itself
kind: issue
title: A dual build of a document that reads a trace runs a whole nominal f64 evaluation inside itself, so it finishes twice
status: open
opened: 2026-12-20
priority: P3
cost: M
---


## The finding

Found by the replay switch's review (PR 9610), pinned by its row
`editor-core` `review_replay_switch_rows::a_traced_profiles_dual_build_runs_its_nominal_build_inside_itself`
and by the finish-count row's second named exception
(`a_dual_builds_gate_refuses_where_its_record_does::a_dual_build_runs_its_plain_builds_finishes`).

`editor_core::eval::evaluate_at_descent` builds `nominal_ev`, a whole
`f64` evaluation of the document, wherever the document reads a trace
(`doc_reads_a_trace`) and the lane's own results do not serve as the
nominal (`ProfileLane::nominal_results` is `None`, as at every lane but
`f64` over the nominal). A dual build of the traced boss therefore runs
its own finishes and the nested build's: 4 against the plain build's 2.

Since the switch, a dual build is a gated build in its own right, whose
base values are the nominal's bit for bit (the copy-out rows), so the
nested build re-derives what the dual build's bases hold.

## Asks

Read the trace's nominal off the dual build's own bases (or its value
channel) where the lane is a dual over no box, and build no nested
evaluation; drop the row's exception.
