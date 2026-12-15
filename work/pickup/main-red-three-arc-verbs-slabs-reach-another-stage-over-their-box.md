---
id: main-red-three-arc-verbs-slabs-reach-another-stage-over-their-box
kind: issue
title: Main red (slow set): each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage, three verbs (split circle, bulge cw, fillet) reach another stage than pinned
status: closed
opened: 2026-12-13
priority: P1
cost: E
closed: 2026-12-15
branch: pickup/arc-verbs-slab-stages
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

## Closed (2026-12-15, PR 9321)

Bisected on hosted `probe.yml` (the row alone, default ε) to merge 49 `06d3bd1b3`, **PR 8960** (`sym/lowterms`, the lowest-terms normal form); merge 47 is green and 48 is a STATUS render. All three cells moved there together and stayed put through `ee132aa551`.
- The clockwise bulge's narrow-box door now decides its mapped-source residual and the slab **finishes**. Its cell is pinned `finished`, so the unit-theorem and member assertions now run on it, and they hold.
- Two wide-box refusals stop at another reading. The split circle stops at an edge description's chart residual, escalated in band. The fillet stops at its first line's span, which joins the beside-a-line class.

No verb moved from finished to a refusal. The three cells were re-pinned and the table's doc comment says why. Green at default ε, 1e-6, 1e-9 and 1e-12.
