---
id: a-margin-bearing-handed-decision-has-a-row-by-convention
kind: issue
title: That a handed decision with a margin has a judged row is held by convention, through two parallel Options
status: open
opened: 2026-12-15
priority: P3
cost: E
---

Filed by SPLICE lane H on PR 9310 (review findings, both reviewers).

## What

A fold step's handed pair restates the judged rows of its verdicts (`nary::given_pairs`, `nary::restated_rows`). Two parallel `Option`s carry what that needs:

- `PairVerdict.row: Option<JudgedRow>` (`crates/topo/src/boolean/nary.rs`), none for a face–face record's meaning (`tool_parts`);
- the decision's margin: `GivenDecision::Rest { margin: Option<MarginDiag> }` and `Continuation` (`crates/topo/src/boolean/mod.rs`), none for a record's meaning.

That a decision with a margin has a judged row, and one with none has none, holds only because the two constructors (`run_members`' judgements, `tool_parts`) set both alike. The step records a row exactly where the margin is `Some` (`verify_glued_contacts`). `restated_rows` restates it to the judged rows, and `unreachable!`s where there are none. Nothing in the types ties the two.

## Wanted

One `Option` holding both, the judged row and the margin it records: a handed decision either carries its judgement's row and margin together, or is a record's meaning and carries neither.
