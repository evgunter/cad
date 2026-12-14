---
id: main-red-three-arc-verbs-slabs-reach-another-stage-over-their-box
kind: issue
title: Main red (slow set): each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage, three verbs (split circle, bulge cw, fillet) reach another stage than pinned
status: open
opened: 2026-12-13
priority: P1
cost: E
---


Seen by BOXFINISH's lane-partings unit (PR 9112, 2026-12-13). The PR
edits `crates/sweep/tests/a_sweep_keeps_the_frame_it_is_handed.rs` (a
count in another row), so its slow set runs this file's slow rows, and
this one reds. It reds the same way on `origin/main` `ee132aa551`, run
locally (527 s), so it is not the PR's.

`sweep` `a_sweep_keeps_the_frame_it_is_handed::each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage`:

```
split circle ±1.0000000000000002e-6: pinned door "MappedSource", got door: Op { source: DescriptionUncertified { edge: Keyed(EdgeKey(5v1)), error: Escalated { check: ChartResidual, … } } }
bulge cw ±1.5625e-11: pinned door "MappedSource", got finished
fillet ±1.0000000000000002e-6: pinned validation "gate: CarrierLineCircle", got validation: Escalated { site: SegmentPair(…), gate: LineSpan, … }
```

Which merge moved them is not bisected. The row costs ~530 s locally,
so it is also far past the slow set's budget.
