---
id: a-merge-flattens-interior-vertices-it-never-re-reads
kind: issue
title: A face merge deletes the interior vertices of the faces it merges without re-reading them against the kept description, so an interior drift past ε may be flattened silently
status: dispatched
opened: 2026-11-02
priority: P0
cost: M
design: true
branch: topo/glued-class-read
---

Filed by the REFS orchestrator (2026-11-02). It comes from a research lane answering Ev's question on PR 6342: can a chain of near-coincidences be snapped by more than ε?

**Unconfirmed; probe first.** `Body::merge_coplanar_faces_staged` (`crates/topo/src/merge_faces.rs`) groups faces by adjacent-pair continuation and grows each group transitively. `kept_description` then keeps one constituent's surface, and the pruning step deletes the vertices left inside the merged face (`killed_vertices`). Only the merged face's BOUNDARY edges are re-described and certified afterwards (`describe_edges` in `crates/topo/src/boolean/ops.rs`). No check is made that every constituent, or every deleted vertex, lies within ε of the kept description.

So on one body whose interior facets drift (a terraced dome inside a flat ring, say), the boundary would certify while the interior is flattened by more than ε, with no refusal. That would break `[intrinsic.absolute]`. Within a union, the fold's per-member `VertexOnFace` read should catch it for each joining member; the standalone merge op has no such read.

**First job:** build the terraced-dome fixture and measure. If the merge flattens past ε silently, this is a live wrong answer: re-band it P0, and add the missing read (each constituent's vertices within ε of the kept description, refusing typed otherwise). If it refuses, close the row with the measurement.

Related: `work/topo/a-fold-step-glues-a-pair-its-door-reads-in-band.md` (the chain probe's measured cases); probe on branch `reads/chain-drift-probe`.

## Measured (TOPO probe lane, 2026-12-06): confirmed, re-banded P0

Probe on branch `topo/merge-flatten-probe` @ `ea9b5eefdb` (`crates/topo/tests/merge_flatten_probe.rs`, `#[ignore]`d, printing; logs in `probes/merge-flatten/`). A 96-gon prism whose top is inset into concentric planar bands, built through `test_support::prism_ops` and the public `Construct` doors; every adjacent pair is within ε (pair gap ≤ 0.87ε over the pair's ball). Identical in ε units at ε = 1e-9, 1e-6 and 1e-12:

- **A bump** (the kept cap and the outer ring exactly on the kept plane, the crest interior): `Body::merge_coplanar_faces` merges it to one face at crests of 1.6ε, 4.9ε, 5.0ε and **12.1ε (past Kε)**, deleting the interior vertices, and the result passes tier 3. A live wrong answer through a public door.
- **A dome** (the kept cap at the crest, the rim off the kept plane): merges at 0.75ε (right); at 1.5ε and 3.9ε it refuses, but as `OneRecordUncertified` with the kernel-defect wording, from a rim edge re-certified on the kept plane (filed: `a-merge-refuses-a-drifting-class-with-the-kernel-defect-wording`).
- Why nothing reads the bump's interior: the grouping walks pair verdicts transitively; `recharted_onto` re-reads a moved face's edges onto a plane only where an edge collapses with a non-chart, non-scaffold description; `merge_group` prunes vertices with no read; only boundary edges are re-described. The bump's interior edges are scaffold chords.
- Reach: the standalone door, yes. STEP import ends in this merge, but its own `one_record` pass refused every bump file tried (not a proof). The public Boolean doors take finished operands; not demonstrated there.

`design: true`: what the fix reads (each constituent against the kept description, the class's ends, or the class as a whole) is the fold row's question, and both go to the designers as one fork with `the-merge-reads-two-planes-…`.
