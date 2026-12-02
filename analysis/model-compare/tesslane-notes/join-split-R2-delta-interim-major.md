PR 7573 delta (c58b8f5294) — INTERIM, plus one MAJOR

**MAJOR (DEMONSTRATED; claim 8): the memo key's lone-ring skip makes the two doors disagree on a plane face.** `memo::FaceInputs::gather` now skips every `LoopBoundary::Empty` loop ("no lane reads it"). The planar lane still reads it: `planar::tessellate_planar` → `loop_ids` → `walk::loop_edges` → `walk::loop_half_edges`, which refuses `EmptyLoop`.

So a plane face holding a lone-vertex ring has the same key as its ring-free twin. When the twin has been meshed through the same memo first, `tessellate_with` serves the ringed face from the memo while plain `tessellate` refuses it.

Probe: my test file `crates/mesh/tests/review_probes.rs`, `review_lone_ring_doors`. It uses `lift_probes`' own construction (rod(1, −2, 4), `mev_line` with `MevSite::Fan` from the outer loop's first half-edge, then `kemr`, then `mint_pcurves`; `topo::validate` passes), striking the vertex into the top cap (a plane) at (0.3, 0.2, 2):
```
RING top cap δ 0.1:  plain Err(EmptyLoop{face 1v1}) | memo fresh Err(EmptyLoop) | twin first Ok then ringed Ok((4 patches, check_mesh true))
RING top cap δ 0.01: the same
RING wall δ 0.1/0.01: plain Ok | memo Ok | twin-then-ringed Ok   (the case the PR's row pins)
```
On the merge-base both doors refused (the key's walk refused first), so this disagreement is new with b0fa34851c8. It breaks lib.rs' memo promise (a memo-assisted mesh is byte-identical to `tessellate`'s, refusals included). It is reachable only where a lone-vertex ring sits on a face whose lane walks every loop: planar, and the rectangle lane's `traversals` by reading. No kernel door is known to mint one, which tempers how much it matters but does not change that the contract is broken.

**So far (about 35 min):**
- Rebuilt: the container survived, but I re-applied my per-call, per-face digest instrument to c58b8f5294 and to 401ffb83b5d3 and rebuilt both trees.
- Thin-body class, my own build (ball caps and remainders at r 1, 1e-3 and 200, h/r 1e-3 to 0.3, three poses; cylinder segments; two-cylinder slivers; lenses on two poles; cone tips under a tilted cut; a torus sliver; δ 1e9, then 1, 0.3, 0.1, 0.03 and 0.01 scaled to the body; 630 cells): on the head every cell meshes, passes `check_mesh`, stays within δ by my own distance check, and keeps ≥ 5% of its finest-δ volume. Against the merge-base: 0 lost, 614 identical, 16 moved, no volume drop.
- mesh whole at ε 1e-9: merge-base 562/562 and head 571/571 (plus my probes). The sweep, trigger-off and ε 1e-6/1e-12 runs and the mutants are still running.
- Hosted CI: lint green; `test (kernel)` red on the prism corner at ε 1e-12 (main's); `test (app)` red on pncad-py `prose_census` (slow set).

Verdict so far: NOT-MERGEABLE-AS-IS on the MAJOR above. The rest is so far consistent with APPROVE-WITH-FIXES.
