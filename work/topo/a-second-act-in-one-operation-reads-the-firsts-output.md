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

The PR 8925 reviews added four more, of which the last asks whether the rule binds edge acts at all:

- **The cut's tool fuse, then the Subtract.** `cut_by_material` (`crates/topo/src/boolean/nary.rs:1779`) first fuses the tool's resting solids n-ary (`tool_material`, `:1698`), which reads and acts on their classes, then subtracts the fused material from A. The Subtract's glue reads the fused body's records, which the fuse's acts already moved, not the tool solids' own.
- **Per-step cell verdicts on vertices an earlier step minted.** In the n-ary fold, each step's vertex-on-face and edge readings read vertices the previous step's intersection minted, on the accumulation, and not the members' cells. The binary chain refuses the same way (the member-order measurement on PR 8925: lever 3 refuses `VertexOnFace` in band at the second Boolean). Within one n-ary call that is one operation, and its steps read what earlier steps left.
- **The merge's sequential act gates.** `merge_coplanar_faces_staged` (`crates/topo/src/merge_faces.rs`) reads every class on the untouched body, but then acts component by component (`act(&mut surgery, …)`, `:2346`, `:2360`, `:2411`). Each act's write gate certifies the moved boundaries on the body as the earlier acts left it, so a later component's gate certifies edges that an earlier act re-described.
- **The edge-act chain in `finish_output`** (`crates/topo/src/boolean/ops.rs`): the merge (`:3573`), then `describe_minted_edges` (`:3583`), then `merge_slivers` (`:3584`), then `join_stage` (`:3594`). Each describes or joins edges on the body the previous stage left. Open question for a designer: does `[verdicts.closeness]` ("each reads the cells and descriptions its operands handed it") bind edge acts as well as record acts? If it does, these stages need the same treatment as the class reading. If it binds only record acts, the clause should say so.

What fixing it takes: the second act reads the class the first act decided, through the operation's lineage (as `finish_output` now hands the glue's classes to its merge, `merge_coplanar_faces_glued_unjoined`), or the two acts become one.
