---
id: a-cut-by-a-resting-tools-material-cites-the-materials-keys
kind: issue
title: A subtract whose tool's solids rest on each other refuses with the fused material's keys on B, so its site names the wrong tool entities
status: closed
opened: 2026-11-30
closed: 2026-11-30
priority: P1
cost: M
parent: a-failed-boolean-hides-its-operands-and-marks-no-failure-site
---


Found by the FULL review of `vgeom/boolean-site` (PR 7917).

A pair subtract whose tool `B` holds several solids resting on each
other cuts against the tool's fused material
(`crates/topo/src/boolean/nary.rs` `cut_by_material`, its inner
`boolean_op_given(BooleanOp::Subtract, a, &fused, …)?`), reached from
`ops.rs` `boolean_placed` and so from every pair subtract, including
`boolean_op_with`. The cut's refusals propagate unchanged, so every
`B`-side key in them indexes `fused`'s arena (`material.rs`
`assembled`), not the tool's. That includes an "other operand's face"
entry such as `CurvedPierceUnsupported { operand: A, face }`.
`material::Through` maps material keys back to tool keys, but
`Through::restate` runs only on the built path.

Scenario: `subtract(plate, bolt_resting_on_washer)` refusing
`NonMaximalFaces { operand: B, edge }`. `BooleanError::site()` answers
`(B, Edge(edge))`, which lights an unrelated tool entity or nothing.
`site.rs`'s module doc names the exception.

Repair: read the refusal's `B`-side site back through `Through` on the
error path. A key with no image (a face the union minted) reads back
to the tool face it is a piece of (`Through::pieces`, `hops`,
`crossings`), or is said. The error type holds no site of its own, so
this needs either a carried site beside the refusal (a wrapping
variant whose `Display`, `kind()` and standing delegate) or a rewrite
of the refusal's keys in place. Both touch how callers match the
refusal, which is why it is not in PR 7917. The viewer's site mark
(`a-node-failure-carries-its-site-as-stable-names`, then the picture)
depends on it, hence P1.

## Closed

`vgeom/resting-tool-site`: `nary::cut_by_material` reads the refusal's
`B` side back through `material::Through` on the error path
(`BooleanError::read_back_b`, `impl site::ReadBack for Through`), so the
variant and its text are unchanged and the keys are the tool's.
`site()` and the read-back walk one table (`site.rs` `each_cited!`), so
they cannot disagree on a key's operand. A face reads back to the tool's
face, a piece to the face it lies in, and an edge the union split to the
edge it was split from. A seam fused between two of the tool's faces,
and a vertex minted where two of its edges cross, keep the material's
key, which no key of the tool equals, so a translating reader says it
cannot name them. That is the contract `site.rs` already states for a
key the run minted. Pinned by
`a_vertex_read_by_two_sector_passes::a_cut_by_a_resting_tools_material_cites_the_tools_faces`:
dropping the read-back leaves the plate's top cited as the material's
`FaceKey(18v3)` for the tool's `FaceKey(1v1)`.
