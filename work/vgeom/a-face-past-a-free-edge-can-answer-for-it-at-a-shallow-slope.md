---
id: a-face-past-a-free-edge-can-answer-for-it-at-a-shallow-slope
kind: issue
title: Near a face's unshared edge, below a slope of floor/((K−1)ε), rounding decides where the ray leaves the face, so a face met just past that edge can answer in its place
status: open
opened: 2026-12-01
priority: P2
cost: M
---

Filed by `vgeom/pick-band` (PR 7928) from its graze designers' report.

## Finding

The pick has no graze (`crates/editor-core/src/resolve/pick.rs`,
module docs and `crossed`): a ray meets a drawn face at every slope, and
whether it meets a triangle is the ray's side of each of the triangle's
edges, `dir · ((p − o) × (q − o))`. Where two triangles share an edge,
those orientations are exact negatives of each other, so a ray is on
one side or the other. A face's UNSHARED edge has no such partner.

Near that edge, a ray at slope `s` to the face passes the edge's line
at a height of (in-plane offset × `s`). Below `s ≈ floor/((K − 1)ε)`
(`ADMISSION_FLOOR`, `crates/geom-core/src/tolerance.rs`), the rounding
of that height decides where the ray leaves the face, to about
`floor / s` along it. A face B met within that distance past face A's
free edge can then answer in A's place.

At ε = 1e-9 that needs `s < 0.011°` and B within about `1.8e-12 / s`
metres past the edge. This is the edge test's own pole, not the
crossing parameter's, and it is no worse than before PR 7928: the
retired certificate refused such rays at the determinant.

The designer's model was at
`~/.local/share/cad-work/vgeom-designer-graze-A/m4.py`, a local worktree
that may be gone. It walks rays at slopes from 1e-4 to 1e-12 across a
face's free edge.

## Next step

Decide whether the class is worth a re-pose: for example, reading a
free edge's side as a distance of the ray from the edge's line at the
band, rather than an orientation's sign. Pin it with a row: a face B
just past A's free edge, and rays at slopes below the bound.
