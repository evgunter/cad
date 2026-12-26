---
id: degenerate-triangle-normal-is-substituted
kind: issue
title: A degenerate triangle's substituted +Z normal is argued locally and unowned upstream
status: closed
closed: 2026-12-09
pr: 8857
opened: 2026-09-12
priority: P1
cost: E
branch: chord/stale-idiom-and-normal-rows
---

## Finding

`crates/viewer/src/scene.rs`, `triangle_normal`:

```rust
if len > 0.0 && len.is_finite() { … } else { [0.0, 0.0, 1.0] }
```

**The substitution is argued at the site, and the argument is good.**
An earlier draft of this row said it was unargued; that was wrong, and
the sentence is corrected here rather than left for a lane to
discover. The doc says: *"A degenerate (zero-area) triangle has no
normal; it gets `+Z` rather than a NaN, because a NaN in a vertex
buffer poisons the shading of everything the rasterizer blends it with,
while a wrong-facing sliver is invisible at the size a degenerate
triangle has."* That names the consumer and weighs the two failures,
which is the standard this crate's other substitutions are held to
(`bounds.rs`' `Probe::new` passes it the same way).

## What is actually open

Not the substitution — **the missing contract above it**. This
function is handed triangles by `mesh::tessellate`, and nothing says
whether a returned `FacePatch` may contain a zero-area triangle. So
the viewer carries a display-side answer to a question about another
crate's output, on a path where it cannot refuse cheaply.

Two candidate resolutions, and the second is the better one:

1. Skip the degenerate triangle in the scene builder — cheap, but it
   is still the viewer deciding what a tessellation may contain.
2. **State the guarantee in `mesh`'s contract and pin it there.** If a
   patch may not contain zero-area triangles, this branch is dead and
   the guarantee belongs in `mesh`'s contract, pinned there, rather
   than argued dead in prose at the viewer's branch (VIEW retired that
   shape when it deleted `datums::unit` and its fallback). If a patch
   MAY contain them, the viewer's `+Z` is correct and this row closes
   with a citation instead of a change.

Either way the answer is a sentence in `mesh`, not a rewrite here,
which is why this is a CHROME row about a seam rather than a defect
report about a line.

## Provenance

Disclosed in the census closing
`viewer-grid-pitch-nonfinite-fallback`, as a same-shape hit outside
that unit; given a file at disclosure per `work/README.md`.

## Fence

`crates/viewer/src/scene.rs` — CHROME's and VIEW's by the territories
table. The resolution likely touches `crates/mesh`, which is not.

## Re-homed to MESH, 2026-09-15

Moved out of `work/chrome/` by the CHROME orchestrator. The row's own
preferred resolution is **a guarantee sentence in another crate's
contract** — whether a returned `FacePatch` may contain a zero-area
triangle — and that contract is `crates/mesh`'s to state. `crates/mesh`
does drop *pole*-degenerate triangles (the "Emit: drop pole-degenerate
triangles, certify the rest" step in `crates/mesh/src/curved.rs`), but
nothing says what a consumer may assume. Until it does, the viewer's
`triangle_normal` is guessing at a contract rather than defending
against a known one.

The viewer side is unchanged and still live: `scene::triangle_normal`
(`crates/viewer/src/scene.rs`) still substitutes `[0.0, 0.0, 1.0]` when
`len` is zero or non-finite. **If MESH rules that a zero-area triangle
cannot be emitted, the viewer substitution becomes dead code and the
row closes on both sides; if it rules that one can, the viewer owes a
refusal and CHROME (or VIEW) takes that half back.** Either way the
kernel answers first, which is why the row moves rather than splits.

One caution for whoever takes it: this project's standard is **not**
"never substitute". `BoundsProbe::new` substitutes too and is accepted,
because it names its consumer and weighs the two failures at the site —
`datums::grid_pitch`'s rustdoc is the model. A citation is a legitimate
close here.

Signed: (CHROME orchestrator)

## Re-homed at S-MESH's exit (2026-09-16)

Moved from `work/mesh/` to TESS (opened at this exit as S-MESH's successor for the tessellation kernel) when S-MESH closed (`docs/S-MESH-EXIT-WALK.md`); the item's content, id and history are unchanged.

## Closed

Answered on the kernel side; closed with a citation, as the row allows.

`mesh` now states the guarantee this row asked for and pins it:
`crates/mesh/README.md` `[mesh.winding]` says every triangle's winding
is resolved above the rounding of its own positions, i.e. its cross
product exceeds `cert::rounding_allowance` times its longest side.
`tessellate` reads that for every triangle of every face and refuses a
face that fails it (`TessellateError::UnresolvedWinding`,
`crates/mesh/src/types.rs`), and `mesh::validate::check_winding`
re-derives it from any mesh. The `FacePatch::triangles` doc
(`crates/mesh/src/types.rs`) carries the same contract. So a mesh
`tessellate` returns holds no zero-area triangle.

The viewer's `+Z` is still the right answer at its own seam, because
`viewer::scene::SceneMesh::build` takes any `mesh::Mesh` and `Mesh`'s fields
are public (`work/tesslane/mesh-materialized-form-is-writable.md` is that
row), so a mesh of other provenance can still hand it a degenerate
triangle, and the site's argument (NaN poisons blended shading, a
wrong-facing sliver is invisible) holds for that case. PR 8857 adds
one sentence to `triangle_normal`'s doc (`crates/viewer/src/scene.rs`)
citing `[mesh.winding]` and naming that provenance, so the fallback
says which meshes reach it. No refusal is owed on the viewer side.

- 2026-12-26 — moved from CHORD to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
