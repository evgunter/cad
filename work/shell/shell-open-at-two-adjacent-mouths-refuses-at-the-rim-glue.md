---
id: shell-open-at-two-adjacent-mouths-refuses-at-the-rim-glue
kind: issue
title: A shell cannot open two faces that share an edge, as the top and the front of a box
status: open
opened: 2026-10-06
priority: P0
cost: H
---


## What

`shell_open` with two designated faces that share an edge refuses at
the rim glue with `ShellError::OpenFaceRimNotExpressible`. Each
cavity counterpart's boundary meets its designated face's boundary
along the shared edge, instead of sitting strictly inside it. The
glue's only output shape is one region per face, with an outer loop
and disjoint rings (`crates/topo/src/shell.rs`, the variant's docs),
so it refuses rather than mint a ring that stands on its own outer
loop.

It is the glue's limit, not a lift's. Two cases reach it:

- **A box opened at two adjacent faces.** This is the planar
  instance.
- **The quarter-turn sphere lune opened at both meridian caps.**
  PR 4151 made both rim lifts succeed here; the second one moves the
  rim corner the two cavity caps met at onto the axis. The refusal
  then comes from the glue.
  `sweep::torax_axial::torax_the_sphere_lune_lifts_its_rims_onto_the_caps`
  pins it (`expect_err`, matched on the variant).

## Owed

A rim surgery whose output can be a mouth that runs across a shared
edge into its neighbour. That means one region spanning two faces'
rims, or a face whose rim ring meets its outer loop along a run. The
lune row flips when it lands.

- 2026-11-02 — moved from SHELF to SHELL by `git mv` when SHELF merged into SHELL, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and SHELF had fallen far under it).
- 2026-12-29 — P3 to P0: a box opened at its top and its front is a normal verb on a normal body. `crates/geom-brep/README.md` O4 says what the body is: the edge between two opened faces bounds no wall, and is gone. PR 10930 opens two faces that lie on one surface and share an edge. The rest is the next unit of that lane, `shell/openings-that-meet`, for flat and square, stacked on that PR.
- 2026-12-30 — What was learned, building it under flat (`shell/openings-that-meet-flat`, from main, since nothing of it needs a square end). Neither shape that *Owed* names was needed: a rim stays one face's, and the edge is gone between two of them. The hollow reaches both opened faces, so its own edge between them runs along the operand's (`crates/topo/src/shell/beside.rs`). The first rim takes that stretch as shared by both outlines, which leaves one edge there, between the second face and the hollow's behind it. The second rim begins by merging those two across it. A stretch ends inside the operand's edge where a wall goes down, at its corner where another opened face is, and past it where a wall rises, and then a part of the hollow's edge is left beside the wall's end.
- 2026-12-30 — Measured, each opening against the drawing's volume less the hollow's added up apart from the kernel, valid at rest and meshed. Random prisms, chamfered or not, at two faces or more: 316 of 360 open, 23 leave the walls in pieces, 21 lose a face to a wall. Random prisms on six outlines with re-entrant corners, at two to five faces: 5,003 of 5,912, 869 in pieces, 40 a face lost. The ball's quarter opens at both its flats. What still refuses is in `an-end-and-the-round-side-beside-it-do-not-open-together`, `an-opening-that-leaves-the-walls-in-two-pieces-refuses` and `an-opened-face-that-a-wall-passes-whole-beside-another-opening`.
