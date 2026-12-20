---
id: the-census-reads-within-one-solid-the-number-the-question-reads-beside-a-shared-cell
kind: issue
title: The census's vertex-against-face and edge-against-face passes read, for plane faces within one solid, the number the embedding question now reads for every kind
status: open
opened: 2026-11-30
priority: P1
---

Filed by `embed/near-run` from PR 7673 (both designers, "also agreed":
the census's plane-only passes read the same number within one solid;
a follow-up row).

Since
`the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs`
the embedding question owns "pieces that do not meet are more than K·ε
apart" for a face's own boundary beside a shared cell, on every surface
kind: the narrower face's first end (the nearest part of its boundary
that does not meet what the pair shares) times the sine of the angle
between the faces (`injective::parts`, `geom_brep::Run`).

The census (`AtRestBody::validate_pseudomanifold`, in
`crates/topo/src/validate.rs`) reads the same configuration for plane
faces within one solid, as a vertex against a face and an edge against
a face. On the in-band bodies of `crates/topo/src/near_run_bodies/rows.rs`
(`origin/embed/run-probe`'s measurement) it reports
`UnrecordedContact { VertexOnFace }` and `{ EdgeFaceOverlap }` with
margins of `5e-12`, the product the question now refuses at.

Two readings of one number by two spellings (P1 by the tracker's
definition). What is not decided here: which door keeps it for plane
faces within one solid, and whether the census's passes there narrow to
what the question does not read (cells of different solids, cells that
share nothing).
