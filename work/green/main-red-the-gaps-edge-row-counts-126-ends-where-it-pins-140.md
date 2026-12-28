---
id: main-red-the-gaps-edge-row-counts-126-ends-where-it-pins-140
kind: issue
title: main red (slow set): the row of ends at the gap's edge counts 126 whose f64 distance reads in the gap, where it pins 140
status: closed
opened: 2026-12-27
priority: P1
closed: 2026-12-27
---

`geom-brep` `curve_face::end_gap_edge_rows::an_end_at_the_gaps_edge_inside_the_zero_keeps_its_meeting`
(`crates/geom-brep/src/curve_face/end_gap_edge_rows.rs:439`), a slow row, fails on main `575b5b36599` at the default ε:

```
assertion `left == right` failed: ends whose f64 distance reads in the gap
  left: 126
 right: 140
```

PR 11766's branch reads the same two numbers. It was green in a run of the crate's whole slow set with main `39e90ddc6f2` merged
(2026-12-26), so a merge after that one moved it. Not looked for: which, and whether the fourteen ends read on the right side now.

## Closed (2026-12-27): re-blessed at 126, after ONEROUND's PR 11713

Red on main at every ε (GREEN, lane A, round 12), and green on the 12-26
nightly `8ac85a28f17`. Bisected locally on main's first parents: **ONEROUND's
PR 11713** (`57c015e2e1b`, "a stored direction is a unit vector, and a rigid
motion changes no parameter"); green on `44d334ab7a0`, #11753, the merge
before. The row rebuilds each pose's frames through `Frame::new`, which now
stores each direction as the unit vector along its numbers, so an axis can
move by a rounding and an end's `f64` distance by as much: 14 ends that read
a few percent past ε now read within it. Every one of the 140 still keeps its
meeting and is settled by the exact oracle, so the kernel's answers are
unchanged; only the count of ends that reach the gap's edge moved. GREEN's
round 12 PR pins 126 and says why in the module docs. The fast row, every
tenth end, still reads 14. Not from nearpoint.
