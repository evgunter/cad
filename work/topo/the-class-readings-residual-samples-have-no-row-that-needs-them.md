---
id: the-class-readings-residual-samples-have-no-row-that-needs-them
kind: issue
title: The class reading's residual samples have no row that needs them: the within-band reader reads every fixture tried as strictly
status: open
opened: 2026-12-11
priority: P3
cost: E
---

Filed by PR 8924's review fix pass (TOPO band-edge lane, 2026-12-11), from its MUST 3(a).

`one_record::worst_cell` (`crates/topo/src/one_record.rs`) reads each certified edge's residual against the kept record at every certification sample. It does this through `attach::edge_sample_residuals` (`crates/topo/src/attach.rs`), the reader that the re-chart's `edge_on_plane` also calls and that the certificate's per-sample check computes alike. No row reddens when those reads are dropped (the review's `no_samples` mutant): over the 89 class rows at 1e-9, every row stays green.

**What the review asked for.** A fixture where the within-band reader (`geom_brep::edge_operand`) reads an edge Within while an `f64` sample residual reads ε⁺, so that only the samples refuse.

**What was tried, and why none came:**

- **Prism walls.** 40 rotations of a seven-strip wall in the plane, × 40 offsets of the last vertex across [0.98, 1.02]ε, comparing `mint` with and without the samples: 1600 cases, no difference. A line's largest residual is at an end, which is a vertex, and the vertex is read in its own right.
- **The half disc** (`half_disc_cap`) against a plane through its centre:
  - tilted toward the seven interior sample directions, so the arc's farthest point is a sample, and toward 24 other directions;
  - the largest holding tilt was bisected 60 times with and without the samples, and was identical to the last bit in all 31 directions;
  - just past that tilt the class refuses `EdgeUnread`: the reader's limit binds before any sample does.

The reader's stage 1 (closed forms) and stage 3 (a certified enclosure) bound the true distance from above. A sample residual can exceed the reader only by the rounding of the carrier's evaluation, and no fixture tried put that rounding on the knife edge.

**To close:** build such a fixture and pin it, for example a carried edge on a cylinder record, where `implicit_residual`'s `(w² − r²)/2r` cancels catastrophically. Or show the reader dominates the samples by more than their rounding everywhere, and say so where `worst_cell` documents the samples (they stay as the gate's own reading either way).
