---
id: nary-judgement-body-doc-says-no-records-are-carried
kind: issue
title: NaryJudgement::body's doc says the judgement runs with no records carried in; BooleanInputs::of carries both members' records, as DM5 requires
status: closed
opened: 2026-12-07
priority: P3
cost: E
closed: 2026-12-07
pr: 8685
---


Found by both designers weighing PR 8684 (fork 4), 2026-12-07.

The doc of `topo::boolean::nary` `NaryJudgement::body` says the judgement "is run with no records carried in … the members' own records reach the result through the fold steps". The code passes `BooleanInputs::of(members[a].body, members[b].body)`. That carries each member's own records (`a.records().carried()`), and `Glue::of` copies `records_a` and `records_b` from it.

The code is right. DM5 (`crates/editor-core/REFERENCES.md`): "a meeting one operand already decided is that operand's record, carried". What is true of the judgement is that its coincidence rows are only the two members' cross touches.

**Fix:** re-word the doc to say that.
