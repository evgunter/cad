---
id: the-output-merge-runs-before-the-parting
kind: issue
title: The output's merge runs before its parting, so what a parted piece holds has to be read where it could be known
status: open
opened: 2026-12-26
priority: P2
cost: H
---

A Boolean merges its output's coplanar faces (`finish_output`) and then parts them along the edges that lie in them (`slit::part_riders`), and merges again (`merge_after_parting`).

The merge does not know the line, and the parting does not know the faces that were merged, so no record says which operand faces a piece of a merged face holds. Today it is read off the finished body (`boolean/descent.rs`, `PartedRegions::read`), by area, only for a merged face that was parted.

**Parting first would need no reading.** Each piece would then lie inside one fragment, and so inside one operand face, and the one merge that follows would list each finished face's own. The reading, its refusals and the second merge would go.

**Why it is not done with the cure.** It changes which lines are divided and what builds: a line that lies in one merged face today can cross several fragments, or run along a border that the merge dissolves, and `EdgeInFaceGap::Shared` refuses some of that.

**Done when** the output is parted and then merged once, no document that builds today is lost, and `PartedRegions` is gone; or the row says what stands against it.
