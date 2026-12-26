---
id: main-red-an-arc-verbs-slab-over-a-box-reaches-three-other-stages
kind: issue
title: Main red (slow set): each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage reads three cells at other stages
status: closed
opened: 2026-12-13
closed: 2026-12-24
priority: P3
---


`sweep` `tests/a_sweep_keeps_the_frame_it_is_handed.rs` `each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage` (a slow-set row) is red on a clean `origin/main` at `7fb38a8d7`, measured 2026-12-13 in its own worktree and target directory at the default ε. Three cells read stages other than their pins:

- split circle ±1e-6: pinned door "MappedSource", got door `Op { source: DescriptionUncertified { .., error: Escalated { check: ChartResidual, .. } } }`;
- bulge cw ±1.5625e-11: pinned door "MappedSource", got finished;
- fillet ±1e-6: pinned validation "gate: CarrierLineCircle", got validation `Escalated { gate: LineSpan, .. }`.

PR 9136's hosted slow set (job 151229224869, head `fcc970848`) reads the same three cells; the row runs there because that PR edits the test file.

`work/boxfinish/log.md` records a lane that saw the same three cells move between the 2026-12-11 and 2026-12-12 nightlies, called none of them a worse stage, and filed the row on GREEN at P3. No such row is on main as of `7fb38a8d7`, so if that filing lands, this row is its duplicate. `work/pcert/at-the-symbolic-scalar-a-cylinder-ruling-holds-no-coordinate-line.md` names the test, but not this failure.

Owed: the decisions that moved each cell, and a re-baseline with a history sentence for each new stage that is right, or a fix where one is not.

## Closed (2026-12-24, tracker clean-up): fixed

`STAGES` in `crates/sweep/tests/a_sweep_keeps_the_frame_it_is_handed.rs` is re-pinned at the stages these rows report, and its doc names PR 8960 as the cause. The two rows on this test close together.
