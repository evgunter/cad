---
id: a-handed-fold-step-records-no-section-rows
kind: issue
title: A fold step handed its verdicts records no section rows, where deciding them records them
status: open
opened: 2026-12-14
priority: P2
cost: M
---

Filed by SPLICE lane H. The lane builds DM4's "a handed verdict builds what deciding it builds" (`crates/editor-core/REFERENCES.md`, "A decision has one form, and is made once"), on branch `splice/handed-verdict-one-form`. Filed here because the build leaves this one branch standing.

## What

`glue::section_door` (`crates/topo/src/boolean/glue.rs`) builds the section table the same way under either kind of verdict. It records its coincidence rows only where the operation decides its own (`recorded = decls.verdicts != Verdicts::Given`). The decisions behind those rows are carrier-level: a sphere's centre on an axis, coaxial tori, crossing cylinders' radii and axes. A fold step makes them again over its own faces and records none of them. So a handed step and a deciding one still differ in their rows here. A row they would record has no route to a judgement's row.

## Why the lane did not close it

A step's face-pair row has to restate a judgement's row (`nary::restated_rows`), or `editor-core`'s `in_member_space` refuses it once its accumulation face is merged across members. The lane could not argue that every section row a step records has a judged row to restate:

- **The tool-material fold has no judgement.** `nary::tool_parts` / `cut_by_material` hand a face–face record's meaning, `GivenDecision::Rest { read: None }`, and no judgement runs. A section row recorded by one of its steps (two bolts' cylinders, say) has nothing to restate. `a_tools_seat_is_taken_and_decided_nowhere` (nary.rs) pins that no step of that fold records a carrier pair's row.
- **The region and the band differ.** A step reads the table over `meet(hull(accumulation), hull(member))`, and the judgement over the two members' hulls. Its faces are pieces of the judged faces, or merged across members. A worn member wears the class's kept description (`one_description_per_class`). So whether a coincidence reads Zero, and on what margin, is not shown to match the judgement's reading at the band's edge.

## Wanted

Either of these:

- the section decisions are handed with the verdicts, so a step records the judgement's rows;
- or a step's section row is restated by lineage to the judged row of the same member faces and relation, shown always to exist.

The tool-material fold needs its own answer: records only, nothing judged.
