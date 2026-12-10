---
id: one-operation-compounds-its-acts-class-reads
kind: issue
title: Within one operation the class reading reads an earlier act's output, not the operands through lineage: the n-ary fold's steps and a Boolean's glue then its output merge can compound past ε
status: dispatched
opened: 2026-12-09
priority: P1
cost: M
design: true
branch: topo/op-lineage-class
---

Filed by the TOPO class-read lane (branch `topo/glued-class-read`, PR 8550, 2026-12-09). That lane landed half of the `[ev]` PR 8544 rule: the token is minted only by a class reading (`one_record::mint` → `worst_cell`, `crates/topo/src/one_record.rs`), which bounds each moved face's cells and its own plane against the kept record over the face's region. It did not land the rule's second half, which this row holds.

**The rule.** DESIGN `[verdicts.closeness]` (8544's head): "The bound is the operation's: however many acts one operation runs, each reads the cells and descriptions its operands handed it, through the operation's lineage, never what an earlier act of it left."

**Where the code reads an earlier act's output instead:**
- **The n-ary fold.** Each step joins the next member to the accumulation, which is the previous step's built result (`crates/topo/src/boolean/nary.rs`, `nary_boolean`'s fold loop, `let acc = steps.last()…`, line 778 at `18c8c955d1`). A step's glue therefore reads the moved faces against a record that an earlier step's merge may already have stretched over faces it absorbed. That earlier merge deleted their vertices, so its ε is spent and not re-read. Step k can add another ε.
- **A Boolean's glue followed by its output merge.** `finish_output` (`crates/topo/src/boolean/ops.rs`, `glued.act(body, tol)?;` then `body.merge_coplanar_faces_unjoined(tol)?`, lines 3575–3576 at `18c8c955d1`). The glue's tokens act first, moving faces onto the kept record. The merge's run then reads the result, where those faces already wear the kept record, so the merge mints nothing for them and reads only the records that remain. A face the glue moved by up to ε can then sit in a run whose other records the merge reads against the same kept record, with no read back to the operand cells the glue moved.

**What fixing it takes.** Each act of one operation reads the operands' cells and records, carried through the operation's lineage (`Descendants`, `MemberLineage`). It never reads the cells and records an earlier act left. For the fold, that means the members' faces through `MemberLineage`. For the Boolean, it means the glue and the merge reading one class together over the operand faces. Measure it the way PR 8544's probe did: the fold scenes and a glue-then-merge scene whose total drift exceeds ε while every act alone holds.
