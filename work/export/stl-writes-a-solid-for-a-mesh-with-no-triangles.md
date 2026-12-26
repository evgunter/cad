---
id: stl-writes-a-solid-for-a-mesh-with-no-triangles
kind: issue
title: stl: the writers emit a valid empty STL for a mesh with no triangles
status: closed
opened: 2026-09-22
priority: P3
cost: E
closed: 2026-12-26
branch: export/easy-stl
---



Found by TESS-4's sweep (the vacuous-on-empty class), by reading; not
measured through the door.

`stl::facets` (`crates/stl/src/lib.rs`) folds `for patch in
&mesh.patches { for tri in &patch.triangles { … } }`, so a `Mesh` with
no triangles yields `Ok(vec![])` and both writers then emit a
syntactically valid file with nothing in it — binary an 84-byte header
plus `count = 0` (`crates/stl/src/binary.rs`), ASCII a bare
`solid`/`endsolid` pair (`crates/stl/src/ascii.rs`). No caller of the
writers on the shipped path validates first: `pncad_py`'s
`Mesh.to_stl_ascii` / `to_stl_binary` (`crates/pncad-py/src/py/mesh.rs`)
call `stl::write_ascii` / `write_binary` straight, and `pncad`'s prelude
re-exports the same two functions. Only the acceptance example
(`crates/stl/examples/export_acceptance.rs`) runs `check_mesh` in front.

Why it is a question now: as of TESS-4 `mesh::validate::check_mesh`
refuses a mesh with no triangles by name (`MeshError::NoTriangles`,
`EmptyPatch`), on the stated contract that such a mesh is not the mesh
of a solid — and the format's own keyword is `solid`. The writers are
the one public door that turns a `Mesh` into a file making that claim,
and they do not consult the contract. The producers are real:
`tessellate(&Body::new(), …)` answers `Ok` with an empty mesh (the
empty body is tier-1 and tier-2 valid), and a curved face that walks to
a degenerate domain leaves an empty patch with debug assertions off
(`work/tesslane/rim-free-loop-on-a-poleless-chart-meshes-as-a-hole.md`).

The call is `stl`'s, not tess's, and both answers are defensible: the
crate's docs are explicit that the writers refuse only per-triangle
degeneracy and I/O, not validity, so "an empty triangle list writes an
empty file" may be the right posture with a sentence saying so. What is
not defensible is the silence — today neither the crate docs nor the
`StlError` arms mention the state at all.

- 2026-11-02 — moved from REIMPORT to EXPORT by `git mv` when REIMPORT merged into EXPORT, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and REIMPORT had fallen far under it).
- 2026-12-15 — (TESSLANE orchestrator, PR 9299) **Evidence from both reviews of the `[mesh.boundary]` read.** The STL writers now take only a mesh that passed `mesh::read_bounds`, and the read passes an empty mesh, an empty patch and a solid of only no-area triangles: every edge of nothing is balanced and no point winds wrongly. Both reviewers reported it as an unstated consequence and neither as a defect of the read; it was left unchanged there, on the ground this item gives (the call is the writers'). So the state this item describes is now reached through a typed door that says "bounds a region" of a mesh with no triangles. The writers also still refuse `DegenerateTriangle` on f64 positions for a mesh the read passed on f32 ones (`work/export/stl-normals-and-degenerate-triangles-are-read-on-f64-and-the-boundary-on-f32.md`).

## Closed

2026-12-26, branch `export/easy-stl`. Both writers refuse a mesh with no triangles, typed (`StlError::NoTriangles`), before a byte is written. The refusal is the writers' and not `mesh::read_bounds`': `[mesh.boundary]` (`crates/mesh/README.md`), as ratified, passes an empty mesh, since nothing in it is unbalanced or wound wrongly, and `Unbounded` names a solid that an empty mesh does not have. No caller of the read was found that wants an empty mesh passed: every production caller hands the result to an STL writer.

Not covered: a mesh where one solid has no triangles beside another that has some writes the other alone. No producer of one was found.
