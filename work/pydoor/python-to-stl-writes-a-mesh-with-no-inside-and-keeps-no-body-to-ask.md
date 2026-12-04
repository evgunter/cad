---
id: python-to-stl-writes-a-mesh-with-no-inside-and-keeps-no-body-to-ask
kind: issue
title: Mesh.to_stl_ascii / to_stl_binary write a mesh with no inside: the Python Mesh keeps no body and no δ, so the export door stl::solid_boundary has nothing to read
status: open
opened: 2026-12-04
priority: P1
cost: M
---


Found by TESSLANE's shell-sign lane (`tesslane/shell-sign-at-export`,
unit `work/tesslane/a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it.md`).

## What

`mesh::tessellate` owes distance and a closed manifold, not volume
(`crates/mesh/README.md`, the promise and `[mesh.winding]`): for a body
thinner than δ it may return a mesh that encloses nothing, or a negative
volume. The export path asks before it writes a solid's boundary:
`stl::solid_boundary(&AtRestBody, &Mesh, delta)` makes the one call of
`mesh::validate::check_shell_signs` and refuses typed
(`stl::NoInside`, with δ and the cause: a shell `Inverted` or
`Unresolved`). The tour, `demos/wild` and
`crates/stl/examples/export_acceptance.rs` go through it.

Python does not. `Body.tessellate` (`crates/pncad-py/src/py/value.rs`)
answers a `Mesh` that holds `Arc<mesh::Mesh>` and nothing else
(`crates/pncad-py/src/py/mesh.rs`, `struct Mesh`), and
`Mesh.to_stl_ascii` / `to_stl_binary` hand it to `stl::write_ascii` /
`write_binary`, which hold no body and write any mesh.

`Mesh.triangles`' doc in the same file says outward winding "is what
makes a divergence-theorem volume over these triangles positive for a
closed body". That is false for a body thinner than δ, as
`mesh::validate::signed_volume`'s doc now says.

## Why the lane did not wire it

Its ruling was to wire it if small and to file it otherwise. It is a
design question in three places:

- **The door takes a body at rest, and a Python `Body` need not be
  one.** `HostBody` is `Plain` (construction state a door minted) or
  `Held` (an evaluated value's body), and `tessellate` reads either. A
  `Mesh` that keeps its body keeps a `HostBody`; what `to_stl_*` does
  with a `Plain` one (finish it there, with a tolerance and a new
  refusal at the STL door; write unchecked; refuse) is undecided.
- **A second way to a `Mesh` holds no single body in the same sense**:
  `NodePick.mesh` (`crates/pncad-py/src/py/pick.rs`) wraps
  `pncad::export::pick_mesh_in_space`.
- **The refusal has no place in the taxonomy yet**: `StlRefusal`
  (`crates/pncad-py/src/errors.rs`) has four arms and one raise site,
  `stl_refusal_tag` pins their words, and `NoInside` names a shell by
  an arena key, which does not cross (G1). It needs an arm, two words,
  a payload (δ, the volume, its allowance, whether the shell is an
  outer one), the stub and the binding census rows.

## What it would take

Decide the three above; then `Mesh` keeps what it was tessellated from
(the body and δ), `to_stl_*` call `stl::solid_boundary` for such a mesh
and raise `StlError` with the new variant, and a mesh from no body
writes as today. Correct `Mesh.triangles`' doc in the same change.

## A body Python writes inside out today

Found by the review of PR 8233. A rod of radius 1 over z 0 to 1, less a
16-gon prism of circumradius 0.99 over z 0.01 to 0.99 (`extrude` twice
and a subtraction, all public doors): one solid, two shells, at rest, a
wall 0.01 thick. At δ 0.1 and coarser the outer cylinder meshes as an
octagonal prism (+2.82843) and the cavity is exact (−2.94053), so the
whole mesh encloses −0.112. `Body.tessellate` answers that mesh and
`Mesh.to_stl_binary` writes it with no refusal (read off the binding's
code, which hands the mesh to `stl::write_binary`; the Rust writer is
held to writing it by the row below; the lane did not run it through
Python); admesh reverses all 88 of its facets. From δ 0.03 down the file is right. A 32-gon at 0.995 goes
wrong at δ ≥ 0.1, a 64-gon at 0.999 at δ ≥ 0.03. The Rust door refuses
each of these cells (`crates/stl/tests/solid_boundary.rs`,
`the_door_refuses_a_body_thinner_than_delta_and_hands_it_on_finer`).

**Why P1**: a wrong file is written with no refusal, on a body a user
can build, at a δ ten times its wall. Not P0: it takes a δ coarser than
the body's thinnest wall, the file is closed and within δ of the body,
and a finer δ writes it right. Not P2: it is no door left open against a
case nobody has; the case is above.
