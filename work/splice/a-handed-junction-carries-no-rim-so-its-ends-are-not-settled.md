---
id: a-handed-junction-carries-no-rim-so-its-ends-are-not-settled
kind: issue
title: A fold step handed a rim junction carries no rim or touch, so the junction-end settlement does not run for it
status: open
opened: 2026-12-15
priority: P2
cost: M
---

Filed by SPLICE lane H on PR 9310 (review findings, both reviewers), on branch `splice/handed-verdict-one-form`.

## What

A rim junction a fold step is handed carries only its margin: `GivenDecision::Junction { margin }` (`crates/topo/src/boolean/mod.rs`, the enum, about line 1693). The declaration door (`verify_glued_contacts`, the handed `Junction` arm, about line 8620) records the junction's row, restating the judgement's. Its `JunctionCert` has `rim: None` and an empty `Touch`.

`reduce.rs`'s junction-end settlement (about line 2527: `let Some((rim, touch)) = declared.junction_rim(..) else { .. }`) reads the rim with its touch, so it does not run for a handed junction. A decided one carries `Some(junction.rim)` and the touch its reader placed.

So DM4's principle, "a fold step handed a pair's verdicts builds the body and rows that deciding them would" (`crates/editor-core/REFERENCES.md`, "A decision has one form"), is met for the junction's row but not for its build.

## Why it is not just handed on

The rim is the deciding operation's circle and could be carried. The `Touch` is a placement of the judged faces' riding edges (`rim_wedge::touch`, a departures reading with its own margins). Handing it to the step's pieces would use a placement over faces it was not read over. Handing the rim with an empty touch changes what `reduce.rs`'s reader does: an end checked against an empty touch.

## Wanted

The step places the handed rim's touch against its own faces, a placement that decides nothing of the carriers, as a handed tangency's line is placed (`witness_span`). Then the handed junction carries its rim.

Witness for the row: `sweep` `a_rod_unions_with_what_ends_on_its_rim::a_fold_step_handed_a_rim_junction_records_its_row`.
