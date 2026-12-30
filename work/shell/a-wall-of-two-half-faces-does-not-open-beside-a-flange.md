---
id: a-wall-of-two-half-faces-does-not-open-beside-a-flange
kind: issue
title: A round wall made of two half faces does not open between two boundaries, nor round a pole beside a flange
status: open
opened: 2026-12-30
priority: P2
cost: M
---

A round wall that goes all the way round opens where it is one face walking one
seam, which is what a full turn makes. Made of two half faces, as a cut along the
axis or a file from another program leaves it, it refuses
`OpenFaceRimNotExpressible` in two places (`crates/topo/src/shell.rs`):

- between two boundaries, a plain tube's wall as well as a flanged one's:
  `band_between_boundaries` takes one face and one seam;
- round a pole where a wall rises beside it, as a dome on a wider disc:
  `runs_on_from_a_pole` reads one face and one seam, so the two sides are not
  exchanged and `seamed_band` finds the hollow's corner past the boundary. The
  same dome on a wall of its own radius opens
  (`a_cap_of_two_branches_opens_to_a_seamed_band`,
  `crates/sweep/tests/shell_curved_mouth.rs`).

*What it takes.* Round a pole, the reading at each of the two seams, which agree
where the shape is a turned one and need a word where they do not; and names for
the second face of a wall's end, which `RimPart` lists by its first alone
(`crates/editor-core/src/names/emit_shell.rs` names a branch of the opened face
`Rim`, and one of the hollow `Inner`). Between two boundaries, a cut of each seam
and two faces to each band.
