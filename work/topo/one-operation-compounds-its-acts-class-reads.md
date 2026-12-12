---
id: one-operation-compounds-its-acts-class-reads
kind: issue
title: Within one operation the class reading reads an earlier act's output, not the operands through lineage: the n-ary fold's steps and a Boolean's glue then its output merge can compound past ε
status: closed
pr: 8925
branch: topo/op-lineage-class
opened: 2026-12-09
priority: P1
cost: M
design: true
closed: 2026-12-11
---

Filed by the TOPO class-read lane (branch `topo/glued-class-read`, PR 8550, 2026-12-09). That lane landed half of the `[ev]` PR 8544 rule: the token is minted only by a class reading (`one_record::mint` → `worst_cell`, `crates/topo/src/one_record.rs`), which bounds each moved face's cells and its own plane against the kept record over the face's region. It did not land the rule's second half, which this row holds.

**The rule.** DESIGN `[verdicts.closeness]` (8544's head): "The bound is the operation's: however many acts one operation runs, each reads the cells and descriptions its operands handed it, through the operation's lineage, never what an earlier act of it left."

**Where the code reads an earlier act's output instead:**
- **The n-ary fold.** Each step joins the next member to the accumulation, which is the previous step's built result (`crates/topo/src/boolean/nary.rs`, `nary_boolean`'s fold loop, `let acc = steps.last()…`, line 778 at `18c8c955d1`). A step's glue therefore reads the moved faces against a record that an earlier step's merge may already have stretched over faces it absorbed. That earlier merge deleted their vertices, so its ε is spent and not re-read. Step k can add another ε.
- **A Boolean's glue followed by its output merge.** `finish_output` (`crates/topo/src/boolean/ops.rs`, `glued.act(body, tol)?;` then `body.merge_coplanar_faces_unjoined(tol)?`, lines 3575–3576 at `18c8c955d1`). The glue's tokens act first, moving faces onto the kept record. The merge's run then reads the result, where those faces already wear the kept record, so the merge mints nothing for them and reads only the records that remain. A face the glue moved by up to ε can then sit in a run whose other records the merge reads against the same kept record, with no read back to the operand cells the glue moved.

**What fixing it takes.** Each act of one operation reads the operands' cells and records, carried through the operation's lineage (`Descendants`, `MemberLineage`). It never reads the cells and records an earlier act left. For the fold, that means the members' faces through `MemberLineage`. For the Boolean, it means the glue and the merge reading one class together over the operand faces. Measure it the way PR 8544's probe did: the fold scenes and a glue-then-merge scene whose total drift exceeds ε while every act alone holds.

- 2026-12-10 — (TOPO op-lineage lane, branch `topo/op-lineage-class`) **Built for both sites.** *The fold:* before any step, `nary.rs` `one_description_per_class` links the members' faces by the judgements' one-carrier verdicts, reads each class once across every member's own cells and records (`one_record::mint_across`, the first-listed record in member order that holds every cell), and re-charts each member's class faces onto the kept description (`Across::act_on`) before the steps run; a class no member's record holds refuses `NaryRefusal::Class` before any step. *The Boolean:* the glue no longer acts. `ops::GluedClasses::of_result` lowers its one-carrier pairs to classes of the result's faces, still wearing the operands' records (A's listed before B's), and `finish_output` hands them to the merge (`merge_coplanar_faces_glued_unjoined`), which reads each class together with the runs it meets in one reading over the pristine result (`Body::class_token`) and acts once. Rows: `a_glue_and_the_merge_after_it_read_one_class` (`one_record_rows.rs`), `a_class_across_members_is_read_in_no_order` (`crates/topo/tests/`), `a_chain_of_glued_pairs_is_read_as_one_class`, `a_fold_given_two_zeros_whose_ends_stand_in_band_keeps_the_record_that_holds_all_three`. Two more acts in one operation that read an earlier act's output were found by the sweep and filed: `a-second-act-in-one-operation-reads-the-firsts-output`.

## Closed 2026-12-11

PR 8925 merged at a2462a4410 (dual Opus FULL review, fix pass done; MUST 3 argued unreachable on a real Boolean). Follow-ups: `a-second-act-in-one-operation-reads-the-firsts-output` (P2), `a-glued-records-face-outside-the-lowered-moves-meets-a-moved-face-by-the-margin-ladder` (P2), `the-n-ary-pre-fold-re-charts-members-whose-descriptions-already-agree` (P3).
