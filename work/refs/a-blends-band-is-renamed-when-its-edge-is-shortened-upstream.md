---
id: a-blends-band-is-renamed-when-its-edge-is-shortened-upstream
kind: issue
title: a fillet's band is renamed when its edge is shortened upstream
status: open
opened: 2026-12-24
priority: P2
---

**A selection on a fillet's face breaks when a cut put in before the
fillet shortens the filleted edge, though the fillet itself holds.** The
fillet's selection names the edge E. The cut leaves E in one piece, so the
name denotes that piece (names README, N4), and the fillet builds. But the
faces, feet and crossings that the fillet makes cite the edge as the row
names it, which is now E with its `Ends` qualifier. So the band goes from
`BandFace(E)` to `BandFace(E, Ends[..])`, and what selects the band, paints
it or cites it does not resolve. The same holds of a chamfer.

- Where: `name_blend` in `crates/editor-core/src/names/emit_blend.rs`
  cites the operand's row for each source edge.
- It is loud. The band is offered nowhere, since the offers for a face
  look for a merge or an undivided parent.
- **What would close it**: a blend could cite the edge as its selection
  spells it, since that is the edge that the author named. Two selected
  pieces of one edge would then have to be told apart, by the piece only
  where both are selected, as N2 does for faces. That changes N1's rule for
  what a name cites, so it is a design question first.
- Found while building
  `work/perf/a-cut-renames-every-face-it-keeps.md`. Before that change the
  fillet broke too, so the band's rename was not seen apart.
