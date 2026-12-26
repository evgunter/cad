---
id: split-half-side-words-are-spelled-at-three-sites
kind: issue
title: SplitHalf/PlaneSide side words are spelled at three sites (topo, editor-core eval, viewer tree)
status: closed
closed: 2026-12-24
opened: 2026-10-02
priority: P4
cost: E
---

Found by the review of PR 3797 (TQUERY). The words for a split's two
sides are written out at three sites:
- `topo::PlaneSide::word` (`crates/topo/src/splitting/mod.rs`, added
  by PR 3797 for split's refusals);
- `editor-core`'s `SplitHalf` match in `eval/mod.rs` (the
  `SplitHalf::Above => "above"` arm in a node error's `Display`);
- `viewer::nodes::split_half_label` (`crates/viewer/src/nodes.rs`), which
  is CHROME/DOORS ground.

The two `SplitHalf` sites could share one `SplitHalf` word in
editor-core. Whether they also read through `PlaneSide::word` depends
on whether `SplitHalf` maps onto `PlaneSide` (it has no `On`).

## Moved to WIRETAIL (2026-10-17)

WIRE's priority-seam cut moved this row, keeping its id and body: WIRE keeps its P0–P2 rows and the E rows that ride with them.

Signed (WIRE orchestrator).

Moved from WIRETAIL to REFS on 2026-11-20, by `git mv`, when WIRETAIL merged into REFS: WIRETAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one REFS carries.

## Closed

editor-core's `SplitHalf::name` is the home, and the viewer's copy is
gone. topo's `PlaneSide::word` stays: it has a third side, `On`, and
topo does not see editor-core.
