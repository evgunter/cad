---
id: the-n-ary-folds-build-or-refuse-turns-on-member-order
kind: issue
title: The n-ary fold discards records step by step, so member order can decide whether a near-band chain builds or refuses
status: dispatched
opened: 2026-12-06
priority: P1
cost: M
design: true
branch: topo/op-lineage-class
---


Split off the glued-class fork (`[ev]` PR 8544, 2026-12-06), whose three designers agreed it is a separate question and not settled there.

**The exposure (worked out by a designer, not yet built).** The n-ary fold (`crates/topo/src/boolean/nary.rs`) keeps one record per glued top at each step and discards the others. Take three coplanar-ish tops A, J, K where J's record holds all three within ε but A's does not hold K. Then order A, J, K keeps A's record and refuses at K, and order J, A, K keeps J's record and builds. Under PR 8544's rule (some record of the class holds every moved cell) the same holds step by step: no step-local rule removes it.

**Measured near it** (probe, `topo/merge-flatten-probe` @ `add77cf82a`, `fold_class_spread`): the fold row's tilt-across-y scene (s = 0.4ε) BUILDS n-ary and REFUSES as the binary chain `(A∪J)∪K` (in band at 3.7ε, the coplanar-merge output stage); the REFS chain probe's lever scene at length 100 refuses n-ary (`OneRecordUncertified`, 40.4ε) and builds binary with two tops. Every built scene leaves each point ≤ 0.96ε from its plane.

**The two ratified texts in tension:** `[operations.operators]` lets operand order pick the description; DESIGN.md also says an order that refuses where another builds is a kernel defect. The question for designers and Ev: within one n-ary call, and between an n-ary call and its spelled-out binary chain, may order decide build-or-refuse; and if not, where is each class's record decided?

- 2026-12-06 — (TOPO class-read lane, branch `topo/glued-class-read`) **The Boolean's glue keeps only its census's record.** The class reading (`one_record::mint`) lets the merge keep any record of the run that holds, but the Boolean's glue (`ops::OneRecordTokens::of_result`) offers it only the record its key census kept. The glue's verdict was read over that move (`glue::GlueCensus`, `carrier_pair::glue_extent`). The lever scene at C = 30 long (`a_fold_step_reads_the_faces_it_moves_against_the_kept_record`, `crates/topo/tests/a_glued_class_is_read_whole.rs`) therefore refuses n-ary, typed `ClassUnheld` definite, 12.4ε. Yet C's own record holds A's and B's top cells within 0.4ε, so a fold that kept C's record would build. Whatever this fork decides about order bears on that choice too.
- 2026-12-09 — (TOPO class-read lane, PR 8550's review fix pass) **Member order decides a two-member Union.** Probe by review R2 of PR 8550 (`a_staircase_across_a_filled_notch_prints_its_end`, branch `topo/review-8550-18c83545`), now pinned as `a_staircase_across_a_filled_notch_turns_on_member_order` (`crates/topo/tests/a_glued_class_is_read_whole.rs`). A U-shaped block whose lands stand 1.5ε apart, united with a brick filling the notch whose top stands midway: "U then fill" keeps a land's record (the glue's census) and refuses `BooleanError::ClassUnheld` in band (1.5ε, `NaryRefusal::Judgement`); "fill then U" keeps the fill's record, which holds all three tops, and builds.. The refusal now says the record the glue keeps does not hold, not that no record does, and its recourse names member order and this row.
