---
id: a-merge-refuses-a-drifting-class-with-the-kernel-defect-wording
kind: issue
title: A merge whose glued class drifts past ε refuses a legal input with the kernel-defect wording, from a rim edge's certification
status: closed
opened: 2026-12-06
closed: 2026-12-24
priority: P3
cost: E
---


Found by the TOPO merge-flatten probe (branch `topo/merge-flatten-probe` @ `ea9b5eefdb`, scene (a), the dome; 2026-12-06). A faceted dome whose every adjacent pair reads Zero and whose kept cap sits at the crest, so the rim stands 1.5ε to 3.9ε off the kept plane: `Body::merge_coplanar_faces` (`crates/topo/src/merge_faces.rs`) refuses through `one_record` → `recharted_onto` (`crates/topo/src/attach.rs`), where the rim edge's `Intersection` description is renamed onto the kept plane and its certification escalates:

> merge_coplanar_faces: a face the merge decided one carrier with its run does not certify on the record the run was left on: edge EdgeKey(193v1)'s description does not certify: … margin -1.5000000000000041e-9 lies inside the ambiguity band (1e-9, 1e-8). There is no way through: this is a kernel defect; report it

The input is legal (every pair within ε), so the refusal blames the kernel for the input's accumulated drift. The REFS chain probe saw the same wording at 19.8ε (`a-fold-step-glues-a-pair-its-door-reads-in-band`). Its ending follows from whatever the glued-class fork decides the merge reads (`a-merge-flattens-interior-vertices-it-never-re-reads`): once the merge reads the class itself, this refusal should come from that read, typed as the input's.

## Closed (2026-12-24, tracker clean-up): fixed

The merge now reads the glued class before it moves a face and refuses `MergeCoplanarError::ClassUnheld`, as the input's fault. `crates/topo/tests/a_glued_class_is_read_whole.rs` asserts on a dome that the text offers a smaller tolerance and does not carry the kernel-defect ending.
