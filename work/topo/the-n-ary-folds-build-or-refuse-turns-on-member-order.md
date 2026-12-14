---
id: the-n-ary-folds-build-or-refuse-turns-on-member-order
kind: issue
title: The n-ary fold discards records step by step, so member order can decide whether a near-band chain builds or refuses
status: closed
pr: 8925
branch: topo/op-lineage-class
opened: 2026-12-06
priority: P1
cost: M
design: true
closed: 2026-12-11
---


Split off the glued-class fork (`[ev]` PR 8544, 2026-12-06), whose three designers agreed it is a separate question and not settled there.

**The exposure (worked out by a designer, not yet built).** The n-ary fold (`crates/topo/src/boolean/nary.rs`) keeps one record per glued top at each step and discards the others. Take three coplanar-ish tops A, J, K where J's record holds all three within ε but A's does not hold K. Then order A, J, K keeps A's record and refuses at K, and order J, A, K keeps J's record and builds. Under PR 8544's rule (some record of the class holds every moved cell) the same holds step by step: no step-local rule removes it.

**Measured near it** (probe, `topo/merge-flatten-probe` @ `add77cf82a`, `fold_class_spread`): the fold row's tilt-across-y scene (s = 0.4ε) BUILDS n-ary and REFUSES as the binary chain `(A∪J)∪K` (in band at 3.7ε, the coplanar-merge output stage); the REFS chain probe's lever scene at length 100 refuses n-ary (`OneRecordUncertified`, 40.4ε) and builds binary with two tops. Every built scene leaves each point ≤ 0.96ε from its plane.

**The two ratified texts in tension:** `[operations.operators]` lets operand order pick the description; DESIGN.md also says an order that refuses where another builds is a kernel defect. The question for designers and Ev: within one n-ary call, and between an n-ary call and its spelled-out binary chain, may order decide build-or-refuse; and if not, where is each class's record decided?

- 2026-12-06 — (TOPO class-read lane, branch `topo/glued-class-read`) **The Boolean's glue keeps only its census's record.** The class reading (`one_record::mint`) lets the merge keep any record of the run that holds, but the Boolean's glue (`ops::OneRecordTokens::of_result`) offers it only the record its key census kept. The glue's verdict was read over that move (`glue::GlueCensus`, `carrier_pair::glue_extent`). The lever scene at C = 30 long (`a_fold_step_reads_the_faces_it_moves_against_the_kept_record`, `crates/topo/tests/a_glued_class_is_read_whole.rs`) therefore refuses n-ary, typed `ClassUnheld` definite, 12.4ε. Yet C's own record holds A's and B's top cells within 0.4ε, so a fold that kept C's record would build. Whatever this fork decides about order bears on that choice too.
- 2026-12-09 — (TOPO class-read lane, PR 8550's review fix pass) **Member order decides a two-member Union.** Probe by review R2 of PR 8550 (`a_staircase_across_a_filled_notch_prints_its_end`, branch `topo/review-8550-18c83545`), now pinned as `a_staircase_across_a_filled_notch_turns_on_member_order` (`crates/topo/tests/a_glued_class_is_read_whole.rs`). A U-shaped block whose lands stand 1.5ε apart, united with a brick filling the notch whose top stands midway: "U then fill" keeps a land's record (the glue's census) and refuses `BooleanError::ClassUnheld` in band (1.5ε, `NaryRefusal::Judgement`); "fill then U" keeps the fill's record, which holds all three tops, and builds.. The refusal now says the record the glue keeps does not hold, not that no record does, and its recourse names member order and this row.
- 2026-12-10 — (TOPO op-lineage lane, branch `topo/op-lineage-class`) **Built as `[operations.operators]` reads: each class across the members is decided once, over all of them, before any fold step.** Measured with `member_order_probe` (`crates/topo/tests/a_class_across_members_is_read_in_no_order.rs`, ignored), every order of each scene, n-ary against its binary chain `((m0 ∪ m1) ∪ m2)…`, as (top faces across, faces): tilt across y (s = 0.4ε): n-ary builds (2, 6) in all six orders; binary builds in three, refuses in three (coplanar-merge output stage, in band). Fall along x (s = −0.48ε): both build (2, 6) in all six. Lever, length 1: both build in all six. Length 3: n-ary builds in all six; binary refuses in three (`VertexOnFace`, in band). Length 30: n-ary builds in all six; binary refuses in three (output merge, in band). Length 100: n-ary builds (2, 6) in all six; binary builds in all six but with three tops (3, 7) in three orders. Four stairs, 0.9ε each: n-ary refuses `NaryRefusal::Class` (`ClassUnheld`, in band) in all 24 orders, before any step. The staircase across a filled notch (two members) now builds in both orders with two faces across (`a_staircase_across_a_filled_notch_builds_in_either_order`). A spelled-out binary chain is several operations, each reading the one before, so it still turns on order; that is outside the operation's bound and outside this row.

## Closed 2026-12-11

PR 8925 merged at a2462a4410 (dual Opus FULL review, fix pass done; MUST 3 argued unreachable on a real Boolean). Follow-ups: `a-second-act-in-one-operation-reads-the-firsts-output` (P2), `a-glued-records-face-outside-the-lowered-moves-meets-a-moved-face-by-the-margin-ladder` (P2), `the-n-ary-pre-fold-re-charts-members-whose-descriptions-already-agree` (P3).
