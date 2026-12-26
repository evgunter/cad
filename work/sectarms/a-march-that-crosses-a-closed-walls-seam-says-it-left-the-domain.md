---
id: a-march-that-crosses-a-closed-walls-seam-says-it-left-the-domain
kind: issue
title: A seed that settles just past a closed spline wall's seam is refused as off the domain, and the offset words it as no longer meeting the neighbour
status: open
opened: 2026-12-24
priority: P3
---

Found by the reviewer of PR 10397 (2026-12-24), by reading. Not driven.

The march's domain is the wall's knot rectangle (`RectExit`,
`crates/geom-brep/src/ssi/march.rs`), and a seed that settles outside it is
`SsiError::SeedOffDomain` (`Ends::settle` in
`crates/geom-brep/src/ssi/handle.rs`, and the march's own entry). On a wall
closed there, just past the side is just inside the opposite one, and the
section goes on. `seeded` in `crates/topo/src/offset_derive.rs` then reports
`SectionVerdict::NoBranch`, "the moved surface no longer meets the neighbour
there", which isn't so.

The refusal is typed, and its words are wrong.

## Done when

A seed settled past a closed channel's side is taken back into the domain, or
the refusal says that it stands past a seam, with a row that moves a face
whose section's middle is on one.
