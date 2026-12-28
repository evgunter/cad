---
id: a-ledge-a-few-microns-over-a-round-wall-refuses-against-the-small-wall-between-them
kind: issue
title: A ledge within a few microns over the wall under its end refuses at the vertex against the small wall between the two
status: open
opened: 2026-12-24
priority: P3
---

## Finding

The body `ledge_over_a_round_wall(drop, 0)` of `crates/step-import/tests/an_edge_back_within_the_band_of_a_face_it_left.rs` is valid at every drop: the wall stops `drop` under the ledge's far end, and a small wall in `x = 0`, `drop` high and `drop / 2` deep, closes the step between them. It is refused at small drops, on PR 10518's head, `Uncertified { arm: Departure }`:

| ε | refused | the pair | builds |
|---|---|---|---|
| 1e-9 | 1e-7, 3e-7 and 1e-6 m | the ledge (1) and the small wall (14), at the origin | 3e-8 m, and from 3e-6 m up |
| 1e-12 | 3e-11 to 1e-9 m | the step's floor (7) and the round wall (13), at the arc they share | |
| 1e-12 | 3e-9 to 1e-6 m | the ledge (1) and the small wall (14), at the origin | from 3e-6 m up |
| 1e-6 | none that the import takes | | from 3e-5 m up; the import refuses its own readings below |

The numbers are the import's face keys, read off its surfaces.

No pair refused is the ledge's with the round wall, the one PR 10518 is about. The cells of the walk stop at about 2e-6 m, so a face smaller than that is whole in a cell that also holds the ledge's own corner. Not traced further.

## Next

Trace the ledge against the small wall at 1e-9 and a drop of 3e-7: which piece of either is not parted at the depth floor, and whether a cell cut at the small wall's own far corner would be.
