---
id: a-wall-face-that-an-inset-uses-up-beside-a-cut-refuses
kind: issue
title: a face of a round wall that an inset uses up beside a straight cut refuses to shell
status: open
opened: 2026-12-26
priority: P3
cost: M
---

An offset takes a round wall's straight cuts off and lays them again where it
changes what they meet (`crates/topo/src/cuts.rs`). It lays as many faces as it
took off. Where the inset uses one up (a narrow strip between a cut and a flat,
say) or parts one in two, it refuses `CutNotLaid` (`CutTrouble::OtherFaces`).

Read off the code: no body is known that reaches it. A boolean drops a seam that
its result does not need, so the strip between a seam and a flat is gone before
the shell. A shell with a face fewer in its cavity needs `ShellNaming::inner_faces`
to say which face has no twin (`crates/topo/src/moved_cells.rs` says it for edges
and vertices alone).
