---
id: main-red-the-gaps-edge-row-counts-126-ends-where-it-pins-140
kind: issue
title: main red (slow set): the row of ends at the gap's edge counts 126 whose f64 distance reads in the gap, where it pins 140
status: open
opened: 2026-12-27
priority: P1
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
