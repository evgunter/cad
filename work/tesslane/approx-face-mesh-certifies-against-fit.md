---
id: approx-face-mesh-certifies-against-fit
kind: issue
title: mesh + props - widen an Approx face's tolerance by its certificate's bound, so the mesh certifies against the DESCRIPTION
status: open
opened: 2026-08-26
refs: [1012]
priority: P3
cost: H
---

## From GitHub issue 1018

Opened 2026-08-26; 0 comments.

`mesh::tessellate` routes a `Surface::Approx` face through the trimmed spline lane on its **fit** (`crates/mesh/src/tessellate.rs`, `trimmed.rs`), and the triangles it produces certify against that fit. They do **not** certify against the face's *description*.

The gap is exactly the certificate's `hull_sup`: the fit is within ε_precision of `S + d·n`, so a mesh certified to δ against the fit is certified to `δ + hull_sup` against the offset the modeller asked for. Nothing in the pipeline says so today — the delegation is plain, deliberately, per VERBS-OFF-C's spec ("delegate plainly, note the widening as a scheduled follow-on").

**What to build.** Fold the re-derived `hull_sup` into the chord/UV-step budget for `Approx` faces so the emitted mesh's certificate is a statement about the description. The same omission is stated at the second delegating site, `topo::props`' quadrature lane (`quad_lane::cut_face_rounds`), whose flux and area are likewise the fit's.

**Where the comments already point at this**: `crates/mesh/src/tessellate.rs` (the `Surface::Nurbs(_) | Surface::Approx(_)` arm) and `crates/topo/src/props.rs` (`cut_face_rounds`'s spline-lane arm).

Filed from VERBS-OFF-C (#1012), MINOR-3.

## Home

The primary site is `crates/mesh/src/tessellate.rs`, S-MESH's territory, and honesty of the emitted certificate is its charter; the `props` quadrature half needs S-CERT's coordination per S-MESH's keep_out.

## Re-homed at S-MESH's exit (2026-09-16)

Moved from `work/mesh/` to TESS (opened at this exit as S-MESH's successor for the tessellation kernel) when S-MESH closed (`docs/S-MESH-EXIT-WALK.md`); the item's content, id and history are unchanged.

**2026-12-24 (tracker clean-up): re-banded P1 to P3.** The gap is at most the fit's own share of epsilon, and DESIGN `[tolerance.chordal]` already promises "honestly δ + ε", so the mesh half is a statement to carry and not a wrong answer. The `props` half (a flux and an area read on the fit) is the same omission in a certified number.

- 2026-12-26 — moved from CHORD to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
