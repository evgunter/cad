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
(`BooleanError::read_back_b`, `impl site::ReadBack for Through`). The
variant and its text are unchanged, and each key becomes the tool's.
`site()` and the read-back walk one table (`site.rs` `each_cited!`), so
they cannot disagree on a key's operand.

A cell maps to the tool's only where the holdings say it is exactly one
cell of the tool (`Through::images`, the same read the built path's
restatement uses):
- a face holding one tool face, a piece included;
- an edge the union neither fused as a seam nor made of two by a join
  (a split piece reads back to the edge it was split from);
- a vertex neither minted at a crossing nor fused out of two;
- a shell, solid, loop or half-edge of a solid that stands as it is.

Every other cell is cited by the null key, which names nothing in any
body, so a translating reader says it cannot name it. That covers a
merged face, a seam, a joined edge, a fused or crossing vertex, a fused
group's shells and solids (also on `assembled`'s one-group path, where
the material is member 0's arena), and a cell the cut minted.

Pinned by:
- `a_vertex_read_by_two_sector_passes::a_cut_by_a_resting_tools_material_cites_the_tools_faces`,
  a real cut. Dropping the read-back cites the plate's top as the
  material's `FaceKey(18v3)` for the tool's `FaceKey(1v1)`.
- `boolean::material::tests`, two rows over a material read from
  `posed_boxes`. An equal stack's merged side face, joined vertical edge,
  shell and solid read back to null. A bar across a plate's pieces, split
  edge and corner read back to the plate's, and its crossing to null.
  Each of the six mutants named in PR 7943 goes red.

Carrying every image of a many-image cell is
`a-refusal-in-a-cut-by-a-resting-tool-names-none-of-a-fused-cells-images`.
