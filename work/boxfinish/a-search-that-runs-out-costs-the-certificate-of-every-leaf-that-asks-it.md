---
id: a-search-that-runs-out-costs-the-certificate-of-every-leaf-that-asks-it
kind: issue
title: A search that runs out, or reads no lane for a kind, costs the certificate of every leaf that asks it
status: open
opened: 2026-12-26
priority: P2
cost: H
---


**By reading.** No leaf certifies over a question left open (`open_question`,
`crates/editor-core/src/drive.rs`), and a witness that leaves one refuses the
drive. That is sound and needs no list. What it costs is a certificate, wherever
one of these is asked and its caller goes on:

**It ran out**, so another member may answer:
- `FACE_POINTS` (`crates/topo/src/stands.rs:444`): no point of a face reads a side.
- `SETTLE_IN_FACE` (`crates/topo/src/boolean/reduce.rs:1272`): the chart's crossing count.
- `CURVED_OVERLAPS` (`crates/topo/src/census.rs:8319`): the meeting's walk spends its budget.
- `LOOP_EDGE_PAIRS` (`crates/topo/src/loop_crossing.rs:388`): a shared run not found.
- `CURVED_SAME_SIDE` (`crates/topo/src/census.rs:10564`): undecided interiors.
- `PASSED_VERTICES` (`crates/topo/src/census.rs:14989`).
- `AGREEING_RUNGS` (`crates/geom-core/src/ladder.rs`): a rung of an agreeing
  ladder left open on no margin, over which a caller goes on to its next ladder
  (`stands::ladder_agreeing`, `seam_germ_side`, `leaves_a_rim`, `off_the_rim`).
- `k_stats::unanswered`'s callers: `k_stats::ask`, `says_refused`
  (`crates/geom-brep/src/curve_pair.rs`) and `crates/geom/src/curves/on_carrier.rs`.

**No reading is built for the kinds in their pose**, so every member leaves it:
- `TANGENT_LINES` (`census.rs:11622`), `EDGE_IN_CURVED_FACE` (`census.rs:956`), and
  `FLUSH_PAIRS` (`census.rs:18683`) and `CURVED_SAME_SIDE` on splines.
- `GLUE_PAIRS` (`crates/topo/src/boolean/glue.rs:380`): a torus against a ball, a
  rod, a cone or a torus off a common axis, which may touch along a circle of its
  tube, and a pair of kinds with no arm.

One ordinary document is known that loses one, a rod beside a ring
(`a-ball-or-a-rod-beside-a-ring-costs-a-drive-its-certificate`). None of the 38
certified leaves of the cut sketches holds one, and no node of the 35 corpus
documents does at `f64`.

**Done when** another document that loses a certificate to one of these is found and
that search answers, or the search is shown to reach no drive.
