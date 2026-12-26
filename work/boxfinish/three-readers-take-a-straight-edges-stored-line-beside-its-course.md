---
id: three-readers-take-a-straight-edges-stored-line-beside-its-course
kind: issue
title: Three readers take a straight edge's stored line where the others take the chord of its vertices, so inside the band two can decide one point differently
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Left by `a-straight-edge-is-read-on-its-bare-chord-outside-its-door`. A straight
edge is read on its course, the chord of its two vertices
(`topo::straight_edge`). Three readers take the line that it stores:

- `FaceBoundary::stored_spans` (`crates/topo/src/face_boundary.rs`), the
  boolean's crossing pass: it keeps the parameter of a meeting, and the edge is
  split there.
- `crates/topo/src/boolean/face_reading.rs`, the place beside a boundary edge
  that the pass left undecided: the parameter that it finds goes to
  `carrier_cross::stored_at`, and the body stores what that solves.
- `line_passes` (`crates/topo/src/census.rs`), the ray's pass over a body's
  edges: it asks how far a line stands from the edge's, and its doc says why.

**What differs, and by how much.** The endpoint check holds each end of the
stored line within the band's zero of its vertex, so the two lines stand up to
that far apart. A point near the edge can then read on it by one and off it by
the other. Read, not seen: no pose is known.

**Not read**: 189 places in 67 files of `topo` and `sweep` match on a line
carrier (main `c18a0be103a`). Listed by function and not opened, the files with
the most: `offset_axial.rs` 12, `sweep`'s `blend/surgery.rs` 11,
`replace_face.rs` 10, `sweep`'s `blend/reach.rs` 10, `boolean/reduce.rs` 8,
`sweep`'s `blend/open/end_face.rs` 8, `chord_join.rs` 7, `ring_path.rs` 6,
`injective.rs` 6, `boolean/join.rs` 6. Many of them build a carrier and read
none.

**Done** when a pose shows two readers part, and they take one line, or when it
is shown that none can.
