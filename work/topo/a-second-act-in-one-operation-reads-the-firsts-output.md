---
id: a-second-act-in-one-operation-reads-the-firsts-output
kind: issue
title: Two operations still run a second act on what their first act left: the Boolean's merge after parting and the partial revolve's closing merge
status: open
opened: 2026-12-10
priority: P2
cost: M
refs: [one-operation-compounds-its-acts-class-reads]
---

Found by the sweep of the TOPO op-lineage lane (branch `topo/op-lineage-class`), which built `[verdicts.closeness]`'s "the bound is the operation's" for the n-ary fold and for a Boolean's glue and its output merge (`one-operation-compounds-its-acts-class-reads`). Two other operations run a second record act on the body their first act left:

- **The Boolean's merge after parting.** `merge_after_parting` (`crates/topo/src/boolean/ops.rs:1554`, called at `:1407` and `:9187`) runs `merge_coplanar_faces_unjoined` again after `finish_output` (`:1376`), whose merge has already read the glue's classes and left their faces on one record. The second merge's runs read the first merge's output: a face the first merge left on a kept record is not read again, and a run that adds another record to it is read against that record alone, not against the operand cells the first act moved. No scene is known to reach it; the parting merges only faces a parted rider split.
- **The partial revolve's closing merge.** `finish_partial` (`crates/sweep/src/revolve/partial.rs:185`) leaves the caps on one record by `Body::one_record_across` (`:542`), then `closing_merge` (`:258`, the merge at `:319`) reads the result. Each smooth verdict joins the same two caps, so the merge has no other record to read beside them today; the shape is the same.

What fixing it takes: the second act reads the class the first act decided, through the operation's lineage (as `finish_output` now hands the glue's classes to its merge, `merge_coplanar_faces_glued_unjoined`), or the two acts become one.
